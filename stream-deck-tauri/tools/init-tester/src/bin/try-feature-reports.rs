use hidapi::HidApi;
use std::thread;
use std::time::{Duration, Instant};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 Feature Report Init Test                ║");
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
        
        println!("=== Trying Feature Reports ===\n");
        
        // Try getting various feature reports (like Stream Deck does)
        for report_id in [0x03, 0x04, 0x05, 0x06, 0x0B] {
            print!("📥 Get feature report 0x{:02X}... ", report_id);
            let mut buf = vec![report_id; 65];
            match device.get_feature_report(&mut buf) {
                Ok(n) => {
                    println!("Got {} bytes: {:02x?}", n, &buf[..std::cmp::min(n, 16)]);
                }
                Err(e) => println!("Error: {}", e),
            }
            thread::sleep(Duration::from_millis(100));
        }
        
        println!("\n=== Trying Feature Report Sets ===\n");
        
        // Try Stream Deck reset (0x0B 0x63)
        print!("📤 Set feature 0x0B (reset)... ");
        let mut reset = vec![0x0B, 0x63];
        reset.resize(17, 0x00);
        match device.send_feature_report(&reset) {
            Ok(()) => println!("✅ Sent"),
            Err(e) => println!("Error: {}", e),
        }
        thread::sleep(Duration::from_millis(500));
        
        // Try brightness
        print!("📤 Set feature 0x05 (brightness)... ");
        let mut brightness = vec![0x05, 0x55, 0xaa, 0xd1, 0x01, 50];
        brightness.resize(17, 0x00);
        match device.send_feature_report(&brightness) {
            Ok(()) => println!("✅ Sent"),
            Err(e) => println!("Error: {}", e),
        }
        thread::sleep(Duration::from_millis(500));
        
        // Try simple feature set
        print!("📤 Set feature 0x03 0x0B... ");
        let mut simple = vec![0x03, 0x0B];
        simple.resize(17, 0x00);
        match device.send_feature_report(&simple) {
            Ok(()) => println!("✅ Sent"),
            Err(e) => println!("Error: {}", e),
        }
        thread::sleep(Duration::from_millis(500));
        
        println!("\n✅ Closing control endpoint...");
    }
    
    println!("✅ Control endpoint released\n");
    thread::sleep(Duration::from_millis(500));
    
    println!("🔌 Opening Usage 0x0002 (events)...");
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
    println!("👆 PRESS BUTTONS NOW! (monitoring 15 seconds)\n");
    
    let start = Instant::now();
    let mut count = 0;
    let mut last = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 15 {
        let mut buf = vec![0u8; 65];
        if let Ok(n) = device.read_timeout(&mut buf, 100) {
            if n > 0 && buf[..n] != last[..n] {
                count += 1;
                if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                    let id = buf[9];
                    let state = if buf[10] == 1 { "PRESS" } else { "RELEASE" };
                    println!("🔘 Button 0x{:02X} {}", id, state);
                } else {
                    println!("📥 Data: {:02x?}", &buf[..n]);
                }
                last[..n].copy_from_slice(&buf[..n]);
            }
        }
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   Button events: {}                                  ", count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if count > 0 {
        println!("🎉 SUCCESS! Feature reports worked!");
    } else {
        println!("❌ No luck. Need packet capture.");
    }
    
    Ok(())
}
