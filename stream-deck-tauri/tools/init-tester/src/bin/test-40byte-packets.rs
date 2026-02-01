use hidapi::HidApi;
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Pad command to exactly 40 bytes (as seen in FIFINE app capture)
fn pad_to_40(cmd: &[u8]) -> Vec<u8> {
    let mut padded = cmd.to_vec();
    padded.resize(40, 0x00);
    padded
}

// Original commands (21-22 bytes) - need to be padded to 40!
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
    println!("║   FIFINE D6 - 40-Byte Packet Test                   ║");
    println!("║   Matching FIFINE app packet size                    ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    println!("📊 Packet Size Analysis:");
    println!("   FIFINE app packets: 40 bytes");
    println!("   Our original: 21-22 bytes ❌");
    println!("   Now padding to: 40 bytes ✅\n");
    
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
    
    println!("=== Sending Init Sequence (40-byte packets) ===\n");
    
    let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        let padded = pad_to_40(cmd);
        
        print!("📤 Command {}: {} ", i + 1, cmd_names[i]);
        println!("({} → {} bytes)", cmd.len(), padded.len());
        
        // Show the full 40 bytes in hex
        let hex: Vec<String> = padded.iter().map(|b| format!("{:02x}", b)).collect();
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
    
    println!("✅ All commands sent with 40-byte packets!");
    println!("\n💡 Check Wireshark - packets should now match FIFINE app format");
    
    Ok(())
}
