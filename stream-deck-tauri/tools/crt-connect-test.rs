use hidapi::HidApi;
use std::io::{self, Write};

// Fifine Amploigame D6 constants
const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🎛️  Fifine D6 CRT Protocol Test");
    println!("{}", "=".repeat(50));
    println!();

    // Initialize HID API
    let api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            eprintln!("❌ Failed to initialize HID API: {}", e);
            return;
        }
    };

    // Open the device
    println!("🔌 Opening Fifine D6 (VID: 0x{:04x}, PID: 0x{:04x})...", VENDOR_ID, PRODUCT_ID);
    let device = match api.open(VENDOR_ID, PRODUCT_ID) {
        Ok(dev) => {
            println!("✅ Device opened successfully");
            dev
        }
        Err(e) => {
            eprintln!("❌ Failed to open device: {}", e);
            eprintln!();
            eprintln!("Tip: Make sure the device is connected and not in use by another app");
            return;
        }
    };

    // Get device info
    if let Ok(Some(mfr)) = device.get_manufacturer_string() {
        println!("   Manufacturer: {}", mfr);
    }
    if let Ok(Some(prod)) = device.get_product_string() {
        println!("   Product: {}", prod);
    }
    if let Ok(Some(serial)) = device.get_serial_number_string() {
        println!("   Serial: {}", serial);
    }
    println!();

    // Send CRT CONNECT command with proper null-byte padding
    // Format: CRT\0\0CONNECT
    println!("📤 Sending: CRT\\0\\0CONNECT");
    let connect_cmd = b"CRT\x00\x00CONNECT";

    println!("   Hex: {:02x?}", connect_cmd);

    match device.write(connect_cmd) {
        Ok(bytes_written) => {
            println!("✅ Wrote {} bytes", bytes_written);
        }
        Err(e) => {
            eprintln!("❌ Failed to write: {}", e);
            return;
        }
    }

    println!();
    println!("📥 Waiting for ACK OK response...");

    // Try to read response
    let mut buf = [0u8; 512];

    for attempt in 1..=10 {
        print!("   Attempt {}/10... ", attempt);
        io::stdout().flush().unwrap();

        match device.read_timeout(&mut buf, 500) {
            Ok(size) if size > 0 => {
                println!("Got {} bytes!", size);

                // Display hex dump
                println!();
                println!("📊 Hex dump:");
                print_hex_dump(&buf[..size]);

                // Try to interpret as ASCII
                println!();
                println!("📝 ASCII interpretation:");
                let ascii_str = buf[..size]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect::<String>();
                println!("   {}", ascii_str);

                // Check for ACK OK pattern
                if size >= 6 {
                    let has_ack = buf[0] == b'A' && buf[1] == b'C' && buf[2] == b'K';
                    let has_ok = buf.windows(2).any(|w| w == b"OK");

                    if has_ack && has_ok {
                        println!();
                        println!("🎉 SUCCESS! Received ACK OK response!");
                        println!();

                        // Continue monitoring for more data
                        println!("📡 Monitoring for additional responses (10 seconds)...");
                        monitor_device(&device, 10);

                        return;
                    }
                }

                println!("   (Not an ACK OK response, continuing...)");
            }
            Ok(_) => {
                println!("Timeout");
            }
            Err(e) => {
                println!("Error: {}", e);
            }
        }
    }

    println!();
    println!("⚠️  No ACK OK response received after 10 attempts");
    println!();
    println!("Possible issues:");
    println!("  • Device may need to be in a specific mode");
    println!("  • Wrong HID endpoint (try different usage page)");
    println!("  • Command format needs adjustment");
    println!("  • Device requires different initialization sequence");
}

fn print_hex_dump(data: &[u8]) {
    for (i, chunk) in data.chunks(16).enumerate() {
        print!("   {:04x}:  ", i * 16);

        // Hex values
        for (j, &byte) in chunk.iter().enumerate() {
            print!("{:02x} ", byte);
            if j == 7 {
                print!(" ");
            }
        }

        // Padding if less than 16 bytes
        for _ in chunk.len()..16 {
            print!("   ");
        }

        print!(" |");

        // ASCII representation
        for &byte in chunk {
            let ch = if byte >= 32 && byte < 127 {
                byte as char
            } else {
                '.'
            };
            print!("{}", ch);
        }

        println!("|");
    }
}

fn monitor_device(device: &hidapi::HidDevice, seconds: u64) {
    let mut buf = [0u8; 512];
    let end_time = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
    let mut packet_count = 0;

    while std::time::Instant::now() < end_time {
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                packet_count += 1;
                println!();
                println!("📦 Packet #{} ({} bytes):", packet_count, size);
                print_hex_dump(&buf[..size]);

                // Check for ASCII content
                let ascii_str = buf[..size]
                    .iter()
                    .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                    .collect::<String>();
                println!("   ASCII: {}", ascii_str);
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
        println!("   (No additional data received)");
    } else {
        println!();
        println!("✅ Received {} packets total", packet_count);
    }
}
