use hidapi::HidApi;
use std::thread;
use std::time::Duration;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🧪 Testing: Send on 0x0001, Read on 0x0002\n");

    let api = HidApi::new().expect("Failed to initialize HID API");

    // Open control endpoint (0x0001)
    let ctrl_info = api.device_list()
        .find(|dev| dev.vendor_id() == VENDOR_ID
            && dev.product_id() == PRODUCT_ID
            && dev.usage() == 0x0001);

    let ctrl_device = match ctrl_info {
        Some(info) => {
            let dev = info.open_device(&api).expect("Failed to open control endpoint");
            println!("✅ Opened control endpoint (Usage 0x0001)");
            dev
        }
        None => {
            eprintln!("❌ Could not find control endpoint!");
            return;
        }
    };

    // Open event endpoint (0x0002)
    let event_info = api.device_list()
        .find(|dev| dev.vendor_id() == VENDOR_ID
            && dev.product_id() == PRODUCT_ID
            && dev.usage() == 0x0002);

    let event_device = match event_info {
        Some(info) => {
            let dev = info.open_device(&api).expect("Failed to open event endpoint");
            println!("✅ Opened event endpoint (Usage 0x0002)\n");
            dev
        }
        None => {
            eprintln!("❌ Could not find event endpoint!");
            return;
        }
    };

    // Send on control endpoint
    let cmd = b"CRT\x00\x00CONNECT\x00\x00";

    println!("📤 Sending on control endpoint:");
    println!("   Hex: {:02x?}\n", cmd);

    match ctrl_device.write(cmd) {
        Ok(n) => println!("✅ Wrote {} bytes to control endpoint\n", n),
        Err(e) => {
            eprintln!("❌ Write failed: {}\n", e);
            return;
        }
    }

    // Small delay
    thread::sleep(Duration::from_millis(100));

    // Listen on BOTH endpoints
    println!("📥 Listening for response...\n");

    let mut buf_ctrl = [0u8; 512];
    let mut buf_event = [0u8; 512];

    for attempt in 1..=20 {
        print!("   Attempt {}/20... ", attempt);
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        // Try control endpoint
        match ctrl_device.read_timeout(&mut buf_ctrl, 100) {
            Ok(size) if size > 0 => {
                println!("✅ Got {} bytes on CONTROL!\n", size);
                println!("   Hex: {:02x?}", &buf_ctrl[..size.min(64)]);

                let ascii: String = buf_ctrl[..size.min(64)]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("   ASCII: {}\n", ascii);

                if buf_ctrl[..size].windows(3).any(|w| w == b"ACK") {
                    println!("🎉 SUCCESS on control endpoint!\n");
                    return;
                }
                continue;
            }
            _ => {}
        }

        // Try event endpoint
        match event_device.read_timeout(&mut buf_event, 100) {
            Ok(size) if size > 0 => {
                println!("✅ Got {} bytes on EVENT!\n", size);
                println!("   Hex: {:02x?}", &buf_event[..size.min(64)]);

                let ascii: String = buf_event[..size.min(64)]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect();
                println!("   ASCII: {}\n", ascii);

                if buf_event[..size].windows(3).any(|w| w == b"ACK") {
                    println!("🎉 SUCCESS on event endpoint!\n");
                    return;
                }
                continue;
            }
            _ => {}
        }

        println!("Timeout");
    }

    println!("\n⚠️ No response on either endpoint");
    println!("\n💡 The device may require:");
    println!("   • Initialization by the official app first");
    println!("   • USB descriptor configuration or feature reports");
    println!("   • A different communication method entirely");
}
