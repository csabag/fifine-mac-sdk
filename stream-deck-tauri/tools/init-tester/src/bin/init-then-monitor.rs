use hidapi::HidApi;
use std::thread;
use std::time::{Duration, Instant};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 Init-Then-Monitor Test                   ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    // PHASE 1: Initialize on control endpoint
    println!("=== Phase 1: Initialization ===\n");
    
    println!("🔌 Opening Usage 0x0001 (control)...");
    {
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
        
        println!("✅ Control endpoint opened\n");
        
        // Try various initialization sequences
        println!("Trying initialization sequences...\n");
        
        // 1. Simple ACK response
        println!("1. ACK response:");
        let ack = vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00, 0x00, 0x01];
        match control_device.write(&ack) {
            Ok(n) => println!("   ✅ Sent {} bytes", n),
            Err(e) => println!("   ⚠️  Error: {}", e),
        }
        thread::sleep(Duration::from_millis(200));
        
        // 2. Try reading for any handshake
        println!("\n2. Listening for handshake...");
        let mut buf = [0u8; 65];
        match control_device.read_timeout(&mut buf, 1000) {
            Ok(n) if n > 0 => {
                println!("   📥 Received {} bytes: {:02x?}", n, &buf[..n]);
                
                // If we got ACK handshake, respond
                if &buf[0..7] == b"ACK\0\0OK" {
                    println!("   ✅ Got ACK handshake! Responding...");
                    let response = vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00, 0x00, 0x01];
                    control_device.write(&response)?;
                }
            }
            Ok(_) => println!("   📭 No handshake (timeout)"),
            Err(e) => println!("   ⚠️  Error: {}", e),
        }
        
        // 3. Try null init
        println!("\n3. Null initialization:");
        match control_device.write(&[0x00]) {
            Ok(n) => println!("   ✅ Sent {} bytes", n),
            Err(e) => println!("   ⚠️  Error: {}", e),
        }
        thread::sleep(Duration::from_millis(200));
        
        // 4. Try "ready" signal
        println!("\n4. Ready signal:");
        match control_device.write(&[0x01, 0x00]) {
            Ok(n) => println!("   ✅ Sent {} bytes", n),
            Err(e) => println!("   ⚠️  Error: {}", e),
        }
        thread::sleep(Duration::from_millis(200));
        
        println!("\n✅ Closing control endpoint...");
        // control_device is dropped here, releasing the endpoint
    }
    
    println!("✅ Control endpoint released\n");
    thread::sleep(Duration::from_millis(500));
    
    // PHASE 2: Monitor button events
    println!("=== Phase 2: Monitor Button Events ===\n");
    
    println!("🔌 Opening Usage 0x0002 (button events)...");
    let button_device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Button event endpoint not found")?
        .open_device(&api)?;
    
    println!("✅ Button event endpoint opened\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS ON THE FIFINE DEVICE NOW! 👆      ║");
    println!("║                                                      ║");
    println!("║   Monitoring for 30 seconds...                       ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut button_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 30 {
        let mut buf = vec![0u8; 65];
        
        match button_device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                if buf[..n] != last_msg[..n] {
                    button_count += 1;
                    
                    // Parse button event
                    if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                        let button_id = buf[9];
                        let state = buf[10];
                        let state_str = if state == 0x01 { "PRESSED" } else { "RELEASED" };
                        
                        println!("🔘 Button 0x{:02X} {}", button_id, state_str);
                    } else {
                        println!("📥 Data: {:02x?}", &buf[..n]);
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
    
    if button_count == 0 {
        println!("❌ No button events received");
        println!("\n💡 This means:");
        println!("   • Our initialization didn't activate the device");
        println!("   • We need to capture what the FIFINE app actually sends");
        println!("\n📋 Next step: USB packet capture with Wireshark");
    } else {
        println!("🎉 SUCCESS! We initialized the device!");
        println!("\n✅ Our init sequence works!");
        println!("✅ We can now control the device without FIFINE app!");
        println!("\n📋 Next step: Integrate into Tauri application");
    }
    
    Ok(())
}
