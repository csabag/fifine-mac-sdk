use hidapi::HidApi;
use std::io::{self, Write};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

fn main() {
    println!("🎛️  Fifine D6 CRT Protocol - Dual Endpoint Test");
    println!("{}", "=".repeat(55));
    println!();

    let api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            eprintln!("❌ Failed to initialize HID API: {}", e);
            return;
        }
    };

    println!("🔍 Scanning for Fifine D6 endpoints...");
    println!();

    // Find all Fifine D6 interfaces
    let devices: Vec<_> = api
        .device_list()
        .filter(|dev| dev.vendor_id() == FIFINE_VID && dev.product_id() == FIFINE_PID)
        .collect();

    if devices.is_empty() {
        eprintln!("❌ No Fifine D6 device found!");
        eprintln!("   Make sure the device is plugged in.");
        return;
    }

    println!("✅ Found {} interface(s):", devices.len());
    for (i, dev) in devices.iter().enumerate() {
        println!("   [{}] Usage: 0x{:04x}, Interface: {}, Path: {}",
            i,
            dev.usage(),
            dev.interface_number(),
            dev.path().to_string_lossy()
        );
    }
    println!();

    // Try to find Usage 0x0001 (control endpoint)
    let control_dev = devices.iter()
        .find(|dev| dev.usage() == 0x0001 || dev.interface_number() == 0);

    // Try to find Usage 0x0002 (event endpoint)
    let event_dev = devices.iter()
        .find(|dev| dev.usage() == 0x0002 || dev.interface_number() == 1);

    if let Some(ctrl_info) = control_dev {
        println!("📡 Testing Control Endpoint (Usage 0x{:04x})...", ctrl_info.usage());
        println!();

        match ctrl_info.open_device(&api) {
            Ok(ctrl_device) => {
                println!("✅ Opened control endpoint");

                // Send CRT CONNECT on control endpoint with proper null-byte padding
                println!("📤 Sending CRT\\0\\0CONNECT...");
                let connect_cmd = b"CRT\x00\x00CONNECT";
                println!("   Hex: {:02x?}", connect_cmd);
                match ctrl_device.write(connect_cmd) {
                    Ok(n) => println!("   Wrote {} bytes", n),
                    Err(e) => {
                        eprintln!("   ❌ Write failed: {}", e);
                        return;
                    }
                }

                println!();
                println!("📥 Listening on CONTROL endpoint for ACK OK...");

                let mut buf = [0u8; 512];
                for attempt in 1..=5 {
                    print!("   Attempt {}/5... ", attempt);
                    io::stdout().flush().unwrap();

                    match ctrl_device.read_timeout(&mut buf, 500) {
                        Ok(size) if size > 0 => {
                            println!("Got {} bytes!", size);
                            print_response(&buf[..size]);

                            if check_ack_ok(&buf[..size]) {
                                println!();
                                println!("🎉 SUCCESS on control endpoint!");
                                return;
                            }
                        }
                        Ok(_) => println!("Timeout"),
                        Err(e) => println!("Error: {}", e),
                    }
                }

                println!();
                println!("⚠️  No response on control endpoint");
                println!();
            }
            Err(e) => {
                eprintln!("❌ Failed to open control endpoint: {}", e);
            }
        }
    }

    // Now try event endpoint for responses
    if let Some(evt_info) = event_dev {
        println!("📡 Testing Event Endpoint (Usage 0x{:04x})...", evt_info.usage());
        println!();

        match evt_info.open_device(&api) {
            Ok(evt_device) => {
                println!("✅ Opened event endpoint");
                println!("📥 Monitoring for responses (5 seconds)...");
                println!();

                let mut buf = [0u8; 512];
                let mut packet_count = 0;

                for _ in 0..10 {
                    match evt_device.read_timeout(&mut buf, 500) {
                        Ok(size) if size > 0 => {
                            packet_count += 1;
                            println!("📦 Packet #{} ({} bytes):", packet_count, size);
                            print_response(&buf[..size]);

                            if check_ack_ok(&buf[..size]) {
                                println!();
                                println!("🎉 Got ACK OK on event endpoint!");
                            }
                        }
                        Ok(_) => {
                            // Timeout, continue
                        }
                        Err(e) => {
                            eprintln!("❌ Read error: {}", e);
                            break;
                        }
                    }
                }

                if packet_count == 0 {
                    println!("   (No data received)");
                }
            }
            Err(e) => {
                eprintln!("❌ Failed to open event endpoint: {}", e);
            }
        }
    }

    println!();
    println!("📋 Summary:");
    println!("   • CRT CONNECT sent successfully");
    println!("   • No ACK OK response received on either endpoint");
    println!();
    println!("💡 Next steps:");
    println!("   1. Try opening BOTH endpoints simultaneously");
    println!("   2. Send command on one, listen on the other");
    println!("   3. Check if device needs USB feature report instead");
    println!("   4. Verify the CRT command format in your USB capture");
}

fn print_response(data: &[u8]) {
    // Print hex
    print!("   HEX: ");
    for &byte in data.iter().take(32) {
        print!("{:02x} ", byte);
    }
    if data.len() > 32 {
        print!("...");
    }
    println!();

    // Print ASCII
    print!("   ASCII: ");
    for &byte in data.iter().take(32) {
        let ch = if byte >= 0x20 && byte <= 0x7E {
            byte as char
        } else {
            '.'
        };
        print!("{}", ch);
    }
    if data.len() > 32 {
        print!("...");
    }
    println!();
}

fn check_ack_ok(data: &[u8]) -> bool {
    if data.len() < 6 {
        return false;
    }

    // Check for "ACK" at start
    let has_ack = data[0] == b'A' && data[1] == b'C' && data[2] == b'K';

    // Check for "OK" anywhere in first 20 bytes
    let has_ok = data.windows(2).take(20).any(|w| w == b"OK");

    has_ack && has_ok
}
