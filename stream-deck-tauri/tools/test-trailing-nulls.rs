use hidapi::HidApi;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🧪 Testing CRT CONNECT with trailing null bytes\n");

    let api = HidApi::new().expect("Failed to initialize HID API");

    // Try to open Usage 0x0002 endpoint (event endpoint)
    let dev_info = api.device_list()
        .find(|dev| dev.vendor_id() == VENDOR_ID
            && dev.product_id() == PRODUCT_ID
            && dev.usage() == 0x0002);

    if dev_info.is_none() {
        eprintln!("❌ Could not find Usage 0x0002 endpoint!");
        return;
    }

    let device = dev_info.unwrap().open_device(&api).expect("Failed to open device");
    println!("✅ Opened Usage 0x0002 endpoint\n");

    // Just the payload: CRT\0\0CONNECT\0\0 (with trailing nulls)
    let cmd = b"CRT\x00\x00CONNECT\x00\x00";

    println!("📤 Sending: CRT\\0\\0CONNECT\\0\\0");
    println!("   Length: {} bytes", cmd.len());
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

                if buf[..size].windows(3).any(|w| w == b"ACK")
                    && buf[..size].windows(2).any(|w| w == b"OK") {
                    println!("🎉 SUCCESS! Device responded with ACK OK!\n");
                    return;
                }

                break;
            }
            Ok(_) => println!("Timeout"),
            Err(e) => println!("Error: {}", e),
        }
    }

    println!("\n⚠️ No response received");
}
