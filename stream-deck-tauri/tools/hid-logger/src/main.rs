use hidapi::{HidApi, HidDevice};
use chrono::Local;
use colored::*;
use std::io::Write;
use std::fs::OpenOptions;
use std::time::Duration;
use std::thread;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("{}", "🔍 Fifine Amploigame D6 HID Logger".bright_cyan().bold());
    println!("{}", "==================================".bright_cyan());
    println!();
    
    let api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            eprintln!("{} {}", "❌ Failed to initialize HID API:".red(), e);
            return;
        }
    };
    
    // Open log file
    let log_filename = format!("fifine-hid-log-{}.txt", Local::now().format("%Y%m%d-%H%M%S"));
    let mut log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_filename)
        .expect("Failed to create log file");
    
    println!("{} {}", "📝 Logging to:".green(), log_filename.bright_white());
    println!();
    
    // Try to open both HID interfaces
    let mut devices = Vec::new();
    
    // Enumerate all matching devices
    for device_info in api.device_list() {
        if device_info.vendor_id() == VENDOR_ID && device_info.product_id() == PRODUCT_ID {
            match device_info.open_device(&api) {
                Ok(device) => {
                    let interface = device_info.interface_number();
                    println!("{} Interface {}", "✅ Connected to Fifine D6:".green(), interface);
                    
                    if let Ok(Some(manufacturer)) = device.get_manufacturer_string() {
                        println!("   Manufacturer: {}", manufacturer.bright_white());
                    }
                    if let Ok(Some(product)) = device.get_product_string() {
                        println!("   Product: {}", product.bright_white());
                    }
                    if let Ok(Some(serial)) = device.get_serial_number_string() {
                        println!("   Serial: {}", serial.bright_white());
                    }
                    
                    devices.push((device, interface));
                }
                Err(e) => {
                    eprintln!("{} {}", "⚠️  Could not open interface:".yellow(), e);
                }
            }
        }
    }
    
    if devices.is_empty() {
        eprintln!("{}", "❌ Could not open Fifine D6 device!".red());
        eprintln!();
        eprintln!("{}", "Common causes:".yellow());
        eprintln!("  1. {} Another app is using the device (Fifine app, Tauri app, etc.)", "🔒".yellow());
        eprintln!("  2. {} Device not connected", "🔌".yellow());
        eprintln!("  3. {} Permission issues (try: sudo cargo run --release)", "⚠️ ".yellow());
        eprintln!();
        eprintln!("{}", "To fix:".green().bold());
        eprintln!("  1. {} Close ALL apps using the Fifine device:", "🛑".green());
        eprintln!("     - Quit the official Fifine app");
        eprintln!("     - Quit the Tauri stream deck app");
        eprintln!("     - Check: ps aux | grep -i fifine");
        eprintln!();
        eprintln!("  2. {} Then run this logger again", "▶️ ".green());
        eprintln!();
        eprintln!("  3. {} If still failing, try:", "🔄".green());
        eprintln!("     - Unplug device, wait 5 seconds, plug back in");
        eprintln!("     - Run immediately: cargo run --release");
        eprintln!();
        eprintln!("{}", "Device info:".bright_black());
        eprintln!("   VID: 0x{:04x}, PID: 0x{:04x}", VENDOR_ID, PRODUCT_ID);
        eprintln!();
        eprintln!("{}", "See: tools/USAGE-GUIDE.md for detailed help".bright_cyan());
        return;
    }
    
    println!();
    println!("{}", "📡 Starting continuous monitoring...".bright_green().bold());
    println!("{}", "Press Ctrl+C to stop".bright_black());
    println!();
    println!("{}", "─".repeat(80).bright_black());
    println!();
    
    // Spawn threads to monitor each interface
    let handles: Vec<_> = devices.into_iter().map(|(device, interface)| {
        thread::spawn(move || {
            monitor_device(device, interface);
        })
    }).collect();
    
    // Log to file header
    writeln!(log_file, "Fifine D6 HID Logger - {}", Local::now()).unwrap();
    writeln!(log_file, "VID: 0x{:04x}, PID: 0x{:04x}", VENDOR_ID, PRODUCT_ID).unwrap();
    writeln!(log_file, "").unwrap();
    
    // Main loop - could also monitor and log
    for handle in handles {
        let _ = handle.join();
    }
}

fn monitor_device(device: HidDevice, interface: i32) {
    let mut buf = [0u8; 512];
    
    loop {
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                let timestamp = Local::now().format("%H:%M:%S%.3f");
                
                // Print header
                println!("{} {} {} {} {}",
                    format!("[{}]", timestamp).bright_black(),
                    format!("IF{}", interface).bright_cyan(),
                    "◀".bright_blue(),
                    "READ".bright_blue().bold(),
                    format!("{} bytes", size).bright_white()
                );
                
                // Print hex dump
                print_hex_dump(&buf[..size], "  ");
                
                // Try to decode as ASCII
                let ascii = decode_ascii(&buf[..size]);
                if !ascii.trim().is_empty() {
                    println!("  {} {}", "ASCII:".bright_yellow(), ascii.bright_white());
                }
                
                // Analyze the message
                analyze_message(&buf[..size]);
                
                println!();
            }
            Ok(_) => {
                // Timeout - no data
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                eprintln!("{} {}", "❌ Read error:".red(), e);
                break;
            }
        }
    }
}

fn print_hex_dump(data: &[u8], indent: &str) {
    const BYTES_PER_LINE: usize = 16;
    
    for (line_idx, chunk) in data.chunks(BYTES_PER_LINE).enumerate() {
        // Offset
        print!("{}{:04x}  ", indent, line_idx * BYTES_PER_LINE);
        
        // Hex bytes
        for (i, byte) in chunk.iter().enumerate() {
            if i == 8 {
                print!(" ");
            }
            print!("{:02x} ", byte);
        }
        
        // Padding if last line is short
        if chunk.len() < BYTES_PER_LINE {
            for i in chunk.len()..BYTES_PER_LINE {
                if i == 8 {
                    print!(" ");
                }
                print!("   ");
            }
        }
        
        // ASCII representation
        print!(" |");
        for byte in chunk {
            let ch = if *byte >= 0x20 && *byte <= 0x7E {
                *byte as char
            } else {
                '.'
            };
            print!("{}", ch);
        }
        println!("|");
    }
}

fn decode_ascii(data: &[u8]) -> String {
    data.iter()
        .take(data.len().min(50))
        .map(|&b| if b >= 0x20 && b <= 0x7E { b as char } else { '.' })
        .collect()
}

fn analyze_message(data: &[u8]) {
    if data.len() < 4 {
        return;
    }
    
    // Check for known patterns
    if data.starts_with(&[0x41, 0x43, 0x4b]) {
        println!("  {} Handshake ACK detected", "🤝".bright_green());
    }
    
    if data[..4].contains(&0x4f) && data[..6].contains(&0x4b) {
        println!("  {} Contains 'OK' marker", "✓".bright_green());
    }
    
    // Look for button-like patterns
    if data.len() > 10 {
        let non_zero: Vec<usize> = data.iter()
            .enumerate()
            .filter(|(_, &b)| b != 0)
            .map(|(i, _)| i)
            .collect();
        
        if non_zero.len() <= 10 {
            println!("  {} Non-zero bytes at positions: {:?}", "📍".bright_magenta(), non_zero);
        }
    }
}
