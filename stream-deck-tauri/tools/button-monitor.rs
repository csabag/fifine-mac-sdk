use hidapi::HidApi;
use std::time::{Duration, Instant};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║      FIFINE D6 Button Monitor                       ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    // Try Usage 0x0001 first
    println!("🔌 Connecting to Usage 0x0001...");
    let device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0001
        })
        .ok_or("Device not found")?
        .open_device(&api)?;
    
    println!("✅ Connected!\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS ON THE FIFINE DEVICE NOW! 👆      ║");
    println!("║                                                      ║");
    println!("║   Monitoring for 30 seconds...                       ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut message_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 30 {
        let mut buf = vec![0u8; 65];
        
        match device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                // Only print if it's a new/different message
                if buf[..n] != last_msg[..n] {
                    message_count += 1;
                    let elapsed = start.elapsed().as_secs_f32();
                    
                    println!("📥 Message #{} at {:.2}s ({} bytes):", message_count, elapsed, n);
                    println!("   HEX: {:02x?}", &buf[..n]);
                    
                    // Try to show as ASCII if printable
                    let ascii: String = buf[..n]
                        .iter()
                        .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                        .collect();
                    println!("   ASCII: {}", ascii);
                    println!();
                    
                    last_msg[..n].copy_from_slice(&buf[..n]);
                }
            }
            Ok(_) => {
                // Timeout - this is normal, just waiting for data
            }
            Err(e) => {
                println!("⚠️  Read error: {}", e);
                break;
            }
        }
        
        // Show a heartbeat every 5 seconds
        let elapsed = start.elapsed().as_secs();
        if elapsed > 0 && elapsed % 5 == 0 && start.elapsed().as_millis() % 5000 < 100 {
            println!("⏱️  {} seconds elapsed... (still monitoring)", elapsed);
        }
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Monitoring complete!                            ║");
    println!("║                                                      ║");
    println!("║   Total messages received: {}                        ", message_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if message_count == 0 {
        println!("❌ NO DATA RECEIVED");
        println!("\nThis means:");
        println!("  • Device is not sending button events");
        println!("  • Device needs initialization first");
        println!("\n💡 Next step: Run the FIFINE app, then try this again");
        println!("   while the app is running to see what data it sends.");
    } else {
        println!("✅ SUCCESS! We received {} message(s)", message_count);
        println!("\nPlease share this output so we can analyze the button data format!");
    }
    
    Ok(())
}
