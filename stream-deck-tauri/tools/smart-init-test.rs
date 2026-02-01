use hidapi::HidApi;
use std::time::Duration;
use std::thread;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🧪 Smart Initialization Test\n");
    
    let api = HidApi::new().expect("Failed to init HID API");
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");
    
    println!("✅ Connected\n");
    
    // Read initial handshake
    let mut buf = [0u8; 512];
    println!("📡 Waiting for handshake...");
    match device.read_timeout(&mut buf, 3000) {
        Ok(size) if size > 0 => {
            print!("   Received: ");
            for i in 0..16 {
                print!("{:02x} ", buf[i]);
            }
            println!();
            
            // Try different responses
            let responses = vec![
                ("Echo back", buf[..16].to_vec()),
                ("Simple ACK", vec![0x41, 0x43, 0x4b]),
                ("ACK OK v2", vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00, 0x02, 0x00]),
                ("ACK OK v3", vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00, 0x03, 0x01]),
                ("Start command", vec![0x02, 0x01]),
                ("Init command", vec![0x03, 0x01]),
            ];
            
            for (name, response) in responses {
                println!("\n📤 Trying: {}", name);
                print!("   Sending: ");
                for byte in &response {
                    print!("{:02x} ", byte);
                }
                println!();
                
                match device.write(&response) {
                    Ok(written) => {
                        println!("   ✓ Wrote {} bytes", written);
                        
                        // Wait for response
                        thread::sleep(Duration::from_millis(500));
                        
                        // Try to read button events
                        println!("   Checking for button events (press buttons now!)...");
                        for _ in 0..10 {
                            match device.read_timeout(&mut buf, 300) {
                                Ok(size) if size > 0 && buf[0] != 0x41 => {
                                    // Not ACK handshake - might be button event!
                                    println!("\n   🎯 GOT NON-HANDSHAKE DATA:");
                                    print!("   ");
                                    for i in 0..size.min(32) {
                                        print!("{:02x} ", buf[i]);
                                    }
                                    println!("\n   ^^^ THIS MIGHT BE IT! Try pressing buttons!");
                                    
                                    // Keep monitoring
                                    for _ in 0..30 {
                                        match device.read_timeout(&mut buf, 200) {
                                            Ok(s) if s > 0 => {
                                                print!("   ");
                                                for i in 0..s.min(32) {
                                                    print!("{:02x} ", buf[i]);
                                                }
                                                println!();
                                            }
                                            _ => {}
                                        }
                                    }
                                    return;
                                }
                                _ => {}
                            }
                        }
                        println!("   No button events detected");
                    }
                    Err(e) => println!("   ✗ Write failed: {}", e),
                }
                
                thread::sleep(Duration::from_millis(500));
            }
            
            println!("\n❌ None of the responses triggered button events");
            println!("   The device needs a specific initialization sequence we haven't figured out yet.");
        }
        Ok(_) => {
            println!("❌ No handshake received - device might need Fifine app first");
        }
        Err(e) => {
            println!("❌ Read error: {}", e);
        }
    }
}
