use hidapi::HidApi;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

const INIT_COMMANDS: &[&[u8]] = &[
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00, 
      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44,
      0x11, 0x11, 0x00, 0x11, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00,
      0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
      0x0e, 0x85, 0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
];

const BUTTON_ADDRESSES: &[(u8, [u8; 2])] = &[
    (0x01, [0x0c, 0xff]), (0x02, [0x11, 0x8f]), (0x03, [0x08, 0x7a]),
    (0x04, [0x0f, 0x91]), (0x05, [0x0d, 0x50]), (0x06, [0x12, 0xb0]),
    (0x07, [0x0e, 0xb3]), (0x08, [0x09, 0x19]), (0x09, [0x07, 0xb9]),
    (0x0a, [0x06, 0x77]), (0x0b, [0x0e, 0x85]), (0x0c, [0x07, 0x2c]),
    (0x0d, [0x07, 0x3e]), (0x0e, [0x07, 0xdc]), (0x0f, [0x09, 0x22]),
];

fn make_button_cmd(button_id: u8, data: &[u8; 2]) -> Vec<u8> {
    vec![
        0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
        data[0], data[1], button_id, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ]
}

fn send_image(device: &hidapi::HidDevice, data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    for chunk in data.chunks(512) {
        device.write(chunk)?;
        thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}

fn send_button_image(
    device: &hidapi::HidDevice,
    button_id: u8,
    image_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Find button address
    let (_, data_bytes) = BUTTON_ADDRESSES
        .iter()
        .find(|(id, _)| *id == button_id)
        .ok_or(format!("Button 0x{:02x} not found", button_id))?;
    
    // Send BAT command
    let bat_cmd = make_button_cmd(button_id, data_bytes);
    device.write(&bat_cmd)?;
    thread::sleep(Duration::from_millis(10));
    
    // Send image
    let img_data = fs::read(image_path)?;
    send_image(device, &img_data)?;
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Event Loop Demo                       ║");
    println!("║   Continuous operation with button feedback          ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    // Get device paths
    let control_path = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0001
        })
        .ok_or("Control endpoint not found")?
        .path()
        .to_owned();
    
    let event_path = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Event endpoint not found")?
        .path()
        .to_owned();
    
    // Initialize device
    println!("🔌 Initializing device...");
    {
        let device = api.open_path(&control_path)?;
        for cmd in INIT_COMMANDS.iter() {
            device.write(cmd)?;
            thread::sleep(Duration::from_millis(50));
        }
    }
    println!("✅ Device initialized\n");
    
    // Send initial button images
    println!("📤 Loading button images...");
    {
        let device = api.open_path(&control_path)?;
        for (idx, (button_id, _)) in BUTTON_ADDRESSES.iter().enumerate() {
            let row = (idx / 5) + 1;
            let col = (idx % 5) + 1;
            let filename = format!("../../labeled-buttons/button-r{}-c{}.jpg", row, col);
            
            if let Err(e) = send_button_image(&device, *button_id, &filename) {
                println!("   ⚠️  Button 0x{:02x}: {}", button_id, e);
            } else {
                print!(".");
            }
        }
    }
    println!("\n✅ All buttons loaded\n");
    
    // Main event loop
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   🎮 Event Loop Running                              ║");
    println!("║                                                      ║");
    println!("║   Press buttons to see events                        ║");
    println!("║   Press Ctrl+C to exit                               ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let event_device = api.open_path(&event_path)?;
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    
    // Handle Ctrl+C
    ctrlc::set_handler(move || {
        println!("\n\n⚠️  Shutdown signal received...");
        r.store(false, Ordering::SeqCst);
    }).expect("Error setting Ctrl-C handler");
    
    let mut last_msg = vec![0u8; 65];
    let mut button_states = std::collections::HashMap::new();
    
    while running.load(Ordering::SeqCst) {
        let mut buf = vec![0u8; 65];
        
        match event_device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 && buf[..n] != last_msg[..n] => {
                if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                    let button_id = buf[9];
                    let state = buf[10];
                    
                    let timestamp = Instant::now();
                    let state_str = if state == 0x01 { "PRESSED ✋" } else { "RELEASED 👋" };
                    
                    println!("[{:?}] Button 0x{:02X} {}", 
                             timestamp.elapsed(), button_id, state_str);
                    
                    // Track button state
                    button_states.insert(button_id, state);
                    
                    // TODO: Send visual feedback
                    // When pressed: send "pressed state" image (shrunken icon)
                    // When released: send "normal state" image
                    // This would open control_path, send BAT + image, close
                }
                
                last_msg[..n].copy_from_slice(&buf[..n]);
            }
            Ok(_) => {
                // No data, continue loop
            }
            Err(e) => {
                eprintln!("⚠️  Read error: {}", e);
                break;
            }
        }
        
        // Optional: Animation updates would go here
        // e.g., update spinning cube frame every N milliseconds
    }
    
    println!("\n✅ Event loop stopped");
    println!("📊 Button press summary:");
    for (button_id, state) in button_states.iter() {
        println!("   Button 0x{:02x}: {}", button_id, 
                 if *state == 0x01 { "pressed" } else { "released" });
    }
    
    Ok(())
}
