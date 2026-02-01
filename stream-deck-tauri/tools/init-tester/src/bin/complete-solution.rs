use hidapi::HidApi;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread;
use std::time::{Duration, Instant};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 Complete Solution Test                  ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = Arc::new(HidApi::new()?);
    
    // Open both endpoints
    println!("🔌 Opening Usage 0x0001 (control)...");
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
    
    println!("✅ Control endpoint opened");
    
    println!("🔌 Opening Usage 0x0002 (button events)...");
    let button_device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Button endpoint not found")?
        .open_device(&api)?;
    
    println!("✅ Button event endpoint opened\n");
    
    // Try to send initialization/handshake on control endpoint
    println!("=== Attempting Initialization ===\n");
    
    // Try responding to the ACK handshake
    println!("1. Sending ACK response on control endpoint...");
    let ack_response = vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00, 0x00, 0x01];
    match control_device.write(&ack_response) {
        Ok(n) => println!("   ✅ Sent {} bytes", n),
        Err(e) => println!("   ⚠️  Error: {}", e),
    }
    thread::sleep(Duration::from_millis(500));
    
    // Try a simple "ready" command
    println!("2. Sending ready signal...");
    match control_device.write(&[0x00, 0x01]) {
        Ok(n) => println!("   ✅ Sent {} bytes", n),
        Err(e) => println!("   ⚠️  Error: {}", e),
    }
    thread::sleep(Duration::from_millis(500));
    
    println!("\n=== Monitoring for Button Events ===\n");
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
        println!("\nThis means our initialization didn't work yet.");
        println!("We need to figure out the exact handshake sequence.");
    } else {
        println!("✅ SUCCESS! We can read button events!");
        println!("\nNext step: Figure out the proper initialization");
        println!("so we don't need the FIFINE app running.");
    }
    
    Ok(())
}
