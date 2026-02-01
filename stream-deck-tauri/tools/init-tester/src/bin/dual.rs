use hidapi::{HidApi};
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("FIFINE D6 Dual Endpoint Test\n");
    
    let api = HidApi::new()?;
    
    // Try to find both usage endpoints
    let mut usage1_info = None;
    let mut usage2_info = None;
    
    for dev in api.device_list() {
        if dev.vendor_id() == FIFINE_VID && dev.product_id() == FIFINE_PID && dev.usage_page() == USAGE_PAGE {
            match dev.usage() {
                0x0001 => usage1_info = Some(dev.path().to_owned()),
                0x0002 => usage2_info = Some(dev.path().to_owned()),
                _ => {}
            }
        }
    }
    
    println!("Found endpoints:");
    println!("  Usage 0x0001: {:?}", usage1_info.as_ref().map(|_| "✅"));
    println!("  Usage 0x0002: {:?}", usage2_info.as_ref().map(|_| "✅"));
    
    // Test 1: Open Usage 0x0001 and try to send init commands
    if let Some(path) = usage1_info {
        println!("\n=== Testing Usage 0x0001 (Control) ===");
        let device = api.open_path(&path)?;
        
        // Try sending various init sequences
        println!("Sending init sequences...");
        
        // Try report ID 0x03 with 0x0B subcommand
        println!("1. Report 0x03, subcmd 0x0B:");
        match device.write(&[0x03, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]) {
            Ok(n) => println!("   Sent {} bytes", n),
            Err(e) => println!("   Error: {}", e),
        }
        thread::sleep(Duration::from_millis(200));
        
        //Try empty/null initialization
        println!("2. Empty init:");
        match device.write(&[0x00]) {
            Ok(n) => println!("   Sent {} bytes", n),
            Err(e) => println!("   Error: {}", e),
        }
        thread::sleep(Duration::from_millis(200));
        
        // Try to read any response
        println!("\nReading responses...");
        for i in 0..3 {
            let mut buf = [0u8; 65];
            match device.read_timeout(&mut buf, 500) {
                Ok(n) if n > 0 => println!("  Read {}: {:02x?}", i+1, &buf[..n]),
                Ok(_) => println!("  Read {}: timeout", i+1),
                Err(e) => println!("  Read {}: error - {}", i+1, e),
            }
        }
        
        // Monitor for button presses
        println!("\nPress buttons for 3 seconds...");
        let start = std::time::Instant::now();
        while start.elapsed().as_secs() < 3 {
            let mut buf = [0u8; 65];
            if let Ok(n) = device.read_timeout(&mut buf, 100) {
                if n > 0 {
                    println!("  Button data: {:02x?}", &buf[..n]);
                }
            }
        }
    }
    
    // Test 2: Try Usage 0x0002
    if let Some(path) = usage2_info {
        println!("\n=== Testing Usage 0x0002 (Data?) ===");
        
        match api.open_path(&path) {
            Ok(device) => {
                println!("✅ Opened successfully!");
                
                // Try to read
                println!("Reading...");
                for i in 0..3 {
                    let mut buf = [0u8; 65];
                    match device.read_timeout(&mut buf, 500) {
                        Ok(n) if n > 0 => println!("  Read {}: {:02x?}", i+1, &buf[..n]),
                        Ok(_) => println!("  Read {}: timeout", i+1),
                        Err(e) => println!("  Read {}: error - {}", i+1, e),
                    }
                }
                
                // Try to write
                println!("\nWriting test data...");
                match device.write(&[0x01, 0x02, 0x03]) {
                    Ok(n) => println!("  Sent {} bytes", n),
                    Err(e) => println!("  Error: {}", e),
                }
            }
            Err(e) => {
                println!("❌ Cannot open: {}", e);
                println!("(This is expected if Usage 0x0001 is already open)");
            }
        }
    }
    
    println!("\n✅ Test complete");
    Ok(())
}
