use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🎯 Testing with Report ID 0x03 (macOS format)\n");

    let api = HidApi::new().expect("Failed to initialize HID API");
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");

    println!("✅ Device opened\n");

    // macOS format from capture: 03 00 00 00 42 31 07 00 43 52 54 00 00 44 49 53
    let mut cmd = vec![0x03, 0x00, 0x00, 0x00, 0x42, 0x31, 0x07, 0x00];
    cmd.extend_from_slice(b"CRT\x00\x00DIS\x00\x00");

    println!("📤 Sending CRT DIS with Report ID 0x03 (macOS format)");
    println!("   Hex: {:02x?}\n", cmd);

    match device.write(&cmd) {
        Ok(n) => println!("✅ Wrote {} bytes\n", n),
        Err(e) => {
            eprintln!("❌ Write failed: {}\n", e);
            return;
        }
    }

    println!("📥 Waiting for response...\n");

    let mut buf = [0u8; 512];
    for attempt in 1..=10 {
        print!("   Attempt {}/10... ", attempt);
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        match device.read_timeout(&mut buf, 500) {
            Ok(size) if size > 0 => {
                println!("✅ Got {} bytes!\n", size);
                println!("   Hex: {:02x?}", &buf[..size.min(64)]);

                let ascii: String = buf[..size.min(64)]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("   ASCII: {}\n", ascii);

                if buf[..size].windows(3).any(|w| w == b"ACK") {
                    println!("🎉 SUCCESS! Device responded with ACK!\n");
                    return;
                }
                break;
            }
            Ok(_) => println!("Timeout"),
            Err(e) => println!("Error: {}", e),
        }
    }

    println!("\n⚠️ No response");
}
