use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🧪 Testing CRT CONNECT with exact USB capture format\n");

    let api = HidApi::new().expect("Failed to initialize HID API");
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");

    println!("✅ Device opened\n");

    // Format from USB capture: 04 00 01 01 00 02 00 00 | CRT 00 00 CONNECT 00 00
    let mut cmd = vec![0x04, 0x00, 0x01, 0x01, 0x00, 0x02, 0x00, 0x00];
    cmd.extend_from_slice(b"CRT\x00\x00CONNECT\x00\x00");

    println!("📤 Sending command with header:");
    println!("   Total length: {} bytes", cmd.len());
    println!("   Hex: {:02x?}", cmd);
    println!();

    match device.write(&cmd) {
        Ok(n) => println!("✅ Wrote {} bytes", n),
        Err(e) => {
            eprintln!("❌ Write failed: {}", e);
            return;
        }
    }

    println!("\n📥 Waiting for response...\n");

    let mut buf = [0u8; 512];
    for attempt in 1..=5 {
        print!("   Attempt {}/5... ", attempt);
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        match device.read_timeout(&mut buf, 1000) {
            Ok(size) if size > 0 => {
                println!("✅ Got {} bytes!\n", size);
                println!("   Hex: {:02x?}", &buf[..size]);

                let ascii: String = buf[..size]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("   ASCII: {}", ascii);

                // Check for ACK OK
                if buf[..size].windows(3).any(|w| w == b"ACK")
                    && buf[..size].windows(2).any(|w| w == b"OK") {
                    println!("\n🎉 SUCCESS! Device responded with ACK OK!\n");
                    return;
                }

                break;
            }
            Ok(_) => println!("Timeout"),
            Err(e) => println!("Error: {}", e),
        }
    }

    println!("\n⚠️ No ACK OK response received");
}
