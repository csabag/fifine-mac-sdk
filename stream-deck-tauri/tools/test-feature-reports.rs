use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🧪 Testing CRT commands via FEATURE REPORTS\n");

    let api = HidApi::new().expect("Failed to initialize HID API");
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");

    println!("✅ Device opened\n");

    // Try sending CRT DIS via feature report
    let mut cmd = vec![0x00];  // Report ID 0
    cmd.extend_from_slice(b"CRT\x00\x00DIS\x00\x00");

    println!("📤 Sending CRT\\0\\0DIS\\0\\0 via send_feature_report()");
    println!("   Data: {:02x?}\n", cmd);

    match device.send_feature_report(&cmd) {
        Ok(_) => {
            println!("✅ Feature report sent!\n");

            // Try to read response
            std::thread::sleep(std::time::Duration::from_millis(100));

            let mut buf = [0u8; 64];
            for report_id in 0..5 {
                buf[0] = report_id;
                match device.get_feature_report(&mut buf) {
                    Ok(size) if size > 1 => {
                        let ascii: String = buf[1..size]
                            .iter()
                            .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                            .collect();

                        if ascii.contains("ACK") || ascii.contains("OK") {
                            println!("🎉 Got response on report 0x{:02x}!", report_id);
                            println!("   Data: {:02x?}", &buf[..size]);
                            println!("   ASCII: {}\n", ascii);
                            return;
                        }
                    }
                    _ => {}
                }
            }

            // Also try regular read
            println!("Trying regular read...");
            let mut read_buf = [0u8; 64];
            match device.read_timeout(&mut read_buf, 500) {
                Ok(size) if size > 0 => {
                    println!("✅ Got data via read(): {:02x?}", &read_buf[..size]);
                }
                _ => {
                    println!("No data via read()");
                }
            }
        }
        Err(e) => {
            eprintln!("❌ send_feature_report failed: {}\n", e);
        }
    }

    println!("\nTrying different approach: Send via write, check if feature reports change...\n");

    // Send via normal write
    let cmd2 = b"CRT\x00\x00CONNECT\x00\x00";
    println!("📤 Sending CRT\\0\\0CONNECT\\0\\0 via write()");
    device.write(cmd2).ok();

    std::thread::sleep(std::time::Duration::from_millis(100));

    // Check if any feature reports changed
    println!("Checking feature reports after write:\n");
    let mut buf = [0u8; 64];
    for report_id in 0..10 {
        buf[0] = report_id;
        if let Ok(size) = device.get_feature_report(&mut buf) {
            if size > 1 {
                let ascii: String = buf[1..size]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("  Report 0x{:02x}: {}", report_id, ascii);
            }
        }
    }
}
