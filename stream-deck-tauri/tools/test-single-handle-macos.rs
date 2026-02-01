use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🎯 Testing with single device handle (macOS format)\n");

    let api = HidApi::new().expect("Failed to initialize HID API");

    // Open the device (hidapi should handle both endpoints internally)
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");

    println!("✅ Device opened\n");

    // macOS format with Report ID 0x03
    let mut cmd = vec![0x03, 0x00, 0x00, 0x00, 0x42, 0x31, 0x07, 0x00];
    cmd.extend_from_slice(b"CRT\x00\x00DIS\x00\x00");

    println!("📤 Sending CRT DIS (macOS format with Report ID 0x03):");
    println!("   {:02x?}\n", cmd);

    match device.write(&cmd) {
        Ok(n) => println!("✅ Wrote {} bytes\n", n),
        Err(e) => {
            eprintln!("❌ Write failed: {}\n", e);
            return;
        }
    }

    println!("📥 Reading response from same device handle...\n");

    let mut buf = [0u8; 512];
    for attempt in 1..=15 {
        print!("   Attempt {}/15... ", attempt);
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        match device.read_timeout(&mut buf, 1000) {
            Ok(size) if size > 0 => {
                println!("✅ Got {} bytes!\n", size);
                println!("   Hex: {:02x?}", &buf[..size.min(64)]);

                let ascii: String = buf[..size.min(64)]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("   ASCII: {}\n", ascii);

                if buf[..size].windows(3).any(|w| w == b"ACK") {
                    println!("🎉🎉🎉 SUCCESS! Device responded on macOS! 🎉🎉🎉\n");
                    println!("The device IS working on macOS with:");
                    println!("  - Report ID: 0x03");
                    println!("  - Header: 03 00 00 00 42 31 07 00");
                    println!("  - Single device handle for read/write\n");
                    return;
                }

                println!("Got response but no ACK - device is responding!\n");
                return;
            }
            Ok(_) => println!("Timeout"),
            Err(e) => {
                println!("Error: {}", e);
                break;
            }
        }
    }

    println!("\n⚠️ No response - trying to send CRT CONNECT instead...\n");

    // Maybe we need CRT CONNECT first?
    let mut cmd2 = vec![0x03, 0x00, 0x00, 0x00, 0x42, 0x31, 0x07, 0x00];
    cmd2.extend_from_slice(b"CRT\x00\x00CONNECT\x00\x00");

    println!("📤 Sending CRT CONNECT:");
    println!("   {:02x?}\n", cmd2);

    device.write(&cmd2).ok();

    std::thread::sleep(std::time::Duration::from_millis(200));

    for attempt in 1..=5 {
        print!("   Attempt {}/5... ", attempt);
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        if let Ok(size) = device.read_timeout(&mut buf, 500) {
            if size > 0 {
                println!("✅ Got {} bytes!", size);
                println!("   {:02x?}", &buf[..size.min(32)]);

                let ascii: String = buf[..size]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("   ASCII: {}", ascii);
                return;
            }
        }
        println!("Timeout");
    }
}
