use hidapi::HidApi;
use std::thread;
use std::time::Duration;
use image::{ImageBuffer, Rgb, RgbImage};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Send commands AS-IS (21-22 bytes) - let hidapi handle padding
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

fn make_button_address_cmd(button_id: u8) -> Vec<u8> {
    vec![
        0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
        0x00, 0x00, button_id, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ]
}

fn create_solid_jpeg(r: u8, g: u8, b: u8) -> Vec<u8> {
    let width = 100;
    let height = 100;
    let img: RgbImage = ImageBuffer::from_pixel(width, height, Rgb([r, g, b]));
    
    let mut jpeg_data = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_data, 85);
    img.write_with_encoder(encoder).unwrap();
    
    jpeg_data
}

fn send_button_image(device: &hidapi::HidDevice, button_id: u8, jpeg_data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    // Send button address command (NO manual padding)
    let addr_cmd = make_button_address_cmd(button_id);
    device.write(&addr_cmd)?;
    thread::sleep(Duration::from_millis(10));
    
    // Send JPEG data in chunks
    for chunk in jpeg_data.chunks(512) {
        device.write(chunk)?;
        thread::sleep(Duration::from_millis(5));
    }
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Test WITHOUT Manual Padding           ║");
    println!("║   Let hidapi handle packet padding                   ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    println!("=== Opening control endpoint ===\n");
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
    
    // Send init commands (NO padding - as-is 21-22 bytes)
    println!("📤 Sending init commands (no manual padding)...\n");
    let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        print!("   {} ({} bytes) ... ", cmd_names[i], cmd.len());
        match device.write(cmd) {
            Ok(n) => println!("✅ wrote {} bytes", n),
            Err(e) => {
                println!("❌ Error: {}", e);
                return Err(e.into());
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
    
    println!("\n=== Sending button images ===\n");
    
    // Create just ONE red button to test
    let red_jpeg = create_solid_jpeg(255, 0, 0);
    println!("📦 Created red image: {} bytes", red_jpeg.len());
    
    print!("🎨 Sending to button 0x01 ... ");
    send_button_image(&device, 0x01, &red_jpeg)?;
    println!("✅");
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   CHECK YOUR DEVICE NOW!                             ║");
    println!("║                                                      ║");
    println!("║   Do you see a RED button in position 1?             ║");
    println!("║   (Top-left corner)                                  ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    println!("💡 If you see the red button, the init sequence works!");
    println!("💡 If not, we may need additional commands or different approach");
    
    Ok(())
}
