use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🔍 Enumerating ALL Fifine HID Paths\n");
    
    let api = HidApi::new().expect("Failed to init HID API");
    
    let mut paths = Vec::new();
    
    for device_info in api.device_list() {
        if device_info.vendor_id() == VENDOR_ID && device_info.product_id() == PRODUCT_ID {
            let path = device_info.path();
            let interface = device_info.interface_number();
            let usage_page = device_info.usage_page();
            let usage = device_info.usage();
            
            println!("Device found:");
            println!("  Path: {:?}", path);
            println!("  Interface: {}", interface);
            println!("  Usage Page: 0x{:04x}", usage_page);
            println!("  Usage: 0x{:04x}", usage);
            
            if let Some(serial) = device_info.serial_number() {
                println!("  Serial: {}", serial);
            }
            
            paths.push((path.to_owned(), interface, usage_page, usage));
            println!();
        }
    }
    
    if paths.is_empty() {
        println!("❌ No devices found!");
        return;
    }
    
    println!("Found {} HID path(s)", paths.len());
    println!("\nTrying to open each one:\n");
    
    for (i, (path, interface, usage_page, usage)) in paths.iter().enumerate() {
        println!("─────────────────────────────────────");
        println!("Attempting path #{} (Interface {}, UP:0x{:04x}, U:0x{:04x})", 
                 i, interface, usage_page, usage);
        
        match api.open_path(&path) {
            Ok(device) => {
                println!("✅ Successfully opened!");
                
                // Try to read
                let mut buf = [0u8; 512];
                print!("   Reading... ");
                match device.read_timeout(&mut buf, 1000) {
                    Ok(size) if size > 0 => {
                        println!("Got {} bytes!", size);
                        print!("   Data: ");
                        for i in 0..size.min(32) {
                            print!("{:02x} ", buf[i]);
                        }
                        println!();
                    }
                    Ok(_) => println!("Timeout (no data)"),
                    Err(e) => println!("Error: {}", e),
                }
            }
            Err(e) => {
                println!("❌ Failed to open: {}", e);
            }
        }
        println!();
    }
}
