use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🧪 Testing: CRT DIS as FIRST command (like Windows does)\n");

    let api = HidApi::new().expect("Failed to initialize HID API");
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");

    println!("✅ Device opened\n");

    // Send CRT DIS first (like Windows capture shows)
    let cmd = b"CRT\x00\x00DIS\x00\x00";

    println!("📤 Sending: CRT\\0\\0DIS\\0\\0 (FIRST COMMAND)");
    println!("   Hex: {:02x?}\n", cmd);

    match device.write(cmd) {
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
                    println!("🎉 SUCCESS! Device responded!\n");

                    // Now try sending more commands
                    println!("📤 Sending: CRT\\0\\0CONNECT\\0\\0");
                    let connect = b"CRT\x00\x00CONNECT\x00\x00";
                    device.write(connect).ok();

                    std::thread::sleep(std::time::Duration::from_millis(100));

                    if let Ok(size) = device.read_timeout(&mut buf, 500) {
                        if size > 0 {
                            println!("   Got response: {:02x?}", &buf[..size.min(32)]);
                        }
                    }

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
