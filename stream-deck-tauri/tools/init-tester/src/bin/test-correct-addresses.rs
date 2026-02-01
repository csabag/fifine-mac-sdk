use hidapi::HidApi;
use std::thread;
use std::time::Duration;
use image::{ImageBuffer, Rgb, RgbImage};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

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

// CORRECT button addresses from USB capture!
const BUTTON_ADDRESSES: &[(u8, [u8; 2])] = &[
    (0x01, [0x0c, 0xff]), (0x02, [0x11, 0x8f]), (0x03, [0x08, 0x7a]),
    (0x04, [0x0f, 0x91]), (0x05, [0x0d, 0x50]), (0x06, [0x12, 0xb0]),
    (0x07, [0x0e, 0xb3]), (0x08, [0x09, 0x19]), (0x09, [0x07, 0xb9]),
    (0x0a, [0x06, 0x77]), (0x0b, [0x0e, 0x85]), (0x0c, [0x07, 0x2c]),
    (0x0d, [0x07, 0x3e]), (0x0e, [0x07, 0xdc]), (0x0f, [0x09, 0x22]),
];

fn make_button_address_cmd(button_id: u8, address: &[u8; 2]) -> Vec<u8> {
    vec![
        0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
        address[0], address[1], button_id, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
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

fn send_button_image(device: &hidapi::HidDevice, button_id: u8, address: &[u8; 2], jpeg_data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    // Send button address command with CORRECT address bytes
    let addr_cmd = make_button_address_cmd(button_id, address);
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
    println!("║   FIFINE D6 - Test WITH CORRECT Addresses           ║");
    println!("║   Using actual button address bytes!                 ║");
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
    
    // Send init commands
    println!("=== Step 1: Init Commands ===\n");
    let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        print!("   {} ... ", cmd_names[i]);
        device.write(cmd)?;
        println!("✅");
        thread::sleep(Duration::from_millis(50));
    }
    
    println!();
    
    // Send ONE red button with CORRECT address
    println!("=== Step 2: Send Button with CORRECT Address ===\n");
    
    let red_jpeg = create_solid_jpeg(255, 0, 0);
    println!("📦 Red image: {} bytes", red_jpeg.len());
    
    let (button_id, address) = BUTTON_ADDRESSES[0]; // Button 0x01 with address [0x0c, 0xff]
    println!("🎯 Button 0x{:02x} with address [{:02x}, {:02x}]", button_id, address[0], address[1]);
    
    print!("🎨 Sending ... ");
    send_button_image(&device, button_id, &address, &red_jpeg)?;
    println!("✅");
    
    println!();
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   🔴 CHECK YOUR DEVICE! 🔴                           ║");
    println!("║                                                      ║");
    println!("║   You should see a RED button in position 1!        ║");
    println!("║   (Top-left corner)                                  ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    println!("💡 Previous tests used [00, 00] - WRONG!");
    println!("💡 This test uses [0c, ff] - CORRECT for button 0x01!");
    
    Ok(())
}
