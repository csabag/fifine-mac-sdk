use hidapi::HidApi;
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Pad command to 64 bytes (standard HID report size)
fn pad_to_64(cmd: &[u8]) -> Vec<u8> {
    let mut padded = cmd.to_vec();
    padded.resize(64, 0x00);
    padded
}

// Original commands (21-22 bytes) - need to be padded!
const INIT_COMMANDS: &[&[u8]] = &[
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00, 
      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44,
      0x11, 0x11, 0x00, 0x11, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00,
      0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00,
      0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
      0x0e, 0x85, 0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00],
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Padded Packet Test                    ║");
    println!("║   Sending 64-byte HID reports                        ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    println!("📊 Packet Size Analysis:");
    println!("   Original commands: 21-22 bytes");
    println!("   Padded to: 64 bytes");
    println!("   Padding: Zero-filled\n");
    
    println!("🔌 Opening control endpoint...");
    let device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0001
        })
        .ok_or("Control endpoint not found")?
        .open_device(&api)?;
    println!("✅ Connected\n");
    
    println!("=== Sending Init Sequence (64-byte packets) ===\n");
    
    let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        let padded = pad_to_64(cmd);
        
        print!("📤 Command {}: {} ... ", i + 1, cmd_names[i]);
        println!("({} bytes → {} bytes padded)", cmd.len(), padded.len());
        
        // Show first 30 bytes in hex
        let hex: Vec<String> = padded[..30].iter().map(|b| format!("{:02x}", b)).collect();
        println!("   {}", hex.join(" "));
        
        match device.write(&padded) {
            Ok(n) => {
                println!("   ✅ Sent {} bytes\n", n);
            }
            Err(e) => {
                println!("   ❌ Error: {}\n", e);
                return Err(e.into());
            }
        }
        
        thread::sleep(Duration::from_millis(100));
    }
    
    println!("✅ All commands sent with proper padding!");
    println!("\n💡 Now run Wireshark to verify packets are well-formed");
    
    Ok(())
}
