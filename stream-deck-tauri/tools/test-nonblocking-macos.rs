use hidapi::HidApi;
use std::thread;
use std::time::Duration;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🎯 Testing with non-blocking mode (macOS)\n");

    let api = HidApi::new().expect("Failed to initialize HID API");

    // Try opening with Usage 0x0002 specifically (the response endpoint)
    let devices: Vec<_> = api
        .device_list()
        .filter(|dev| dev.vendor_id() == VENDOR_ID && dev.product_id() == PRODUCT_ID)
        .collect();

    println!("Found {} interfaces:\n", devices.len());
    for (i, dev) in devices.iter().enumerate() {
        println!("  #{}: Usage 0x{:04x}, Path: {}",
            i, dev.usage(), dev.path().to_string_lossy());
    }
    println!();

    // Open the first device
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");
    println!("✅ Device opened\n");

    // Send command with macOS format
    let mut cmd = vec![0x03, 0x00, 0x00, 0x00, 0x42, 0x31, 0x07, 0x00];
    cmd.extend_from_slice(b"CRT\x00\x00DIS\x00\x00");

    println!("📤 Sending CRT DIS:");
    println!("   {:02x?}\n", cmd);

    match device.write(&cmd) {
        Ok(n) => println!("✅ Wrote {} bytes\n", n),
        Err(e) => {
            eprintln!("❌ Write failed: {}\n", e);
            return;
        }
    }

    println!("📥 Polling for response...\n");

    let mut buf = [0u8; 512];
    for i in 0..50 {  // Try 50 times over 5 seconds
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                println!("✅ Got {} bytes after {} attempts!\n", size, i+1);
                println!("   Hex: {:02x?}", &buf[..size.min(64)]);

                let ascii: String = buf[..size.min(64)]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("   ASCII: {}\n", ascii);

                if buf[..size].windows(3).any(|w| w == b"ACK") {
                    println!("🎉🎉🎉 SUCCESS! Got ACK on macOS! 🎉🎉🎉\n");
                }
                return;
            }
            Ok(_) => {
                // No data yet, this is normal in non-blocking mode
                if i % 10 == 0 {
                    print!(".");
                    std::io::Write::flush(&mut std::io::stdout()).unwrap();
                }
            }
            Err(e) => {
                println!("\n❌ Read error: {}", e);
                return;
            }
        }

        thread::sleep(Duration::from_millis(100));
    }

    println!("\n\n⚠️ No response after 5 seconds");
    println!("\nTrying to read any pending data...");

    // One last check
    match device.read_timeout(&mut buf, 100) {
        Ok(size) if size > 0 => {
            println!("Found pending data: {:02x?}", &buf[..size]);
        }
        _ => println!("No pending data"),
    }
}
