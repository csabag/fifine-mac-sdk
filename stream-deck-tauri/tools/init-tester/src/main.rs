use hidapi::{HidApi};
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;
const USAGE: u16 = 0x0001;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("FIFINE D6 Initialization Sequence Tester\n");
    
    let api = HidApi::new()?;
    
    // Find and open the specific usage endpoint
    let device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == USAGE
        })
        .ok_or("Device not found")?
        .open_device(&api)?;
    
    println!("✅ Connected to FIFINE D6 (Usage Page: 0x{:04x}, Usage: 0x{:04x})", USAGE_PAGE, USAGE);
    
    println!("\n=== Trying various initialization sequences ===\n");
    
    // Test 1: Send a query/probe
    println!("1. Sending probe/query...");
    match device.write(&[0x00, 0x00]) {
        Ok(n) => {
            println!("   ✅ Sent {} bytes", n);
            thread::sleep(Duration::from_millis(200));
            
            let mut buf = [0u8; 65];
            match device.read_timeout(&mut buf, 500) {
                Ok(n) if n > 0 => println!("   📥 Response: {:02x?}", &buf[..n]),
                _ => println!("   📭 No response"),
            }
        }
        Err(e) => println!("   ❌ Error: {}", e),
    }
    
    // Test 2: Stream Deck feature request - get serial
    println!("\n2. Trying get serial (0x03)...");
    match device.get_feature_report(&mut [0x03; 17]) {
        Ok(n) => {
            let buf = [0x03; 17];
            println!("   ✅ Got {} bytes: {:02x?}", n, &buf[..std::cmp::min(n, 20)]);
        }
        Err(e) => println!("   ❌ Error: {}", e),
    }
    
    // Test 3: Stream Deck feature request - get firmware
    println!("\n3. Trying get firmware (0x04)...");
    match device.get_feature_report(&mut [0x04; 17]) {
        Ok(n) => {
            let buf = [0x04; 17];
            println!("   ✅ Got {} bytes: {:02x?}", n, &buf[..std::cmp::min(n, 20)]);
        }
        Err(e) => println!("   ❌ Error: {}", e),
    }
    
    // Test 4: Try reset as write (not feature)
    println!("\n4. Sending reset as write (0x0B 0x63)...");
    match device.write(&[0x0B, 0x63, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]) {
        Ok(n) => {
            println!("   ✅ Sent {} bytes", n);
            thread::sleep(Duration::from_millis(200));
            
            let mut buf = [0u8; 65];
            match device.read_timeout(&mut buf, 500) {
                Ok(n) if n > 0 => println!("   📥 Response: {:02x?}", &buf[..n]),
                _ => println!("   📭 No response"),
            }
        }
        Err(e) => println!("   ❌ Error: {}", e),
    }
    
    // Test 5: Try brightness
    println!("\n5. Sending brightness (0x05)...");
    match device.write(&[0x05, 0x55, 0xaa, 0xd1, 0x01, 50]) {
        Ok(n) => {
            println!("   ✅ Sent {} bytes", n);
            thread::sleep(Duration::from_millis(200));
            
            let mut buf = [0u8; 65];
            match device.read_timeout(&mut buf, 500) {
                Ok(n) if n > 0 => println!("   📥 Response: {:02x?}", &buf[..n]),
                _ => println!("   📭 No response"),
            }
        }
        Err(e) => println!("   ❌ Error: {}", e),
    }
    
    // Test 6: Try report ID 0x03 with 0x0B
    println!("\n6. Trying report 0x03 with 0x0B...");
    match device.write(&[0x03, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]) {
        Ok(n) => {
            println!("   ✅ Sent {} bytes", n);
            thread::sleep(Duration::from_millis(200));
            
            let mut buf = [0u8; 65];
            match device.read_timeout(&mut buf, 500) {
                Ok(n) if n > 0 => println!("   📥 Response: {:02x?}", &buf[..n]),
                _ => println!("   📭 No response"),
            }
        }
        Err(e) => println!("   ❌ Error: {}", e),
    }
    
    // Test 7: Try various single-byte commands
    println!("\n7. Trying single-byte commands...");
    for cmd in [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C] {
        print!("   Testing 0x{:02X}... ", cmd);
        match device.write(&[cmd]) {
            Ok(_) => {
                thread::sleep(Duration::from_millis(50));
                let mut buf = [0u8; 65];
                match device.read_timeout(&mut buf, 200) {
                    Ok(n) if n > 0 => println!("📥 {:02x?}", &buf[..n]),
                    _ => println!("no response"),
                }
            }
            Err(e) => println!("error: {}", e),
        }
    }
    
    // Monitor for button events
    println!("\n=== Monitoring for button events (5 seconds) ===");
    println!("Press buttons now!");
    
    let start = std::time::Instant::now();
    let mut last_msg = [0u8; 65];
    
    while start.elapsed().as_secs() < 5 {
        let mut buf = [0u8; 65];
        match device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                if buf[..n] != last_msg[..n] {
                    println!("📥 [{:6.2}s] {} bytes: {:02x?}", 
                        start.elapsed().as_secs_f32(), n, &buf[..n]);
                    last_msg[..n].copy_from_slice(&buf[..n]);
                }
            }
            _ => {}
        }
    }
    
    println!("\n✅ Test complete");
    
    Ok(())
}
