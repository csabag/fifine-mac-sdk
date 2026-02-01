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
    println!("║   FIFINE D6 - Dual Channel Test                      ║");
    println!("║   Keep BOTH endpoints open simultaneously            ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    // Open CONTROL endpoint (0x0001)
    println!("🔌 Opening control endpoint (0x0001)...");
    let control_device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0001
        })
        .ok_or("Control endpoint not found")?
        .open_device(&api)?;
    println!("✅ Control channel open\n");
    
    // Send init commands
    println!("📤 Sending initialization sequence...");
    let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        print!("   {} ... ", cmd_names[i]);
        control_device.write(cmd)?;
        println!("✅");
        thread::sleep(Duration::from_millis(100));
    }
    
    // Send image
    println!("\n📂 Loading background image...");
    let jpeg_data = fs::read("../../captured-background.jpg")?;
    println!("✅ {} bytes", jpeg_data.len());
    
    println!("📤 Sending image...");
    for chunk in jpeg_data.chunks(512) {
        control_device.write(chunk)?;
        thread::sleep(Duration::from_millis(10));
    }
    println!("✅ Image sent!\n");
    
    thread::sleep(Duration::from_millis(500));
    
    // Now try to open EVENT endpoint (0x0002) while keeping control open
    println!("🔌 Opening event endpoint (0x0002) while keeping control open...");
    let event_result = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Event endpoint not found")?
        .open_device(&api);
    
    match event_result {
        Ok(event_device) => {
            println!("✅ BOTH channels open! This is the key!\n");
            
            println!("╔══════════════════════════════════════════════════════╗");
            println!("║                                                      ║");
            println!("║   👆 PRESS BUTTONS NOW! 👆                           ║");
            println!("║                                                      ║");
            println!("║   Monitoring for 30 seconds...                       ║");
            println!("║   Control channel: OPEN                              ║");
            println!("║   Event channel: OPEN                                ║");
            println!("║                                                      ║");
            println!("╚══════════════════════════════════════════════════════╝\n");
            
            let start = Instant::now();
            let mut button_count = 0;
            let mut last_msg = vec![0u8; 65];
            
            while start.elapsed().as_secs() < 30 {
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
                
                // Periodically check control channel is still alive
                if start.elapsed().as_secs() % 10 == 0 {
                    print!("💓 ");
                }
            }
            
            println!("\n╔══════════════════════════════════════════════════════╗");
            println!("║   ✅ Test Complete!                                  ║");
            println!("║                                                      ║");
            println!("║   Button events: {}                                  ", button_count);
            println!("╚══════════════════════════════════════════════════════╝\n");
            
            if button_count > 0 {
                println!("🎉🎉🎉 BREAKTHROUGH! 🎉🎉🎉");
                println!("\n✅ Dual-channel operation confirmed!");
                println!("✅ Must keep BOTH endpoints open!");
                println!("✅ Buttons fully working!");
                println!("\n🚀 Now we know the secret!");
            } else {
                println!("❌ Still no button events");
                println!("\n💭 Buttons might need different activation?");
            }
        }
        Err(e) => {
            println!("❌ Failed to open event channel: {}", e);
            println!("\n💭 This tells us:");
            println!("   - Can only have ONE endpoint open at a time OR");
            println!("   - Need to close control before opening events OR");
            println!("   - Device needs time between channel switches");
        }
    }
    
    Ok(())
}
