use hidapi::HidApi;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};
use image::{ImageBuffer, Rgb, RgbImage, DynamicImage};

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

// Button address commands (from USB capture)
fn make_button_cmd(button_id: u8, data: &[u8; 3]) -> Vec<u8> {
    vec![
        0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
        data[0], data[1], button_id, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ]
}

// Create colored JPEG for testing
fn create_colored_jpeg(r: u8, g: u8, b: u8, width: u32, height: u32) -> Vec<u8> {
    let img: RgbImage = ImageBuffer::from_pixel(width, height, Rgb([r, g, b]));
    
    let mut jpeg_data = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_data, 85);
    img.write_with_encoder(encoder).unwrap();
    
    jpeg_data
}

fn send_image(device: &hidapi::HidDevice, data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    for chunk in data.chunks(512) {
        device.write(chunk)?;
        thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Layered Image Test                    ║");
    println!("║   Background + Button Overlays                       ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    let control_path = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0001
        })
        .ok_or("Control endpoint not found")?
        .path()
        .to_owned();
    
    let event_path = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Event endpoint not found")?
        .path()
        .to_owned();
    
    println!("🔌 Opening control channel...");
    let device = api.open_path(&control_path)?;
    println!("✅ Connected\n");
    
    // Init sequence
    println!("📤 Sending init sequence...");
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        device.write(cmd)?;
        thread::sleep(Duration::from_millis(50));
    }
    println!("✅ Init complete\n");
    
    // Send background
    println!("📤 Sending background image...");
    let bg_jpeg = fs::read("../../captured-background.jpg")?;
    send_image(&device, &bg_jpeg)?;
    println!("✅ Background sent ({} bytes)\n", bg_jpeg.len());
    
    thread::sleep(Duration::from_millis(200));
    
    // Now send button overlays with BAT commands
    println!("=== Sending Button Overlays ===\n");
    
    let buttons = [
        (0x01, [0x0c, 0xff], "RED", (255, 0, 0)),
        (0x02, [0x11, 0x8f], "GREEN", (0, 255, 0)),
        (0x03, [0x08, 0x7a], "BLUE", (0, 0, 255)),
    ];
    
    for (button_id, data_bytes, name, color) in &buttons {
        println!("🎨 Button 0x{:02x} ({})...", button_id, name);
        
        // Send BAT command
        let bat_cmd = make_button_cmd(*button_id, &[data_bytes[0], data_bytes[1], *button_id]);
        print!("   BAT command ... ");
        device.write(&bat_cmd)?;
        println!("✅");
        thread::sleep(Duration::from_millis(10));
        
        // Create colored button image (smaller than background)
        let button_jpeg = create_colored_jpeg(color.0, color.1, color.2, 150, 150);
        print!("   Image ({} bytes) ... ", button_jpeg.len());
        send_image(&device, &button_jpeg)?;
        println!("✅\n");
        
        thread::sleep(Duration::from_millis(100));
    }
    
    drop(device);
    println!("✅ Control channel closed\n");
    
    // Now listen for button presses
    thread::sleep(Duration::from_secs(1));
    
    println!("🔌 Opening event channel...");
    let event_device = api.open_path(&event_path)?;
    println!("✅ Connected\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS NOW! 👆                           ║");
    println!("║                                                      ║");
    println!("║   You should see:                                    ║");
    println!("║   - Background image                                 ║");
    println!("║   - 3 colored button overlays                        ║");
    println!("║                                                      ║");
    println!("║   Monitoring for 5 seconds...                        ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut button_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 5 {
        let mut buf = vec![0u8; 65];
        
        match event_device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                if buf[..n] != last_msg[..n] {
                    button_count += 1;
                    
                    if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                        let button_id = buf[9];
                        let state = buf[10];
                        let state_str = if state == 0x01 { "PRESSED ✋" } else { "RELEASED 👋" };
                        
                        println!("🔘 Button 0x{:02X} {}", button_id, state_str);
                    } else {
                        println!("📥 Raw: {:02x?}", &buf[..std::cmp::min(n, 20)]);
                    }
                    
                    last_msg[..n].copy_from_slice(&buf[..n]);
                }
            }
            Ok(_) => {}
            Err(e) => {
                println!("⚠️  Read error: {}", e);
                break;
            }
        }
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Test Complete!                                  ║");
    println!("║                                                      ║");
    println!("║   Button events: {}                                  ", button_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if button_count > 0 {
        println!("🎉 SUCCESS! Buttons are responding!");
    } else {
        println!("💭 No button events detected.");
        println!("   Next: Try rapid channel switching during monitoring?");
    }
    
    Ok(())
}
