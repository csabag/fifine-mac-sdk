use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🎯 Testing DUAL INTERFACE approach (macOS)\n");

    let api = HidApi::new().expect("Failed to initialize HID API");

    // Find both interfaces
    let devices: Vec<_> = api
        .device_list()
        .filter(|dev| dev.vendor_id() == VENDOR_ID && dev.product_id() == PRODUCT_ID)
        .collect();

    println!("Found {} interfaces\n", devices.len());

    if devices.len() < 2 {
        eprintln!("❌ Need 2 interfaces!");
        return;
    }

    // Open Usage 0x0001 for writing (control)
    let write_dev = devices.iter()
        .find(|dev| dev.usage() == 0x0001)
        .expect("No Usage 0x0001 device");

    let writer = write_dev.open_device(&api).expect("Failed to open write device");
    println!("✅ Opened Usage 0x0001 (control/write)");

    // Open Usage 0x0002 for reading (responses)
    let read_dev = devices.iter()
        .find(|dev| dev.usage() == 0x0002)
        .expect("No Usage 0x0002 device");

    let reader = read_dev.open_device(&api).expect("Failed to open read device");
    println!("✅ Opened Usage 0x0002 (responses)\n");

    // Send command on Usage 0x0001 with Report ID 0x03
    let mut cmd = vec![0x03, 0x00, 0x00, 0x00, 0x42, 0x31, 0x07, 0x00];
    cmd.extend_from_slice(b"CRT\x00\x00DIS\x00\x00");

    println!("📤 Sending CRT DIS on Usage 0x0001:");
    println!("   {:02x?}\n", cmd);

    match writer.write(&cmd) {
        Ok(n) => println!("✅ Wrote {} bytes\n", n),
        Err(e) => {
            eprintln!("❌ Write failed: {}\n", e);
            return;
        }
    }

    // Read response from Usage 0x0002
    println!("📥 Reading from Usage 0x0002...\n");

    let mut buf = [0u8; 512];
    for attempt in 1..=10 {
        print!("   Attempt {}/10... ", attempt);
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        match reader.read_timeout(&mut buf, 500) {
            Ok(size) if size > 0 => {
                println!("✅ Got {} bytes!\n", size);
                println!("   Hex: {:02x?}", &buf[..size.min(64)]);

                let ascii: String = buf[..size.min(64)]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("   ASCII: {}\n", ascii);

                if buf[..size].windows(3).any(|w| w == b"ACK") {
                    println!("🎉🎉🎉 SUCCESS! Got ACK response from macOS device! 🎉🎉🎉\n");
                    return;
                }
                return;
            }
            Ok(_) => println!("Timeout"),
            Err(e) => {
                println!("Error: {}", e);
                break;
            }
        }
    }

    println!("\n⚠️ No response received");
}
