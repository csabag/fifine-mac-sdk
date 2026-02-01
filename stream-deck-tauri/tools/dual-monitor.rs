use hidapi::HidApi;
use std::time::Duration;
use std::thread;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🎯 Dual HID Endpoint Monitor\n");
    println!("Monitoring BOTH HID endpoints simultaneously!");
    println!("Press buttons on your Fifine device now!\n");
    println!("{}\n", "═".repeat(70));
    
    let api = HidApi::new().expect("Failed to init HID API");
    
    let mut devices = Vec::new();
    
    // Open both HID endpoints
    for device_info in api.device_list() {
        if device_info.vendor_id() == VENDOR_ID && device_info.product_id() == PRODUCT_ID {
            let usage = device_info.usage();
            match device_info.open_device(&api) {
                Ok(device) => {
                    println!("✅ Connected to Usage 0x{:04x}", usage);
                    devices.push((device, usage));
                }
                Err(e) => {
                    println!("⚠️  Could not open Usage 0x{:04x}: {}", usage, e);
                }
            }
        }
    }
    
    if devices.is_empty() {
        eprintln!("❌ Could not open any device!");
        return;
    }
    
    println!();
    
    let running = Arc::new(AtomicBool::new(true));
    let mut handles = vec![];
    
    // Spawn thread for each device
    for (device, usage) in devices {
        let running = Arc::clone(&running);
        let handle = thread::spawn(move || {
            monitor_endpoint(device, usage, running);
        });
        handles.push(handle);
    }
    
    // Wait for threads
    for handle in handles {
        let _ = handle.join();
    }
}

fn monitor_endpoint(device: hidapi::HidDevice, usage: u16, running: Arc<AtomicBool>) {
    let mut buf = [0u8; 512];
    let mut event_count = 0;
    
    loop {
        if !running.load(Ordering::Relaxed) {
            break;
        }
        
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                event_count += 1;
                
                // Check if it's NOT a handshake
                let is_handshake = buf[0] == 0x41 && buf[1] == 0x43 && buf[2] == 0x4b;
                
                if !is_handshake {
                    // This might be a button event!
                    println!("\n🎯 [Usage 0x{:04x}] Event #{} - {} bytes", usage, event_count, size);
                    println!("   ┌─ Hex: ", );
                    print!("   │  ");
                    for i in 0..size.min(48) {
                        print!("{:02x} ", buf[i]);
                        if (i + 1) % 16 == 0 && i < size - 1 {
                            print!("\n   │  ");
                        }
                    }
                    if size > 48 {
                        print!("... ({} more bytes)", size - 48);
                    }
                    println!();
                    
                    // Analyze potential button data
                    if size >= 4 {
                        println!("   ├─ Byte 0 (Report ID?): 0x{:02x} ({})", buf[0], buf[0]);
                        println!("   ├─ Byte 1 (Event Type?): 0x{:02x} ({})", buf[1], buf[1]);
                        println!("   ├─ Byte 2 (Button/Data?): 0x{:02x} ({}) = {:08b}", buf[2], buf[2], buf[2]);
                        println!("   └─ Byte 3 (State?): 0x{:02x} ({}) = {:08b}", buf[3], buf[3], buf[3]);
                    }
                    println!("{}", "─".repeat(70));
                } else {
                    // Handshake - show compact
                    print!(".");
                    if event_count % 50 == 0 {
                        print!(" [{} handshakes]\n", event_count);
                    }
                    std::io::Write::flush(&mut std::io::stdout()).ok();
                }
            }
            Ok(_) => {
                // Timeout, no data
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                eprintln!("\n❌ [Usage 0x{:04x}] Read error: {}", usage, e);
                break;
            }
        }
    }
}
