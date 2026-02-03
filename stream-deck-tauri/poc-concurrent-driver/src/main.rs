//! Proof-of-Concept: Concurrent Driver for Fifine D6
//!
//! This demonstrates using libusb to access both control and event endpoints
//! simultaneously, bypassing the HID layer's exclusive access restrictions.

use anyhow::{Context, Result};
use log::{debug, info, warn};
use rusb::{Device, DeviceHandle, GlobalContext};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, mpsc};
use tokio::task;

// Fifine D6 USB identifiers
const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

// USB endpoints
const ENDPOINT_CONTROL_OUT: u8 = 0x01; // Interrupt OUT - send images/commands
const ENDPOINT_EVENTS_IN: u8 = 0x81; // Interrupt IN - receive button events

// Protocol constants
const PACKET_SIZE: usize = 512;

// Commands
const STP_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x53, 0x54, 0x50, 0x00, 0x00];

/// Button event from the device
#[derive(Debug, Clone)]
pub struct ButtonEvent {
    pub button_id: u8,
    pub pressed: bool,
    pub timestamp: Instant,
}

/// Control commands sent to the device
#[derive(Debug)]
pub enum ControlCommand {
    SendImage {
        button_id: u8,
        jpeg_data: Vec<u8>,
    },
    SendRaw {
        data: Vec<u8>,
    },
}

/// Main device handle with concurrent access
pub struct FifineDevice {
    handle: Arc<DeviceHandle<GlobalContext>>,
    control_tx: mpsc::Sender<ControlCommand>,
    event_rx: broadcast::Receiver<ButtonEvent>,
}

impl FifineDevice {
    /// Find and open the Fifine D6 device
    pub async fn open() -> Result<Self> {
        info!("🔍 Searching for Fifine D6 device...");

        let device = find_fifine_device().context("Device not found")?;
        info!("✅ Found device");

        let handle = open_and_configure(device).context("Failed to open device")?;
        info!("✅ Device opened and configured");

        let handle = Arc::new(handle);

        // Create channels
        let (control_tx, control_rx) = mpsc::channel::<ControlCommand>(100);
        let (event_tx, event_rx) = broadcast::channel::<ButtonEvent>(100);

        // Spawn control thread
        {
            let handle = handle.clone();
            task::spawn(async move {
                control_thread(handle, control_rx).await;
            });
        }

        // Spawn event thread
        {
            let handle = handle.clone();
            task::spawn(async move {
                event_thread(handle, event_tx).await;
            });
        }

        info!("🚀 Concurrent threads started");

        Ok(FifineDevice {
            handle,
            control_tx,
            event_rx,
        })
    }

    /// Send an image to a button (non-blocking)
    pub async fn set_button_image(&self, button_id: u8, jpeg_data: Vec<u8>) -> Result<()> {
        self.control_tx
            .send(ControlCommand::SendImage {
                button_id,
                jpeg_data,
            })
            .await
            .context("Failed to send command")?;
        Ok(())
    }

    /// Subscribe to button events
    pub fn subscribe_events(&self) -> broadcast::Receiver<ButtonEvent> {
        self.event_rx.resubscribe()
    }
}

/// Find Fifine D6 in USB device list
fn find_fifine_device() -> Result<Device<GlobalContext>> {
    for device in rusb::devices()?.iter() {
        let desc = device.device_descriptor()?;
        if desc.vendor_id() == VENDOR_ID && desc.product_id() == PRODUCT_ID {
            return Ok(device);
        }
    }
    anyhow::bail!("Fifine D6 not found (VID:0x{:04x}, PID:0x{:04x})", VENDOR_ID, PRODUCT_ID)
}

/// Open device and configure for libusb access
fn open_and_configure(device: Device<GlobalContext>) -> Result<DeviceHandle<GlobalContext>> {
    let mut handle = device.open().context("Failed to open device")?;

    // Detach kernel driver if active (macOS/Linux)
    #[cfg(not(target_os = "windows"))]
    {
        if handle.kernel_driver_active(0).unwrap_or(false) {
            info!("📌 Detaching kernel HID driver...");
            handle
                .detach_kernel_driver(0)
                .context("Failed to detach kernel driver (try running with sudo)")?;
            info!("✅ Kernel driver detached");
        } else {
            info!("ℹ️  No kernel driver to detach");
        }
    }

    // Claim interface 0
    handle
        .claim_interface(0)
        .context("Failed to claim interface 0")?;
    info!("✅ Interface 0 claimed");

    Ok(handle)
}

/// Control thread - handles sending images and commands
async fn control_thread(
    handle: Arc<DeviceHandle<GlobalContext>>,
    mut cmd_rx: mpsc::Receiver<ControlCommand>,
) {
    info!("🎮 Control thread started");

    while let Some(cmd) = cmd_rx.recv().await {
        match cmd {
            ControlCommand::SendImage {
                button_id,
                jpeg_data,
            } => {
                debug!("📤 Sending image to button {}", button_id);

                // Send BAT header
                let header = build_bat_header(button_id, jpeg_data.len());
                if let Err(e) = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, &header, PACKET_SIZE).await {
                    warn!("Failed to send BAT header: {}", e);
                    continue;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;

                // Send JPEG chunks
                for (i, chunk) in jpeg_data.chunks(PACKET_SIZE).enumerate() {
                    if let Err(e) = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, chunk, PACKET_SIZE).await {
                        warn!("Failed to send chunk {}: {}", i, e);
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }

                // Send STP command
                if let Err(e) = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, STP_COMMAND, PACKET_SIZE).await {
                    warn!("Failed to send STP: {}", e);
                }
                tokio::time::sleep(Duration::from_millis(20)).await;

                debug!("✅ Image sent to button {}", button_id);
            }
            ControlCommand::SendRaw { data } => {
                if let Err(e) = write_endpoint(&handle, ENDPOINT_CONTROL_OUT, &data, PACKET_SIZE).await {
                    warn!("Failed to send raw data: {}", e);
                }
            }
        }
    }

    warn!("Control thread exiting");
}

/// Event thread - continuously reads button events
async fn event_thread(
    handle: Arc<DeviceHandle<GlobalContext>>,
    event_tx: broadcast::Sender<ButtonEvent>,
) {
    info!("🎧 Event thread started");

    let mut buf = vec![0u8; 64];

    loop {
        let handle = handle.clone();
        let mut buf_clone = buf.clone();

        // Read from interrupt endpoint (blocking, so use spawn_blocking)
        let result = task::spawn_blocking(move || {
            handle.read_interrupt(ENDPOINT_EVENTS_IN, &mut buf_clone, Duration::from_millis(100))
        })
        .await;

        match result {
            Ok(Ok(n)) if n >= 11 && &buf[0..7] == b"ACK\0\0OK" => {
                let button_id = buf[9];
                let pressed = buf[10] == 0x01;

                let event = ButtonEvent {
                    button_id,
                    pressed,
                    timestamp: Instant::now(),
                };

                debug!("🔘 Button {} {}", button_id, if pressed { "pressed" } else { "released" });

                // Broadcast to all subscribers
                let _ = event_tx.send(event);

                // Copy back the buffer for next iteration
                buf.copy_from_slice(&buf_clone);
            }
            Ok(Ok(_)) => {
                // Timeout or invalid data - this is normal
                buf.copy_from_slice(&buf_clone);
            }
            Ok(Err(rusb::Error::Timeout)) => {
                // Expected timeout - continue polling
            }
            Ok(Err(e)) => {
                warn!("Event read error: {:?}", e);
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            Err(e) => {
                warn!("Task join error: {:?}", e);
                break;
            }
        }
    }

    warn!("Event thread exiting");
}

/// Write data to endpoint with padding
async fn write_endpoint(
    handle: &Arc<DeviceHandle<GlobalContext>>,
    endpoint: u8,
    data: &[u8],
    pad_to: usize,
) -> Result<()> {
    let mut buf = vec![0u8; pad_to];
    let copy_len = data.len().min(pad_to);
    buf[..copy_len].copy_from_slice(&data[..copy_len]);

    let handle = handle.clone();
    task::spawn_blocking(move || {
        handle.write_interrupt(endpoint, &buf, Duration::from_secs(1))
    })
    .await
    .context("Task join error")?
    .context("USB write error")?;

    Ok(())
}

/// Build BAT header for image upload
fn build_bat_header(button_id: u8, jpeg_len: usize) -> Vec<u8> {
    let len = jpeg_len as u16;
    let mut header = vec![0u8; 13];
    header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
    header[10] = (len >> 8) as u8; // High byte
    header[11] = (len & 0xff) as u8; // Low byte
    header[12] = button_id;
    header
}

/// Create a simple test image (colored square)
fn create_test_image(color: (u8, u8, u8)) -> Vec<u8> {
    use image::{ImageBuffer, Rgb, RgbImage};

    let mut img: RgbImage = ImageBuffer::new(100, 100);

    // Fill with color
    for pixel in img.pixels_mut() {
        *pixel = Rgb([color.0, color.1, color.2]);
    }

    // Rotate 180° for Fifine D6
    img = image::imageops::rotate180(&img);

    // Encode as JPEG
    let mut jpeg_data = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut jpeg_data);
    img.write_to(&mut cursor, image::ImageFormat::Jpeg)
        .expect("Failed to encode JPEG");

    jpeg_data
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    println!("╔═══════════════════════════════════════════════════════╗");
    println!("║   Fifine D6 Concurrent Driver - Proof of Concept     ║");
    println!("╚═══════════════════════════════════════════════════════╝\n");

    let device = FifineDevice::open().await?;

    println!("\n✅ Device ready!\n");
    println!("📊 Demonstrating concurrent access:\n");
    println!("   - Sending images to buttons 1, 2, 3...");
    println!("   - While simultaneously monitoring button presses");
    println!("   - Press any button to test!\n");

    // Subscribe to events
    let mut events = device.subscribe_events();

    // Spawn event listener
    task::spawn(async move {
        let mut count = 0;
        while let Ok(event) = events.recv().await {
            count += 1;
            println!(
                "  🔘 [{:3}] Button {:2} {} (latency: {:?})",
                count,
                event.button_id,
                if event.pressed { "▼ pressed " } else { "▲ released" },
                event.timestamp.elapsed()
            );
        }
    });

    // Send images to buttons while events are being monitored
    let colors = [
        (255, 0, 0),   // Red
        (0, 255, 0),   // Green
        (0, 0, 255),   // Blue
        (255, 255, 0), // Yellow
        (255, 0, 255), // Magenta
    ];

    for (i, &color) in colors.iter().enumerate() {
        let button_id = (i + 1) as u8;
        println!("📤 Sending image to button {} (color: {:?})", button_id, color);

        let jpeg = create_test_image(color);
        device.set_button_image(button_id, jpeg).await?;

        println!("   ✅ Queued (processing in background)");

        // Small delay between buttons
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    println!("\n✅ All images queued!");
    println!("🎧 Listening for button events (press Ctrl+C to exit)...\n");

    // Keep running to monitor events
    tokio::signal::ctrl_c().await?;

    println!("\n👋 Shutting down...");

    Ok(())
}
