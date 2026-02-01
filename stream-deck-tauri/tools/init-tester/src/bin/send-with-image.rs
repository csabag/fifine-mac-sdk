use hidapi::HidApi;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Initialization commands (exact 22/21-byte matches from capture)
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
    println!("║   FIFINE D6 - Init + Background Image Test          ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    println!("🔌 Opening Usage 0x0001 (control)...");
    {
        let device = api
            .device_list()
            .find(|dev| {
                dev.vendor_id() == FIFINE_VID 
                && dev.product_id() == FIFINE_PID
                && dev.usage_page() == USAGE_PAGE
                && dev.usage() == 0x0001
            })
            .ok_or("Control endpoint not found")?
            .open_device(&api)?;
        
        println!("✅ Connected\n");
        
        println!("=== Phase 1: CRT Initialization Commands ===\n");
        
        let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
        for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
            print!("📤 Command {}: {} ... ", i + 1, cmd_names[i]);
            match device.write(cmd) {
                Ok(n) => println!("✅ Sent {} bytes", n),
                Err(e) => println!("❌ Error: {}", e),
            }
            thread::sleep(Duration::from_millis(100));
        }
        
        println!("\n=== Phase 2: Background Image ===\n");
        
        // Load JPEG image
        let image_path = "../../captured-background.jpg";
        println!("📂 Loading image: {}", image_path);
        
        let jpeg_data = fs::read(image_path)?;
        println!("✅ Loaded {} bytes", jpeg_data.len());
        
        // Verify it's a JPEG
        if jpeg_data.len() > 4 && &jpeg_data[0..4] == &[0xFF, 0xD8, 0xFF, 0xE0] {
            println!("✅ Valid JPEG header detected");
        } else {
            println!("⚠️  Warning: Doesn't look like a JPEG!");
        }
        
        // Send image in chunks
        println!("\n📤 Sending image in chunks...");
        let chunk_size = 512;
        let total_chunks = (jpeg_data.len() + chunk_size - 1) / chunk_size;
        
        for (i, chunk) in jpeg_data.chunks(chunk_size).enumerate() {
            print!("   Chunk {}/{} ({} bytes)... ", i + 1, total_chunks, chunk.len());
            
            match device.write(chunk) {
                Ok(n) => println!("✅ {}", n),
                Err(e) => {
                    println!("❌ Error: {}", e);
                    break;
                }
            }
            
            // Small delay between chunks
            thread::sleep(Duration::from_millis(10));
        }
        
        println!("\n✅ Image sent!");
        println!("💤 Waiting 500ms for device to process...");
        thread::sleep(Duration::from_millis(500));
        
        println!("✅ Closing control endpoint...");
    }
    
    println!("✅ Control endpoint released\n");
    thread::sleep(Duration::from_millis(500));
    
    println!("=== Phase 3: Monitor Button Events ===\n");
    println!("🔌 Opening Usage 0x0002 (button events)...");
    
    let device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Event endpoint not found")?
        .open_device(&api)?;
    
    println!("✅ Connected\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS ON THE DEVICE NOW! 👆             ║");
    println!("║                                                      ║");
    println!("║   Monitoring for 30 seconds...                       ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut button_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 30 {
        let mut buf = vec![0u8; 65];
        
        match device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                if buf[..n] != last_msg[..n] {
                    button_count += 1;
                    
                    if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                        let button_id = buf[9];
                        let state = buf[10];
                        let state_str = if state == 0x01 { "PRESSED ✋" } else { "RELEASED 👋" };
                        
                        println!("🔘 Button 0x{:02X} {}", button_id, state_str);
                    } else {
                        println!("📥 Data: {:02x?}", &buf[..std::cmp::min(n, 20)]);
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
        
        let elapsed = start.elapsed().as_secs();
        if elapsed > 0 && elapsed % 10 == 0 && start.elapsed().as_millis() % 10000 < 100 {
            println!("⏱️  {} seconds elapsed...", elapsed);
        }
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Test Complete!                                  ║");
    println!("║                                                      ║");
    println!("║   Button events received: {}                         ", button_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if button_count > 0 {
        println!("🎉🎉🎉 SUCCESS! 🎉🎉🎉");
        println!("\n✅ Device woke up!");
        println!("✅ Buttons are working!");
        println!("✅ We cracked the full initialization!");
        println!("\n🚀 Ready to integrate into Tauri app!");
    } else {
        println!("❌ Still no button events");
        println!("\n💭 Possible issues:");
        println!("   - Image format might be wrong");
        println!("   - Timing might need adjustment");
        println!("   - Additional steps might be needed");
    }
    
    Ok(())
}
