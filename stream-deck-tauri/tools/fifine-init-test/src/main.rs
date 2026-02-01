use hidapi::{HidApi, HidDevice};
use colored::*;
use std::thread;
use std::time::Duration;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("{}", "🔬 Fifine Initialization Test".bright_cyan().bold());
    println!("{}", "==============================".bright_cyan());
    println!();
    
    let api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            eprintln!("{} {}", "❌ Failed to init HID API:".red(), e);
            return;
        }
    };
    
    // Open device
    let device = match api.open(VENDOR_ID, PRODUCT_ID) {
        Ok(device) => {
            println!("{}", "✅ Connected to Fifine D6".green());
            device
        }
        Err(e) => {
            eprintln!("{} {}", "❌ Failed to open device:".red(), e);
            eprintln!("   Make sure:");
            eprintln!("   - Device is plugged in");
            eprintln!("   - Fifine app is CLOSED");
            eprintln!("   - No other apps using it");
            return;
        }
    };
    
    println!();
    println!("{}", "📡 Step 1: Waiting for handshake from device...".bright_yellow());
    
    // Wait for handshake
    let handshake = match wait_for_handshake(&device) {
        Some(data) => {
            println!("{}", "✅ Received handshake!".green());
            print_hex("Handshake data:", &data);
            data
        }
        None => {
            eprintln!("{}", "⚠️  No handshake received".yellow());
            eprintln!("   The device might need the Fifine app to initialize it first.");
            eprintln!();
            eprintln!("   Try this:");
            eprintln!("   1. Start Fifine app");
            eprintln!("   2. Wait 5 seconds");
            eprintln!("   3. Quit Fifine app");
            eprintln!("   4. Run this tool immediately");
            return;
        }
    };
    
    println!();
    println!("{}", "📤 Step 2: Sending ACK response...".bright_yellow());
    
    // Try different ACK responses
    let responses = vec![
        ("Echo handshake", handshake.clone()),
        ("Simple ACK", vec![0x41, 0x43, 0x4b]),
        ("ACK+OK", vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b]),
        ("Full response", vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00, 0x05, 0x01]),
    ];
    
    for (name, response) in responses.iter() {
        println!();
        println!("{} {}...", "📤 Trying:".bright_cyan(), name.bright_white());
        
        match device.write(response) {
            Ok(_) => println!("   {} Sent {} bytes", "✓".green(), response.len()),
            Err(e) => {
                eprintln!("   {} Write failed: {}", "✗".red(), e);
                continue;
            }
        }
        
        // Wait for response
        thread::sleep(Duration::from_millis(100));
        
        // Check for any response
        if let Some(response_data) = try_read(&device, 200) {
            println!("   {} Device responded!", "✅".green());
            print_hex("   Response:", &response_data);
        }
    }
    
    println!();
    println!("{}", "📡 Step 3: Monitoring for button presses...".bright_yellow());
    println!("{}", "   Press buttons on your Fifine device!".bright_white());
    println!("{}", "   Press Ctrl+C to stop".bright_black());
    println!();
    
    // Monitor for 30 seconds
    let mut message_count = 0;
    let start = std::time::Instant::now();
    
    while start.elapsed().as_secs() < 30 {
        if let Some(data) = try_read(&device, 100) {
            message_count += 1;
            println!();
            println!("{} {}", format!("[Message #{}]", message_count).bright_cyan(), 
                     chrono::Local::now().format("%H:%M:%S%.3f").to_string().bright_black());
            print_hex("Data:", &data);
            analyze_button_data(&data);
        }
    }
    
    println!();
    if message_count == 0 {
        println!("{}", "⚠️  No messages received during monitoring".yellow());
        println!();
        println!("{}", "This suggests the device needs proper initialization.".yellow());
        println!();
        println!("{}", "Next steps:".bright_white().bold());
        println!("  1. Start the Fifine app");
        println!("  2. Let it initialize the device");
        println!("  3. Monitor USB traffic with:");
        println!("     sudo ./tools/packet-trace.sh");
        println!("  4. Press buttons in Fifine app");
        println!("  5. Capture the initialization sequence");
    } else {
        println!("{} Captured {} messages!", "🎉".green(), message_count);
    }
}

fn wait_for_handshake(device: &HidDevice) -> Option<Vec<u8>> {
    // Try to read handshake for up to 5 seconds
    for _ in 0..50 {
        if let Some(data) = try_read(device, 100) {
            // Check if it looks like the handshake (starts with ACK)
            if data.len() >= 3 && data[0] == 0x41 && data[1] == 0x43 && data[2] == 0x4b {
                return Some(data);
            }
            
            // Or just return the first data we get
            return Some(data);
        }
    }
    None
}

fn try_read(device: &HidDevice, timeout_ms: i32) -> Option<Vec<u8>> {
    let mut buf = [0u8; 512];
    
    match device.read_timeout(&mut buf, timeout_ms) {
        Ok(size) if size > 0 => Some(buf[..size].to_vec()),
        _ => None,
    }
}

fn print_hex(label: &str, data: &[u8]) {
    println!("{}", label.bright_white());
    
    // Print hex
    print!("   ");
    for (i, byte) in data.iter().take(64).enumerate() {
        if i > 0 && i % 16 == 0 {
            println!();
            print!("   ");
        }
        print!("{:02x} ", byte);
    }
    println!();
    
    // Print ASCII
    print!("   ASCII: ");
    for byte in data.iter().take(64) {
        let ch = if *byte >= 0x20 && *byte <= 0x7E {
            *byte as char
        } else {
            '.'
        };
        print!("{}", ch);
    }
    println!();
}

fn analyze_button_data(data: &[u8]) {
    if data.len() < 4 {
        return;
    }
    
    // Look for non-zero bytes (likely button indices)
    let non_zero: Vec<(usize, u8)> = data.iter()
        .enumerate()
        .filter(|(_, &b)| b != 0)
        .map(|(i, &b)| (i, b))
        .collect();
    
    if !non_zero.is_empty() {
        println!("   {} Non-zero bytes:", "🔍".bright_magenta());
        for (pos, val) in non_zero.iter().take(10) {
            println!("      Position {}: 0x{:02x} ({})", pos, val, val);
        }
    }
    
    // Check for common patterns
    if data[0] == 0x01 {
        println!("   {} Possible button event (header: 0x01)", "🎯".bright_green());
    }
    
    if data[0] == 0x02 {
        println!("   {} Possible button event (header: 0x02)", "🎯".bright_green());
    }
}
