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

fn test_with_delay(api: &HidApi, delay_ms: u64) -> Result<usize, Box<dyn std::error::Error>> {
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   Testing with {}ms delay after init            ", delay_ms);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    // Open control channel
    println!("🔌 Opening control channel...");
    let control_device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0001
        })
        .ok_or("Control endpoint not found")?
        .open_device(api)?;
    println!("✅ Open\n");
    
    // Send init commands - SLOWLY
    println!("📤 Sending init commands (with 200ms between each)...");
    let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        print!("   {} ... ", cmd_names[i]);
        control_device.write(cmd)?;
        println!("✅");
        thread::sleep(Duration::from_millis(200)); // Slow down!
    }
    
    // Send image - SLOWLY
    println!("\n📂 Loading image...");
    let jpeg_data = fs::read("../../captured-background.jpg")?;
    println!("✅ {} bytes", jpeg_data.len());
    
    println!("📤 Sending image (slowly, 20ms per chunk)...");
    for chunk in jpeg_data.chunks(512) {
        control_device.write(chunk)?;
        thread::sleep(Duration::from_millis(20)); // Even slower!
    }
    println!("✅ Image sent!\n");
    
    // Close control channel
    drop(control_device);
    println!("✅ Control channel closed\n");
    
    // WAIT the specified delay
    println!("⏳ Waiting {}ms for device to settle...", delay_ms);
    thread::sleep(Duration::from_millis(delay_ms));
    println!("✅ Wait complete\n");
    
    // Open event channel
    println!("🔌 Opening event channel...");
    let event_device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Event endpoint not found")?
        .open_device(api)?;
    println!("✅ Open\n");
    
    println!("👆 PRESS BUTTONS NOW! (monitoring for 15 seconds)\n");
    
    let start = Instant::now();
    let mut button_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 15 {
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
    
    println!("\n   Result: {} button events", button_count);
    Ok(button_count)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Timing Test                            ║");
    println!("║   Testing different delays after init                ║");
    println!("╚══════════════════════════════════════════════════════╝");
    
    let api = HidApi::new()?;
    
    // Test different delays
    let delays = vec![500, 1000, 2000, 3000];
    let mut results = Vec::new();
    
    for delay in delays {
        match test_with_delay(&api, delay) {
            Ok(count) => results.push((delay, count)),
            Err(e) => println!("❌ Test failed: {}", e),
        }
        
        println!("\n⏸️  Waiting 5 seconds before next test...\n");
        thread::sleep(Duration::from_secs(5));
    }
    
    // Summary
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   TEST SUMMARY                                       ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    for (delay, count) in &results {
        let status = if *count > 0 { "✅" } else { "❌" };
        println!("   {}  {}ms delay → {} button events", status, delay, count);
    }
    
    if let Some((best_delay, _)) = results.iter().max_by_key(|(_, count)| count) {
        if results.iter().any(|(_, count)| *count > 0) {
            println!("\n🎯 Best delay: {}ms", best_delay);
            println!("\n🎉 SUCCESS! Timing is the key!");
        } else {
            println!("\n💭 No buttons detected with any delay.");
            println!("   Try: Manual testing with even longer delays?");
            println!("   Or: Different channel switching pattern?");
        }
    }
    
    Ok(())
}
