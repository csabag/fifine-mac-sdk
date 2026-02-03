# Implementation Guide: Migrating to Concurrent Driver

This guide shows how to migrate from the current `hidapi`-based alternating approach to the new `libusb`-based concurrent driver.

## Overview

**Current State:**
- Uses `hidapi` crate
- Alternates between control and event endpoints
- Event latency: ~95ms
- Throughput: ~14 fps

**Target State:**
- Uses `rusb` crate (libusb bindings)
- Concurrent control and event access
- Event latency: <10ms
- Throughput: 16-20 fps
- Zero missed events

## Phase 1: Proof of Concept (DONE ✅)

Location: `poc-concurrent-driver/`

This minimal PoC proves the concept works. Run it to verify:

```bash
cd poc-concurrent-driver
sudo cargo run --bin poc_concurrent  # First time only needs sudo
```

Expected output:
- Device opens successfully
- Images sent to buttons 1-5
- Button events captured in real-time during image sends
- No "device busy" errors

## Phase 2: Production Library

### Directory Structure

```
src-tauri/
├── Cargo.toml
├── src/
│   ├── fifine.rs          # Current hidapi implementation (keep for fallback)
│   ├── fifine_usb.rs      # New libusb implementation ⭐
│   ├── fifine_manager.rs  # Abstraction layer (auto-selects driver)
│   └── ...
```

### Step 1: Create `fifine_usb.rs`

Copy core logic from `poc-concurrent-driver/src/main.rs` and enhance:

```rust
//! Production concurrent driver using libusb

use anyhow::{Context, Result};
use rusb::{Device, DeviceHandle, GlobalContext};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, mpsc};
use log::{debug, info, warn, error};

// Re-export types
pub use crate::ButtonConfig;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;
const ENDPOINT_CONTROL_OUT: u8 = 0x01;
const ENDPOINT_EVENTS_IN: u8 = 0x81;
const PACKET_SIZE: usize = 512;

// Initialization sequence from protocol
const INIT_SEQUENCE: &[(&str, &[u8])] = &[
    ("DIS",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00]),
    ("LIG",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("QUCMD", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44, 0x11, 0x11, 0x00, 0x11, 0x00, 0x11]),
    ("LIG",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("CLE",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00, 0x00, 0xff]),
];

const STP_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x53, 0x54, 0x50, 0x00, 0x00];
const HAN_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x48, 0x41, 0x4e, 0x00, 0x00];
const DIS_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00];

#[derive(Debug, Clone)]
pub struct ButtonEvent {
    pub button_id: u8,
    pub pressed: bool,
    pub timestamp: Instant,
}

#[derive(Debug)]
enum ControlCommand {
    SendImage { button_id: u8, jpeg_data: Vec<u8> },
    SendCommand { command: Vec<u8> },
    Initialize,
    SetBrightness { level: u8 },
}

pub struct FifineDeck {
    handle: Arc<DeviceHandle<GlobalContext>>,
    control_tx: mpsc::Sender<ControlCommand>,
    event_rx: broadcast::Receiver<ButtonEvent>,
    connected: Arc<std::sync::atomic::AtomicBool>,
}

impl FifineDeck {
    pub async fn new() -> Result<Self> {
        info!("Opening Fifine D6 via libusb...");

        let device = find_fifine_device()?;
        let handle = open_and_configure(device)?;
        let handle = Arc::new(handle);

        let (control_tx, control_rx) = mpsc::channel::<ControlCommand>(100);
        let (event_tx, event_rx) = broadcast::channel::<ButtonEvent>(100);
        let connected = Arc::new(std::sync::atomic::AtomicBool::new(true));

        // Spawn control thread
        {
            let handle = handle.clone();
            let connected = connected.clone();
            tokio::spawn(async move {
                control_thread(handle, control_rx, connected).await;
            });
        }

        // Spawn event thread
        {
            let handle = handle.clone();
            let connected = connected.clone();
            tokio::spawn(async move {
                event_thread(handle, event_tx, connected).await;
            });
        }

        Ok(FifineDeck {
            handle,
            control_tx,
            event_rx,
            connected,
        })
    }

    pub async fn connect(&mut self) -> Result<()> {
        // Send init sequence
        self.control_tx.send(ControlCommand::Initialize).await?;
        Ok(())
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub async fn set_key_image(&self, key_index: usize, image_data: Vec<u8>) -> Result<()> {
        if key_index >= 15 {
            anyhow::bail!("Invalid key index: {}", key_index);
        }

        let button_id = (key_index + 1) as u8;

        self.control_tx
            .send(ControlCommand::SendImage {
                button_id,
                jpeg_data: image_data,
            })
            .await?;

        Ok(())
    }

    pub async fn set_multiple_images(&self, images: &[(usize, Vec<u8>)]) -> Result<()> {
        for (key_index, image_data) in images {
            self.set_key_image(*key_index, image_data.clone()).await?;
        }
        Ok(())
    }

    pub async fn set_brightness(&self, level: u8) -> Result<()> {
        self.control_tx
            .send(ControlCommand::SetBrightness { level })
            .await?;
        Ok(())
    }

    pub fn subscribe_events(&self) -> broadcast::Receiver<ButtonEvent> {
        self.event_rx.resubscribe()
    }

    pub async fn parse_button_event(&self, timeout_ms: i32) -> Result<Option<(usize, bool)>> {
        let mut events = self.subscribe_events();
        
        match tokio::time::timeout(
            Duration::from_millis(timeout_ms as u64),
            events.recv()
        ).await {
            Ok(Ok(event)) => {
                let zero_based = (event.button_id - 1) as usize;
                Ok(Some((zero_based, event.pressed)))
            }
            Ok(Err(_)) => Ok(None), // Channel closed
            Err(_) => Ok(None),     // Timeout
        }
    }
}

// Implementation of helper functions (find_fifine_device, open_and_configure, etc.)
// ... (Copy from PoC)

fn find_fifine_device() -> Result<Device<GlobalContext>> {
    for device in rusb::devices()?.iter() {
        let desc = device.device_descriptor()?;
        if desc.vendor_id() == VENDOR_ID && desc.product_id() == PRODUCT_ID {
            return Ok(device);
        }
    }
    anyhow::bail!("Fifine D6 not found")
}

fn open_and_configure(device: Device<GlobalContext>) -> Result<DeviceHandle<GlobalContext>> {
    let mut handle = device.open()?;

    #[cfg(not(target_os = "windows"))]
    {
        if handle.kernel_driver_active(0).unwrap_or(false) {
            info!("Detaching kernel driver...");
            handle.detach_kernel_driver(0)?;
        }
    }

    handle.claim_interface(0)?;
    Ok(handle)
}

async fn control_thread(
    handle: Arc<DeviceHandle<GlobalContext>>,
    mut cmd_rx: mpsc::Receiver<ControlCommand>,
    connected: Arc<std::sync::atomic::AtomicBool>,
) {
    let mut button_count = 0;

    while let Some(cmd) = cmd_rx.recv().await {
        match cmd {
            ControlCommand::Initialize => {
                for (name, payload) in INIT_SEQUENCE {
                    if let Err(e) = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, payload, PACKET_SIZE).await {
                        error!("Init command {} failed: {}", name, e);
                        connected.store(false, std::sync::atomic::Ordering::Relaxed);
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                info!("Device initialized");
            }
            ControlCommand::SendImage { button_id, jpeg_data } => {
                let header = build_bat_header(button_id, jpeg_data.len());
                
                if let Err(e) = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, &header, PACKET_SIZE).await {
                    warn!("Failed to send BAT header: {}", e);
                    continue;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;

                for chunk in jpeg_data.chunks(PACKET_SIZE) {
                    if let Err(e) = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, chunk, PACKET_SIZE).await {
                        warn!("Failed to send image chunk: {}", e);
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }

                if let Err(e) = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, STP_COMMAND, PACKET_SIZE).await {
                    warn!("Failed to send STP: {}", e);
                }
                tokio::time::sleep(Duration::from_millis(20)).await;

                button_count += 1;
                if button_count % 5 == 0 {
                    let _ = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, HAN_COMMAND, PACKET_SIZE).await;
                    let _ = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, DIS_COMMAND, PACKET_SIZE).await;
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            }
            ControlCommand::SendCommand { command } => {
                let _ = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, &command, PACKET_SIZE).await;
            }
            ControlCommand::SetBrightness { level } => {
                let cmd = [
                    0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
                    level, 0x00
                ];
                let _ = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, &cmd, PACKET_SIZE).await;
            }
        }
    }

    connected.store(false, std::sync::atomic::Ordering::Relaxed);
}

async fn event_thread(
    handle: Arc<DeviceHandle<GlobalContext>>,
    event_tx: broadcast::Sender<ButtonEvent>,
    connected: Arc<std::sync::atomic::AtomicBool>,
) {
    let mut buf = vec![0u8; 64];

    while connected.load(std::sync::atomic::Ordering::Relaxed) {
        let handle = handle.clone();
        let mut buf_clone = buf.clone();

        match tokio::task::spawn_blocking(move || {
            handle.read_interrupt(ENDPOINT_EVENTS_IN, &mut buf_clone, Duration::from_millis(100))
        }).await {
            Ok(Ok(n)) if n >= 11 && &buf_clone[0..7] == b"ACK\0\0OK" => {
                let button_id = buf_clone[9];
                let pressed = buf_clone[10] == 0x01;

                let event = ButtonEvent {
                    button_id,
                    pressed,
                    timestamp: Instant::now(),
                };

                let _ = event_tx.send(event);
                buf.copy_from_slice(&buf_clone);
            }
            Ok(Ok(_)) => {
                buf.copy_from_slice(&buf_clone);
            }
            Ok(Err(rusb::Error::Timeout)) => {
                // Expected
            }
            Ok(Err(e)) => {
                warn!("Event read error: {:?}", e);
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            Err(_) => break,
        }
    }
}

async fn write_endpoint(
    handle: &Arc<DeviceHandle<GlobalContext>>,
    endpoint: u8,
    data: &[u8],
    pad_to: usize,
) -> Result<()> {
    let mut buf = vec![0u8; pad_to];
    let len = data.len().min(pad_to);
    buf[..len].copy_from_slice(&data[..len]);

    let handle = handle.clone();
    tokio::task::spawn_blocking(move || {
        handle.write_interrupt(endpoint, &buf, Duration::from_secs(1))
    }).await??;

    Ok(())
}

fn build_bat_header(button_id: u8, jpeg_len: usize) -> Vec<u8> {
    let len = jpeg_len as u16;
    let mut header = vec![0u8; 13];
    header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
    header[10] = (len >> 8) as u8;
    header[11] = (len & 0xff) as u8;
    header[12] = button_id;
    header
}
```

### Step 2: Create `fifine_manager.rs` (Abstraction Layer)

This allows runtime selection between hidapi and libusb drivers:

```rust
//! Driver abstraction layer - auto-selects best available driver

use anyhow::Result;

pub enum FifineDriver {
    Usb(crate::fifine_usb::FifineDeck),
    Hid(crate::fifine::FifineDeck),
}

impl FifineDriver {
    pub async fn new() -> Result<Self> {
        // Try libusb first (better performance)
        match crate::fifine_usb::FifineDeck::new().await {
            Ok(deck) => {
                log::info!("✅ Using libusb concurrent driver");
                Ok(FifineDriver::Usb(deck))
            }
            Err(e) => {
                log::warn!("libusb driver failed: {}, falling back to hidapi", e);
                
                // Fallback to hidapi
                let deck = crate::fifine::FifineDeck::new()?;
                log::info!("✅ Using hidapi alternating driver");
                Ok(FifineDriver::Hid(deck))
            }
        }
    }

    pub async fn connect(&mut self) -> Result<()> {
        match self {
            FifineDriver::Usb(d) => d.connect().await,
            FifineDriver::Hid(d) => {
                d.connect()?;
                Ok(())
            }
        }
    }

    pub fn is_connected(&self) -> bool {
        match self {
            FifineDriver::Usb(d) => d.is_connected(),
            FifineDriver::Hid(d) => d.is_connected(),
        }
    }

    pub async fn set_key_image(&self, key_index: usize, image_data: Vec<u8>) -> Result<()> {
        match self {
            FifineDriver::Usb(d) => d.set_key_image(key_index, image_data).await,
            FifineDriver::Hid(d) => {
                d.set_key_image(key_index, &image_data)?;
                Ok(())
            }
        }
    }

    // ... similar wrappers for other methods
}
```

### Step 3: Update Tauri Commands

```rust
// In main.rs or commands.rs

use crate::fifine_manager::FifineDriver;
use tauri::State;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct AppState {
    pub deck: Arc<Mutex<Option<FifineDriver>>>,
}

#[tauri::command]
async fn connect_device(state: State<'_, AppState>) -> Result<(), String> {
    let mut driver = FifineDriver::new().await.map_err(|e| e.to_string())?;
    driver.connect().await.map_err(|e| e.to_string())?;
    
    *state.deck.lock().await = Some(driver);
    Ok(())
}

#[tauri::command]
async fn update_button(
    state: State<'_, AppState>,
    button_id: u32,
    image_data: Vec<u8>,
) -> Result<(), String> {
    let deck = state.deck.lock().await;
    
    if let Some(driver) = deck.as_ref() {
        driver.set_key_image(button_id as usize, image_data)
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    } else {
        Err("Not connected".to_string())
    }
}

#[tauri::command]
async fn listen_for_events(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
) -> Result<(), String> {
    let deck = state.deck.lock().await;
    
    if let Some(FifineDriver::Usb(driver)) = deck.as_ref() {
        let mut events = driver.subscribe_events();
        
        // Spawn event listener
        tokio::spawn(async move {
            while let Ok(event) = events.recv().await {
                app_handle.emit_all("button-event", event).ok();
            }
        });
        
        Ok(())
    } else {
        Err("Event listening only available with USB driver".to_string())
    }
}
```

## Phase 3: Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_device_open() {
        let deck = FifineDeck::new().await;
        assert!(deck.is_ok(), "Failed to open device");
    }

    #[tokio::test]
    async fn test_concurrent_access() {
        let deck = FifineDeck::new().await.unwrap();
        deck.connect().await.unwrap();

        // Spawn image send
        let send_task = tokio::spawn({
            let deck = deck.clone();
            async move {
                let img = vec![0u8; 1000]; // Dummy image
                deck.set_key_image(0, img).await
            }
        });

        // Meanwhile, read events
        let event_task = tokio::spawn({
            let deck = deck.clone();
            async move {
                deck.parse_button_event(1000).await
            }
        });

        // Both should complete without errors
        assert!(send_task.await.is_ok());
        assert!(event_task.await.is_ok());
    }
}
```

### Integration Test

Create `tests/concurrent_test.rs`:

```rust
use stream_deck_tauri::fifine_usb::FifineDeck;
use std::time::Instant;

#[tokio::test]
#[ignore] // Only run with device connected
async fn test_event_latency_during_updates() {
    let deck = FifineDeck::new().await.unwrap();
    deck.connect().await.unwrap();

    let mut events = deck.subscribe_events();
    let mut latencies = Vec::new();

    // Send images in background
    tokio::spawn({
        let deck = deck.clone();
        async move {
            for i in 1..=15 {
                let img = vec![0u8; 1000];
                deck.set_key_image(i, img).await.ok();
                tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
            }
        }
    });

    // Measure event latency
    let start = Instant::now();
    while start.elapsed() < tokio::time::Duration::from_secs(5) {
        if let Ok(event) = tokio::time::timeout(
            tokio::time::Duration::from_millis(100),
            events.recv()
        ).await {
            if let Ok(evt) = event {
                let latency = evt.timestamp.elapsed();
                latencies.push(latency.as_micros() as f64 / 1000.0);
            }
        }
    }

    if !latencies.is_empty() {
        let avg: f64 = latencies.iter().sum::<f64>() / latencies.len() as f64;
        println!("Average event latency: {:.2} ms", avg);
        assert!(avg < 20.0, "Event latency too high: {:.2} ms", avg);
    }
}
```

## Phase 4: Deployment

### Update Dependencies

```toml
# Cargo.toml
[dependencies]
rusb = "0.9"           # For libusb driver
hidapi = "2.6"         # Keep for fallback
tokio = { version = "1.41", features = ["full"] }
anyhow = "1.0"
log = "0.4"
```

### Platform-Specific Setup

#### macOS

No changes needed. First run will prompt for sudo to detach kernel driver.

#### Linux

Include udev rules in package:

```bash
# Install script
sudo cp 99-fifine-d6.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
```

#### Windows

Provide Zadig setup guide or automated installer.

## Rollback Plan

If issues arise:

1. **Keep hidapi implementation** - Don't delete `fifine.rs`
2. **Runtime fallback** - `FifineDriver` enum handles both
3. **Feature flag** - Optional compile-time selection:

```toml
[features]
default = ["concurrent-driver"]
concurrent-driver = ["rusb"]
```

```rust
#[cfg(feature = "concurrent-driver")]
pub use crate::fifine_usb::FifineDeck;

#[cfg(not(feature = "concurrent-driver"))]
pub use crate::fifine::FifineDeck;
```

## Success Criteria

✅ Device opens successfully on all platforms  
✅ Images can be sent while events are monitored  
✅ Event latency <20ms (target: <10ms)  
✅ No missed button events during image updates  
✅ Throughput improvement of at least 10%  
✅ Graceful fallback to hidapi if libusb fails  

## Timeline

- **Week 1:** Implement `fifine_usb.rs` and `fifine_manager.rs`
- **Week 2:** Integration testing, bug fixes
- **Week 3:** Cross-platform testing, documentation
- **Week 4:** Production deployment

## Support

For issues during implementation:
- Check PoC code in `poc-concurrent-driver/`
- Review `CONCURRENT-DRIVER-PROPOSAL.md` for architecture details
- Test with benchmark: `cargo run --bin benchmark`
