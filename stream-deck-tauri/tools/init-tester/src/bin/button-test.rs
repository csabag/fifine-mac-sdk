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

// Button address command: CRT\0\0BAT\0\0[XX][YY][ButtonID]
fn make_button_address_cmd(button_id: u8) -> Vec<u8> {
    vec![
        0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
        0x00, 0x00, button_id, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ]
}

// Create solid color JPEG
fn create_solid_jpeg(r: u8, g: u8, b: u8) -> Vec<u8> {
    let width = 200;
    let height = 200;
    let img: RgbImage = ImageBuffer::from_pixel(width, height, Rgb([r, g, b]));
    
    let mut jpeg_data = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_data, 85);
    img.write_with_encoder(encoder).unwrap();
    
    jpeg_data
}

fn send_button_image(device: &hidapi::HidDevice, button_id: u8, jpeg_data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    // Send button address command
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
    println!("║   FIFINE D6 - Button Test                            ║");
    println!("║   Clear all buttons + send coordinate labels         ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    println!("🔌 Opening control channel...");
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
    println!("📤 Sending init sequence...");
    let cmd_names = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"];
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        print!("   {} ... ", cmd_names[i]);
        device.write(cmd)?;
        println!("✅");
        thread::sleep(Duration::from_millis(50));
    }
    
    println!("\n=== Phase 1: Clear All Buttons ===\n");
    
    // Create black image
    let black_jpeg = create_solid_jpeg(0, 0, 0);
    println!("📦 Black image: {} bytes", black_jpeg.len());
    
    // Clear all 15 buttons
    for button_id in 0x01..=0x0f {
        print!("🔲 Clearing button 0x{:02x} ... ", button_id);
        send_button_image(&device, button_id, &black_jpeg)?;
        println!("✅");
    }
    
    println!("\n=== Phase 2: Send Coordinate Labels ===\n");
    println!("Layout: 3 rows × 5 columns = 15 buttons");
    println!("Buttons: (1,1) (1,2) (1,3) (1,4) (1,5)");
    println!("         (2,1) (2,2) (2,3) (2,4) (2,5)");
    println!("         (3,1) (3,2) (3,3) (3,4) (3,5)\n");
    
    // Button mapping: assuming row-major order
    // Button IDs 0x01-0x0f map to positions (row,col)
    let colors = [
        (255, 0, 0),    // Red
        (0, 255, 0),    // Green  
        (0, 0, 255),    // Blue
        (255, 255, 0),  // Yellow
        (255, 0, 255),  // Magenta
        (0, 255, 255),  // Cyan
        (255, 128, 0),  // Orange
        (128, 0, 255),  // Purple
        (255, 192, 203),// Pink
        (128, 255, 0),  // Lime
        (0, 128, 255),  // Sky blue
        (255, 128, 128),// Light red
        (128, 255, 128),// Light green
        (128, 128, 255),// Light blue
        (255, 255, 128),// Light yellow
    ];
    
    let mut button_id = 0x01;
    for row in 1..=3 {
        for col in 1..=5 {
            let color = colors[(button_id - 1) as usize];
            let colored_jpeg = create_solid_jpeg(color.0, color.1, color.2);
            
            print!("🎨 Button 0x{:02x} ({},{}) ... ", button_id, row, col);
            send_button_image(&device, button_id, &colored_jpeg)?;
            println!("✅");
            
            button_id += 1;
        }
    }
    
    println!("\n✅ All buttons updated!");
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Test Complete!                                  ║");
    println!("║                                                      ║");
    println!("║   Check your device - you should see:               ║");
    println!("║   - 15 colored buttons with different colors        ║");
    println!("║   - Colors help identify button positions           ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    println!("💡 Next: Press buttons and note which (row,col) they are!");
    println!("   This will tell us the button ID mapping.\n");
    
    Ok(())
}
