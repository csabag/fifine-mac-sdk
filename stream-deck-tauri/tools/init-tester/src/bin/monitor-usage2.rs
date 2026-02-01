use hidapi::HidApi;
use std::time::Instant;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 Monitor - Usage 0x0002                   ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    println!("🔌 Connecting to Usage 0x0002...");
    let device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Usage 0x0002 not found")?
        .open_device(&api)?;
    
    println!("✅ Connected!\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS ON THE FIFINE DEVICE NOW! 👆      ║");
    println!("║                                                      ║");
    println!("║   Monitoring for 30 seconds...                       ║");
    println!("║   (FIFINE app should be running on Usage 0x0001)     ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut message_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 30 {
        let mut buf = vec![0u8; 65];
        
        match device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                if buf[..n] != last_msg[..n] {
                    message_count += 1;
                    let elapsed = start.elapsed().as_secs_f32();
                    
                    println!("📥 Message #{} at {:.2}s ({} bytes):", message_count, elapsed, n);
                    println!("   HEX: {:02x?}", &buf[..n]);
                    
                    let ascii: String = buf[..n]
                        .iter()
                        .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                        .collect();
                    println!("   ASCII: {}", ascii);
                    println!();
                    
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
        if elapsed > 0 && elapsed % 5 == 0 && start.elapsed().as_millis() % 5000 < 100 {
            println!("⏱️  {} seconds elapsed... (still monitoring)", elapsed);
        }
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Monitoring complete!                            ║");
    println!("║   Total messages: {}                                 ║", message_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if message_count == 0 {
        println!("📭 No data on Usage 0x0002");
        println!("\nThis suggests button events are sent on Usage 0x0001");
        println!("(which the FIFINE app is currently using)");
    } else {
        println!("✅ Got data on Usage 0x0002!");
        println!("This is important - share this output!");
    }
    
    Ok(())
}
