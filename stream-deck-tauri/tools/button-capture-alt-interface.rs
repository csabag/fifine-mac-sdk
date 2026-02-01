use hidapi::HidApi;
use std::time::Duration;
use std::thread;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🎯 Fifine Button Capture - Alternative Interfaces\n");
    
    let api = HidApi::new().expect("Failed to init HID API");
    
    // List all interfaces
    println!("Available interfaces:");
    for device_info in api.device_list() {
        if device_info.vendor_id() == VENDOR_ID && device_info.product_id() == PRODUCT_ID {
            println!("  Interface {}: {:?}", device_info.interface_number(), device_info.path());
        }
    }
    println!();
    
    // Try to open interface 1 or 2 (not 0, which Fifine app uses)
    let mut device = None;
    let mut interface_num = -1;
    
    for device_info in api.device_list() {
        if device_info.vendor_id() == VENDOR_ID && device_info.product_id() == PRODUCT_ID {
            let interface = device_info.interface_number();
            if interface != 0 {  // Skip interface 0
                match device_info.open_device(&api) {
                    Ok(d) => {
                        println!("✅ Connected to Interface {}", interface);
                        device = Some(d);
                        interface_num = interface;
                        break;
                    }
                    Err(e) => {
                        println!("⚠️  Could not open Interface {}: {}", interface, e);
                    }
                }
            }
        }
    }
    
    let device = match device {
        Some(d) => d,
        None => {
            eprintln!("❌ Could not open any alternative interface!");
            eprintln!("   The Fifine app might be blocking all interfaces.");
            return;
        }
    };
    
    println!();
    println!("📡 Monitoring Interface {} for button presses...", interface_num);
    println!("   Start the Fifine app now!");
    println!("   Then press buttons on your device.");
    println!("   Press Ctrl+C to stop\n");
    println!("{}", "─".repeat(60));
    
    let mut buf = [0u8; 512];
    let mut event_count = 0;
    
    loop {
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                event_count += 1;
                println!("\n🔘 Event #{} ({} bytes)", event_count, size);
                
                // Print hex (first 32 bytes)
                print!("   Hex: ");
                for i in 0..size.min(32) {
                    print!("{:02x} ", buf[i]);
                    if (i + 1) % 16 == 0 && i < size - 1 {
                        print!("\n        ");
                    }
                }
                if size > 32 {
                    print!("... ({} more bytes)", size - 32);
                }
                println!();
                
                println!("{}", "─".repeat(60));
            }
            Ok(_) => {
                // Timeout, no data
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                eprintln!("\n❌ Read error: {}", e);
                break;
            }
        }
    }
}
