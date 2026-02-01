use hidapi::HidApi;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Init commands
const INIT_COMMANDS: &[&[u8]] = &[
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00, 
      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44,
      0x11, 0x11, 0x00, 0x11, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00,
      0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00,
      0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
      0x0e, 0x85, 0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00],
];

fn send_image_data(device: &hidapi::HidDevice, data: &[u8], label: &str) -> Result<(), Box<dyn std::error::Error>> {
    print!("   📤 {} ... ", label);
    for chunk in data.chunks(512) {
        device.write(chunk)?;
        thread::sleep(Duration::from_millis(5));
    }
    println!("✅");
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Full Screen Update (44+ images)       ║");
    println!("║   Mimic the official app's complete initialization  ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    // Get paths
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
    
    println!("=== Phase 1: Initialization ===\n");
    println!("🔌 Opening control channel...");
    
    {
        let device = api.open_path(&control_path)?;
        println!("✅ Connected\n");
        
        // Send init commands
        println!("📤 Sending init sequence...");
        let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
        for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
            print!("   {} ... ", cmd_names[i]);
            device.write(cmd)?;
            println!("✅");
            thread::sleep(Duration::from_millis(50));
        }
        
        // Load the background image
        println!("\n📂 Loading background image...");
        let jpeg_data = fs::read("../../captured-background.jpg")?;
        println!("✅ {} bytes loaded", jpeg_data.len());
        
        // Send images - mimic the full screen update
        println!("\n📤 Sending full screen update...");
        println!("   Device has: 15 buttons + 1 halo button (16 total)");
        println!("   Each button: 2 images (normal + pressed state)");
        println!("   Expected: 1 background + 30 button images = 31+\n");
        
        // The device expects:
        // - 1 background/full-screen image
        // - 15 buttons × 2 states = 30 images
        // Total: 31+ images minimum
        
        let total_images = 44; // Match what official app sends
        
        for i in 1..=total_images {
            send_image_data(&device, &jpeg_data, &format!("Image {}/{}", i, total_images))?;
            
            // Small delay between images (like the official app)
            thread::sleep(Duration::from_millis(10));
            
            // Progress indicator
            if i % 10 == 0 {
                println!("   ✅ {} images sent...", i);
            }
        }
        
        println!("\n✅ All {} images sent!", total_images);
    }
    
    println!("✅ Control channel closed\n");
    
    // Wait for device to process
    println!("⏳ Waiting 1 second for device to activate...");
    thread::sleep(Duration::from_secs(1));
    println!("✅ Ready\n");
    
    // Open event channel and listen
    println!("=== Phase 2: Monitor Buttons ===\n");
    println!("🔌 Opening event channel...");
    let event_device = api.open_path(&event_path)?;
    println!("✅ Connected\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS NOW! 👆                           ║");
    println!("║                                                      ║");
    println!("║   Monitoring for 5 seconds...                        ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut button_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 5 {
        let mut buf = vec![0u8; 65];
        
        match event_device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                if buf[..n] != last_msg[..n] {
                    button_count += 1;
                    
                    if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                        let button_id = buf[9];
                        let state = buf[10];
                        let state_str = if state == 0x01 { "PRESSED ✋" } else { "RELEASED 👋" };
                        
                        println!("🔘 Button 0x{:02X} {}", button_id, state_str);
                    } else {
                        println!("📥 Raw: {:02x?}", &buf[..std::cmp::min(n, 20)]);
                    }
                    
                    last_msg[..n].copy_from_slice(&buf[..n]);
                }
            }
            Ok(_) => {}
            Err(e) => {
                println!("⚠️  Read error: {}", e);
                break;
            }
        }
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Test Complete!                                  ║");
    println!("║                                                      ║");
    println!("║   Images sent: 44                                    ║");
    println!("║   Button events: {}                                  ", button_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if button_count > 0 {
        println!("🎉🎉🎉 BREAKTHROUGH! 🎉🎉🎉");
        println!("\n✅ Full screen update was the missing piece!");
        println!("✅ Device needs 44 images (1 bg + 15 buttons × 2 states + extras)");
        println!("✅ Buttons now fully functional!");
        println!("\n🚀 Next step: Extract the actual 44 images from USB capture!");
        println!("   So we send REAL button images, not just duplicates");
    } else {
        println!("❌ Still no button events with 44 images");
        println!("\n💭 Possible next steps:");
        println!("   - Extract actual button images from USB capture (not duplicates)");
        println!("   - Images might need specific order: bg, btn1-normal, btn1-pressed, ...");
        println!("   - Try rapid channel switching after image update");
    }
    
    Ok(())
}
