use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🔍 Detailed HID Device Information\n");
    println!("{}", "=".repeat(70));

    let api = HidApi::new().expect("Failed to initialize HID API");

    let devices: Vec<_> = api
        .device_list()
        .filter(|dev| dev.vendor_id() == VENDOR_ID && dev.product_id() == PRODUCT_ID)
        .collect();

    println!("Found {} HID interface(s)\n", devices.len());

    for (i, dev) in devices.iter().enumerate() {
        println!("Interface #{}", i);
        println!("{}", "-".repeat(70));
        println!("  Path: {}", dev.path().to_string_lossy());
        println!("  Vendor ID: 0x{:04x}", dev.vendor_id());
        println!("  Product ID: 0x{:04x}", dev.product_id());
        println!("  Serial: {:?}", dev.serial_number());
        println!("  Release: 0x{:04x}", dev.release_number());
        println!("  Manufacturer: {:?}", dev.manufacturer_string());
        println!("  Product: {:?}", dev.product_string());
        println!("  Usage Page: 0x{:04x}", dev.usage_page());
        println!("  Usage: 0x{:04x}", dev.usage());
        println!("  Interface: {}", dev.interface_number());

        // Try to open and get more info
        match dev.open_device(&api) {
            Ok(device) => {
                println!("\n  ✅ Successfully opened!");

                // Try to get indexed strings
                if let Ok(Some(s)) = device.get_indexed_string(0) {
                    println!("  String 0: {}", s);
                }
                if let Ok(Some(s)) = device.get_indexed_string(1) {
                    println!("  String 1: {}", s);
                }
                if let Ok(Some(s)) = device.get_indexed_string(2) {
                    println!("  String 2: {}", s);
                }

                // Try to get a feature report
                println!("\n  Testing feature report reads:");
                for report_id in 0..5 {
                    let mut buf = [report_id; 64];
                    match device.get_feature_report(&mut buf) {
                        Ok(size) => {
                            if size > 0 {
                                println!("    Report 0x{:02x}: {} bytes - {:02x?}", report_id, size, &buf[..size.min(16)]);
                            }
                        }
                        Err(e) => {
                            // Only print if not "invalid parameter" (expected for non-existent reports)
                            let err_str = format!("{}", e);
                            if !err_str.contains("invalid parameter") && !err_str.contains("invalid") {
                                println!("    Report 0x{:02x}: Error - {}", report_id, e);
                            }
                        }
                    }
                }
            }
            Err(e) => {
                println!("\n  ❌ Failed to open: {}", e);
            }
        }

        println!();
    }
}
