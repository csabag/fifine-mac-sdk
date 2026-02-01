use hidapi::HidApi;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;

fn main() {
    println!("🎛️  Fifine D6 - Complete CRT Protocol Test");
    println!("{}", "=".repeat(55));
    println!();

    let api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            eprintln!("❌ Failed to initialize HID API: {}", e);
            return;
        }
    };

    // Test on Usage 0x0001 (control endpoint)
    test_endpoint(&api, 0x0001, "Control");

    println!();
    println!("{}", "=".repeat(55));
    println!();

    // Test on Usage 0x0002 (event endpoint)
    test_endpoint(&api, 0x0002, "Event");
}

fn test_endpoint(api: &HidApi, usage: u16, name: &str) {
    println!("📡 Testing {} Endpoint (Usage 0x{:04x})", name, usage);
    println!("{}", "-".repeat(55));
    println!();

    let dev_info = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID
                && dev.product_id() == FIFINE_PID
                && dev.usage() == usage
        });

    if dev_info.is_none() {
        println!("⚠️  Endpoint not found, skipping");
        return;
    }

    let device = match dev_info.unwrap().open_device(api) {
        Ok(dev) => {
            println!("✅ Opened endpoint");
            dev
        }
        Err(e) => {
            eprintln!("❌ Failed to open: {}", e);
            return;
        }
    };

    println!();

    // Test different command formats with proper null-byte padding
    let test_cases = vec![
        ("NULL-PADDED (CORRECT)", b"CRT\x00\x00CONNECT".to_vec()),
        ("With trailing \\n", b"CRT\x00\x00CONNECT\n".to_vec()),
        ("With trailing \\r\\n", b"CRT\x00\x00CONNECT\r\n".to_vec()),
        ("With trailing \\0", b"CRT\x00\x00CONNECT\0".to_vec()),
        ("OLD WRONG FORMAT", b"CRT CONNECT".to_vec()),
    ];

    for (desc, cmd) in test_cases {
        println!("🧪 Test: {} ({} bytes)", desc, cmd.len());

        // Send command
        print!("   📤 Sending... ");
        io::stdout().flush().unwrap();

        match device.write(&cmd) {
            Ok(n) => println!("✅ {} bytes written", n),
            Err(e) => {
                println!("❌ Write failed: {}", e);
                continue;
            }
        }

        // Small delay for device processing
        thread::sleep(Duration::from_millis(100));

        // Try to read response
        let mut buf = [0u8; 512];
        print!("   📥 Reading... ");
        io::stdout().flush().unwrap();

        let mut got_response = false;
        for _ in 0..3 {
            match device.read_timeout(&mut buf, 200) {
                Ok(size) if size > 0 => {
                    println!("✅ {} bytes received!", size);
                    print_response(&buf[..size]);

                    if check_ack_ok(&buf[..size]) {
                        println!();
                        println!("🎉 SUCCESS! ACK OK detected with: {}", desc);
                        println!();
                        monitor_for_events(&device);
                        return;
                    }

                    got_response = true;
                    break;
                }
                _ => {}
            }
        }

        if !got_response {
            println!("⏱️  Timeout");
        }

        println!();
    }

    // Try with report IDs (using correct null-padded format)
    println!("🧪 Testing with report ID prefixes (null-padded)");
    println!();

    for report_id in [0x00, 0x01, 0x02, 0x03, 0x04, 0x05] {
        print!("   Report ID 0x{:02x}... ", report_id);
        io::stdout().flush().unwrap();

        let mut cmd = vec![report_id];
        cmd.extend_from_slice(b"CRT\x00\x00CONNECT");

        match device.write(&cmd) {
            Ok(_) => {
                thread::sleep(Duration::from_millis(50));

                let mut buf = [0u8; 512];
                if let Ok(size) = device.read_timeout(&mut buf, 200) {
                    if size > 0 {
                        println!("✅ {} bytes", size);
                        print_response(&buf[..size]);

                        if check_ack_ok(&buf[..size]) {
                            println!();
                            println!("🎉 SUCCESS with report ID 0x{:02x}!", report_id);
                            return;
                        }
                        continue;
                    }
                }
                println!("⏱️  Timeout");
            }
            Err(e) => {
                println!("❌ {}", e);
            }
        }
    }

    println!();
    println!("🧪 Monitoring for spontaneous data (press device buttons)");
    println!();

    let mut buf = [0u8; 512];
    let mut count = 0;

    for _ in 0..30 {
        match device.read_timeout(&mut buf, 200) {
            Ok(size) if size > 0 => {
                count += 1;
                println!("📦 Packet #{} ({} bytes):", count, size);
                print_response(&buf[..size]);
                println!();
            }
            _ => {}
        }
    }

    if count == 0 {
        println!("   ⚠️  No data received");
        println!();
        println!("💡 Possible issues:");
        println!("   • Device may need initialization by official app first");
        println!("   • Different USB interface may be needed");
        println!("   • Command format may differ from USB capture");
    } else {
        println!("   ✅ Received {} packets", count);
    }

    println!();
}

fn print_response(data: &[u8]) {
    let display_len = data.len().min(64);

    // Hex dump
    print!("      HEX:   ");
    for &byte in &data[..display_len] {
        print!("{:02x} ", byte);
    }
    if data.len() > display_len {
        print!("...");
    }
    println!();

    // ASCII
    print!("      ASCII: ");
    for &byte in &data[..display_len] {
        let ch = if byte >= 0x20 && byte <= 0x7E {
            byte as char
        } else {
            '.'
        };
        print!("{}", ch);
    }
    if data.len() > display_len {
        print!("...");
    }
    println!();
}

fn check_ack_ok(data: &[u8]) -> bool {
    if data.len() < 6 {
        return false;
    }

    // Check for "ACK" anywhere in first 10 bytes
    let has_ack = data.windows(3)
        .take(10)
        .any(|w| w == b"ACK");

    // Check for "OK" anywhere in first 20 bytes
    let has_ok = data.windows(2)
        .take(20)
        .any(|w| w == b"OK");

    has_ack && has_ok
}

fn monitor_for_events(device: &hidapi::HidDevice) {
    println!("📡 Monitoring for additional events (10 seconds)");
    println!("   Press buttons on the device!");
    println!();

    let mut buf = [0u8; 512];
    let mut count = 0;

    for _ in 0..100 {
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                count += 1;
                println!("📦 Event #{} ({} bytes):", count, size);
                print_response(&buf[..size]);
                println!();
            }
            _ => {}
        }
    }

    if count == 0 {
        println!("   (No additional events)");
    } else {
        println!("   ✅ Total: {} events", count);
    }
    println!();
}
