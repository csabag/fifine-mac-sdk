use hidapi::HidApi;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Initialization commands captured from FIFINE app (EXACT byte-for-byte matches)
const INIT_COMMANDS: &[&[u8]] = &[
    // Command 1: DIS (Display) - actual: 8 bytes, padded to 22
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00, 
      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    
    // Command 2: LIG (Brightness = 42) - actual: 11 bytes, padded to 22
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    
    // Command 3: QUCMD (Config pattern) - actual: 16 bytes, padded to 21
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44,
      0x11, 0x11, 0x00, 0x11, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00,
      0x00],
    
    // Command 4: LIG again - actual: 11 bytes, padded to 22
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    
    // Command 5: CLE (Clear) - actual: 12 bytes, padded to 21
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00,
      0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00],
    
    // Command 6: BAT (Battery) - actual: 13 bytes, padded to 21
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
      0x0e, 0x85, 0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00],
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Full Sequence Replay (WITH Image)     ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    // Load background image
    let image_path = "../../button-05-clean.jpg";
    println!("📂 Loading background image: {}", image_path);
    let image_data = fs::read(image_path)?;
    println!("✅ Loaded {} bytes", image_data.len());
    
    // Verify JPEG header
    if !image_data.starts_with(&[0xff, 0xd8]) {
        return Err("Not a valid JPEG file!".into());
    }
    println!("✅ Valid JPEG (magic: FF D8)\n");
    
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
        
        println!("=== Phase 1: Init Commands ===\n");
        
        for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
            let cmd_name = match i {
                0 => "DIS (Display)",
                1 => "LIG (Brightness=42)",
                2 => "QUCMD (Config)",
                3 => "LIG (Brightness=42)",
                4 => "CLE (Clear)",
                5 => "BAT (Battery)",
                _ => "Unknown",
            };
            
            print!("📤 Command {}: {} ... ", i + 1, cmd_name);
            
            match device.write(cmd) {
                Ok(n) => {
                    println!("✅ Sent {} bytes", n);
                    
                    // Try to read response
                    let mut buf = [0u8; 128];
                    match device.read_timeout(&mut buf, 200) {
                        Ok(n) if n > 0 => {
                            println!("   📥 Response: {:02x?}", &buf[..std::cmp::min(n, 16)]);
                        }
                        _ => {}
                    }
                }
                Err(e) => println!("❌ Error: {}", e),
            }
            
            thread::sleep(Duration::from_millis(100));
        }
        
        println!("\n=== Phase 2: Background Image ===\n");
        
        // Send image in chunks
        const CHUNK_SIZE: usize = 512;
        let total_chunks = (image_data.len() + CHUNK_SIZE - 1) / CHUNK_SIZE;
        
        println!("📤 Sending {} bytes in {} chunks...", image_data.len(), total_chunks);
        
        for (i, chunk) in image_data.chunks(CHUNK_SIZE).enumerate() {
            match device.write(chunk) {
                Ok(n) => {
                    if i % 10 == 0 {
                        print!("   Chunk {}/{} ({} bytes)...\r", i + 1, total_chunks, n);
                        use std::io::{self, Write};
                        io::stdout().flush()?;
                    }
                }
                Err(e) => {
                    println!("\n❌ Error sending chunk {}: {}", i + 1, e);
                    return Err(e.into());
                }
            }
            
            thread::sleep(Duration::from_millis(10));
        }
        
        println!("\n✅ Image sent successfully!                    ");
        println!("\n✅ Closing control endpoint...");
    }
    
    println!("✅ Control endpoint released\n");
    thread::sleep(Duration::from_millis(500));
    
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
                        let state_str = if state == 0x01 { "PRESSED" } else { "RELEASED" };
                        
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
    println!("║   Button events received: {:<26} ║", button_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if button_count > 0 {
        println!("🎉🎉🎉 SUCCESS! 🎉🎉🎉");
        println!("\n✅ Full sequence works! Init commands + image = working device!");
        println!("✅ Device is active and sending button events!");
        println!("\n📋 Summary:");
        println!("   ✅ Sent 6 init commands (DIS, LIG, QUCMD, LIG, CLE, BAT)");
        println!("   ✅ Sent background image ({} bytes)", image_data.len());
        println!("   ✅ Device woke up and is responsive!");
        println!("\n🚀 Ready to integrate into Tauri app!");
    } else {
        println!("❌ No button events received");
        println!("\n💭 Commands and image sent, but device didn't respond.");
        println!("   Possible issues:");
        println!("   - Wrong image format?");
        println!("   - Timing issue?");
        println!("   - Need to send image differently?");
    }
    
    Ok(())
}
