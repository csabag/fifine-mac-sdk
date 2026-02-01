use hidapi::HidApi;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;

fn main() {
    println!("🎛️  Fifine D6 - Simultaneous Dual Endpoint Test");
    println!("{}", "=".repeat(55));
    println!();

    let api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            eprintln!("❌ Failed to initialize HID API: {}", e);
            return;
        }
    };

    println!("🔍 Opening both endpoints simultaneously...");
    println!();

    // Find both endpoints
    let devices: Vec<_> = api
        .device_list()
        .filter(|dev| dev.vendor_id() == FIFINE_VID && dev.product_id() == FIFINE_PID)
        .collect();

    if devices.len() < 2 {
        eprintln!("❌ Expected 2 endpoints, found {}", devices.len());
        return;
    }

    let ctrl_info = devices.iter().find(|dev| dev.usage() == 0x0001);
    let event_info = devices.iter().find(|dev| dev.usage() == 0x0002);

    if ctrl_info.is_none() || event_info.is_none() {
        eprintln!("❌ Could not find both endpoints!");
        return;
    }

    // Open both devices
    let ctrl_device = match ctrl_info.unwrap().open_device(&api) {
        Ok(dev) => {
            println!("✅ Control endpoint (0x0001) opened");
            dev
        }
        Err(e) => {
            eprintln!("❌ Failed to open control endpoint: {}", e);
            return;
        }
    };

    let event_device = match event_info.unwrap().open_device(&api) {
        Ok(dev) => {
            println!("✅ Event endpoint (0x0002) opened");
            dev
        }
        Err(e) => {
            eprintln!("❌ Failed to open event endpoint: {}", e);
            return;
        }
    };

    println!();
    println!("🧪 Test 1: Send CRT CONNECT on 0x0001, listen on 0x0002");
    println!("{}", "-".repeat(55));

    // Send CRT CONNECT with proper null-byte padding
    println!("📤 Sending: CRT\\0\\0CONNECT (on 0x0001)");
    let connect_cmd = b"CRT\x00\x00CONNECT";
    println!("   Hex: {:02x?}", connect_cmd);
    match ctrl_device.write(connect_cmd) {
        Ok(n) => println!("   Wrote {} bytes", n),
        Err(e) => {
            eprintln!("   ❌ Write failed: {}", e);
            return;
        }
    }

    // Give device time to process
    thread::sleep(Duration::from_millis(100));

    // Try to read on BOTH endpoints
    println!();
    println!("📥 Checking for responses...");

    let mut buf_ctrl = [0u8; 512];
    let mut buf_event = [0u8; 512];

    for attempt in 1..=10 {
        print!("   Attempt {}/10... ", attempt);
        io::stdout().flush().unwrap();

        // Try control endpoint first
        match ctrl_device.read_timeout(&mut buf_ctrl, 100) {
            Ok(size) if size > 0 => {
                println!("Response on CONTROL (0x0001): {} bytes", size);
                print_response(&buf_ctrl[..size], "0x0001");

                if check_ack_ok(&buf_ctrl[..size]) {
                    println!();
                    println!("🎉 SUCCESS! ACK OK received on control endpoint!");
                    monitor_continuous(&event_device);
                    return;
                }
                continue;
            }
            _ => {}
        }

        // Try event endpoint
        match event_device.read_timeout(&mut buf_event, 100) {
            Ok(size) if size > 0 => {
                println!("Response on EVENT (0x0002): {} bytes", size);
                print_response(&buf_event[..size], "0x0002");

                if check_ack_ok(&buf_event[..size]) {
                    println!();
                    println!("🎉 SUCCESS! ACK OK received on event endpoint!");
                    monitor_continuous(&event_device);
                    return;
                }
                continue;
            }
            _ => {}
        }

        println!("No response");
    }

    println!();
    println!("⚠️  No ACK OK received on either endpoint");
    println!();

    // Try alternative methods
    println!("🧪 Test 2: Trying with report ID prefix");
    println!("{}", "-".repeat(55));

    // Try with different report IDs
    for report_id in [0x00, 0x01, 0x02, 0x03] {
        print!("   Trying report ID 0x{:02x}... ", report_id);
        io::stdout().flush().unwrap();

        let mut cmd = vec![report_id];
        cmd.extend_from_slice(b"CRT\x00\x00CONNECT");

        match ctrl_device.write(&cmd) {
            Ok(_) => {
                thread::sleep(Duration::from_millis(50));

                // Check for response
                if let Ok(size) = event_device.read_timeout(&mut buf_event, 200) {
                    if size > 0 {
                        println!("Got {} bytes!", size);
                        print_response(&buf_event[..size], "0x0002");

                        if check_ack_ok(&buf_event[..size]) {
                            println!();
                            println!("🎉 SUCCESS with report ID 0x{:02x}!", report_id);
                            return;
                        }
                        continue;
                    }
                }
                println!("No response");
            }
            Err(e) => {
                println!("Write failed: {}", e);
            }
        }
    }

    println!();
    println!("🧪 Test 3: Monitor event endpoint for spontaneous data");
    println!("{}", "-".repeat(55));
    println!("   Press buttons on the device or wait 5 seconds...");
    println!();

    let mut packet_count = 0;
    for _ in 0..50 {
        match event_device.read_timeout(&mut buf_event, 100) {
            Ok(size) if size > 0 => {
                packet_count += 1;
                println!("📦 Packet #{} ({} bytes):", packet_count, size);
                print_response(&buf_event[..size], "spontaneous");
            }
            _ => {}
        }
    }

    if packet_count == 0 {
        println!("   (No spontaneous data received)");
    }

    println!();
    println!("📋 Test Summary:");
    println!("   ✅ Both endpoints opened successfully");
    println!("   ✅ CRT CONNECT sent on control endpoint");
    println!("   ❌ No ACK OK response detected");
    println!("   {} spontaneous packets received", packet_count);
    println!();
    println!("💡 Possible reasons:");
    println!("   • Device needs to be initialized by official app first");
    println!("   • CRT commands might need different format (line ending, etc.)");
    println!("   • Response might come as USB feature report");
    println!("   • Device might need specific HID descriptor setup");
}

fn print_response(data: &[u8], source: &str) {
    println!("   Source: {}", source);

    // Print hex
    print!("   HEX:   ");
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

    let has_ack = data[0] == b'A' && data[1] == b'C' && data[2] == b'K';
    let has_ok = data.windows(2).take(20).any(|w| w == b"OK");

    has_ack && has_ok
}

fn monitor_continuous(device: &hidapi::HidDevice) {
    println!();
    println!("📡 Continuing to monitor (10 seconds)...");
    println!("   Press buttons to see events!");
    println!();

    let mut buf = [0u8; 512];
    let mut count = 0;

    for _ in 0..100 {
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                count += 1;
                println!("📦 Event #{} ({} bytes):", count, size);
                print_response(&buf[..size], "event stream");
            }
            _ => {}
        }
    }

    if count > 0 {
        println!();
        println!("✅ Received {} additional events", count);
    }
}
