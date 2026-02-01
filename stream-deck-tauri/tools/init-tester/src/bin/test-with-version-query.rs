use hidapi::HidApi;
use std::thread;
use std::time::Duration;
use image::{ImageBuffer, Rgb, RgbImage};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Device version query command (from DEVICE-IDENTIFICATION.md)
const VERSION_QUERY: &[u8] = &[0xa1, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02];

// Init commands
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
    let addr_cmd = make_button_address_cmd(button_id);
    device.write(&addr_cmd)?;
    thread::sleep(Duration::from_millis(10));
    
    for chunk in jpeg_data.chunks(512) {
        device.write(chunk)?;
        thread::sleep(Duration::from_millis(5));
    }
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Test WITH Version Query               ║");
    println!("║   Maybe device needs handshake first?                ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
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
    
    // STEP 1: Query device version
    println!("=== Step 1: Query Device Version ===\n");
    println!("📤 Sending version query: {:02x?}", VERSION_QUERY);
    
    match device.write(VERSION_QUERY) {
        Ok(n) => {
            println!("✅ Sent {} bytes", n);
            
            // Try to read response
            let mut buf = [0u8; 128];
            thread::sleep(Duration::from_millis(100));
            match device.read_timeout(&mut buf, 500) {
                Ok(n) if n > 0 => {
                    println!("📥 Response ({} bytes): {:02x?}", n, &buf[..n]);
                    
                    // Try to decode as ASCII
                    let ascii: String = buf[..n]
                        .iter()
                        .map(|&b| if b >= 32 && b < 127 { b as char } else { '.' })
                        .collect();
                    println!("   ASCII: {}", ascii);
                }
                Ok(_) => println!("⚠️  No response (timeout)"),
                Err(e) => println!("⚠️  Read error: {}", e),
            }
        }
        Err(e) => println!("❌ Write error: {}", e),
    }
    
    println!();
    thread::sleep(Duration::from_millis(200));
    
    // STEP 2: Send init commands
    println!("=== Step 2: Send Init Commands ===\n");
    let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        print!("   {} ... ", cmd_names[i]);
        match device.write(cmd) {
            Ok(n) => println!("✅ {} bytes", n),
            Err(e) => {
                println!("❌ Error: {}", e);
                return Err(e.into());
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
    
    println!();
    
    // STEP 3: Send a test button
    println!("=== Step 3: Send Test Button ===\n");
    let red_jpeg = create_solid_jpeg(255, 0, 0);
    println!("📦 Red image: {} bytes", red_jpeg.len());
    
    print!("🎨 Button 0x01 ... ");
    send_button_image(&device, 0x01, &red_jpeg)?;
    println!("✅");
    
    println!();
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   CHECK YOUR DEVICE!                                 ║");
    println!("║                                                      ║");
    println!("║   Is there a RED button in the top-left?             ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    println!("💡 If version query got a response, device is communicating!");
    println!("💡 Expected response: V2.D6.00.002 (or similar)");
    
    Ok(())
}
