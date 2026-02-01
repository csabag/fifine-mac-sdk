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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Rapid Channel Switching Test          ║");
    println!("║   Alternate: Control → Event → Control → Event      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    // Phase 1: Initial setup
    println!("=== Phase 1: Initialization ===\n");
    println!("🔌 Opening control channel...");
    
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
        
        // Send image
        println!("\n📂 Loading image...");
        let jpeg_data = fs::read("../../captured-background.jpg")?;
        println!("✅ {} bytes", jpeg_data.len());
        
        println!("📤 Sending image...");
        for chunk in jpeg_data.chunks(512) {
            device.write(chunk)?;
            thread::sleep(Duration::from_millis(5));
        }
        println!("✅ Image sent!\n");
    }
    
    println!("✅ Control channel closed\n");
    thread::sleep(Duration::from_millis(500));
    
    // Phase 2: Rapid switching between channels
    println!("=== Phase 2: Rapid Channel Switching ===\n");
    println!("Pattern: Listen 200ms → (optional send) → repeat\n");
    println!("👆 START PRESSING BUTTONS NOW! 👆\n");
    
    let start = Instant::now();
    let mut button_count = 0;
    let mut last_msg = vec![0u8; 65];
    let mut cycle = 0;
    
    while start.elapsed().as_secs() < 5 {
        cycle += 1;
        
        // Open event channel and listen for 200ms
        if let Ok(event_device) = api.open_path(&event_path) {
            let listen_start = Instant::now();
            
            while listen_start.elapsed().as_millis() < 200 {
                let mut buf = vec![0u8; 65];
                
                match event_device.read_timeout(&mut buf, 50) {
                    Ok(n) if n > 0 => {
                        if buf[..n] != last_msg[..n] {
                            button_count += 1;
                            
                            if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                                let button_id = buf[9];
                                let state = buf[10];
                                let state_str = if state == 0x01 { "PRESSED ✋" } else { "RELEASED 👋" };
                                
                                println!("🔘 [Cycle {}] Button 0x{:02X} {}", cycle, button_id, state_str);
                            } else {
                                println!("📥 [Cycle {}] Raw: {:02x?}", cycle, &buf[..std::cmp::min(n, 20)]);
                            }
                            
                            last_msg[..n].copy_from_slice(&buf[..n]);
                        }
                    }
                    Ok(_) => {}
                    Err(_) => break,
                }
            }
            
            drop(event_device);
        }
        
        // Optional: Send a small update on control channel
        // Uncomment to test if sending data helps keep device alive
        /*
        if cycle % 5 == 0 {
            if let Ok(control_device) = api.open_path(&control_path) {
                // Send BAT command as keep-alive
                control_device.write(&INIT_COMMANDS[5])?;
                drop(control_device);
                print!("💓 ");
            }
        }
        */
        
        // Small delay between cycles
        thread::sleep(Duration::from_millis(10));
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Test Complete!                                  ║");
    println!("║                                                      ║");
    println!("║   Cycles: {}                                        ", cycle);
    println!("║   Button events: {}                                  ", button_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if button_count > 0 {
        println!("🎉🎉🎉 BREAKTHROUGH! 🎉🎉🎉");
        println!("\n✅ Rapid channel switching works!");
        println!("✅ Pattern: Listen on event channel for 200ms windows");
        println!("✅ Buttons detected: {}", button_count);
        println!("\n🚀 This is the key to making it work!");
    } else {
        println!("❌ No button events with rapid switching");
        println!("\n💭 Possible issues:");
        println!("   - Device needs warmup time after image?");
        println!("   - Different switching pattern needed?");
        println!("   - Try enabling the keep-alive sends (see code)?");
    }
    
    Ok(())
}
