use hidapi::HidApi;
use std::time::Duration;
use std::thread;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;
const TARGET_USAGE: u16 = 0x0002;  // Target the SECOND endpoint!

fn main() {
    println!("🎯 Monitoring Usage 0x{:04x} (Button Events Endpoint?)\n", TARGET_USAGE);
    
    let api = HidApi::new().expect("Failed to init HID API");
    
    // Find and open the specific usage endpoint
    let mut target_device = None;
    
    for device_info in api.device_list() {
        if device_info.vendor_id() == VENDOR_ID 
            && device_info.product_id() == PRODUCT_ID 
            && device_info.usage() == TARGET_USAGE {
            
            match device_info.open_device(&api) {
                Ok(device) => {
                    println!("✅ Connected to Usage 0x{:04x}", TARGET_USAGE);
                    println!("   Path: {:?}", device_info.path());
                    println!("   Usage Page: 0x{:04x}", device_info.usage_page());
                    target_device = Some(device);
                    break;
                }
                Err(e) => {
                    println!("❌ Could not open: {}", e);
                    return;
                }
            }
        }
    }
    
    let device = match target_device {
        Some(d) => d,
        None => {
            eprintln!("❌ Could not find Usage 0x{:04x} endpoint!", TARGET_USAGE);
            return;
        }
    };
    
    println!();
    println!("📡 Monitoring for events...");
    println!("   Press buttons on your Fifine device!");
    println!("   Press Ctrl+C to stop\n");
    println!("{}", "═".repeat(70));
    println!();
    
    let mut buf = [0u8; 512];
    let mut event_count = 0;
    let mut handshake_count = 0;
    
    loop {
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                event_count += 1;
                
                // Check if it's a handshake (ACK OK)
                let is_handshake = size >= 3 && buf[0] == 0x41 && buf[1] == 0x43 && buf[2] == 0x4b;
                
                if is_handshake {
                    handshake_count += 1;
                    print!(".");
                    if handshake_count % 50 == 0 {
                        println!(" [{}]", handshake_count);
                    }
                    std::io::Write::flush(&mut std::io::stdout()).ok();
                } else {
                    // Not a handshake - BUTTON EVENT!
                    println!("\n🎯 EVENT #{} - {} bytes", event_count, size);
                    println!("   ┌─ Raw Hex:");
                    print!("   │  ");
                    for i in 0..size.min(64) {
                        print!("{:02x} ", buf[i]);
                        if (i + 1) % 16 == 0 && i < size - 1 {
                            print!("\n   │  ");
                        }
                    }
                    println!();
                    
                    // Parse button data
                    if size >= 4 {
                        println!("   ├─ Parsed:");
                        println!("   │  Byte[0] = 0x{:02x} ({:3}) {:08b}", buf[0], buf[0], buf[0]);
                        println!("   │  Byte[1] = 0x{:02x} ({:3}) {:08b}", buf[1], buf[1], buf[1]);
                        println!("   │  Byte[2] = 0x{:02x} ({:3}) {:08b}", buf[2], buf[2], buf[2]);
                        println!("   │  Byte[3] = 0x{:02x} ({:3}) {:08b}", buf[3], buf[3], buf[3]);
                        
                        // Look for non-zero bytes
                        let non_zero: Vec<usize> = buf[..size]
                            .iter()
                            .enumerate()
                            .filter(|(_, &b)| b != 0)
                            .map(|(i, _)| i)
                            .collect();
                        
                        if !non_zero.is_empty() && non_zero.len() <= 10 {
                            println!("   └─ Non-zero positions: {:?}", non_zero);
                        }
                    }
                    
                    println!("{}", "─".repeat(70));
                    println!();
                }
            }
            Ok(_) => {
                // Timeout - no data
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                eprintln!("\n❌ Read error: {}", e);
                break;
            }
        }
    }
}
