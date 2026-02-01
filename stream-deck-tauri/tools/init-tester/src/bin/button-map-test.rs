use hidapi::HidApi;
use std::thread;
use std::time::{Duration, Instant};
use image::{ImageBuffer, Rgb, RgbImage, Rgba, RgbaImage};
use std::fs;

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
      0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,  // CLE with 0xff (required for init)
      0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
      0x0e, 0x85, 0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00],
];

// Known button addresses from USB capture  
// These are the 3 buttons that were updated: (1,2), (1,3), (1,4)
const BUTTON_ADDRESSES: &[(u8, [u8; 2])] = &[
    (0x02, [0x11, 0x8f]),  // Button (1,2)
    (0x03, [0x08, 0x7a]),  // Button (1,3)
    (0x04, [0x0f, 0x91]),  // Button (1,4)
];

fn make_button_cmd(button_id: u8, data: &[u8; 2]) -> Vec<u8> {
    vec![
        0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
        data[0], data[1], button_id, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ]
}

// Create 100x100 colored JPEG (correct size!)
fn create_button_jpeg(r: u8, g: u8, b: u8) -> Vec<u8> {
    let img: RgbImage = ImageBuffer::from_pixel(100, 100, Rgb([r, g, b]));
    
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
    println!("║   FIFINE D6 - Button Mapping Test                   ║");
    println!("║   Clear screen + color-coded buttons                ║");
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
    for cmd in INIT_COMMANDS.iter() {
        device.write(cmd)?;
        thread::sleep(Duration::from_millis(50));
    }
    println!("✅ Init complete\n");
    
    thread::sleep(Duration::from_millis(200));
    
    // Send background image (use the working one we extracted)
    println!("📄 Sending background image...");
    let bg_jpeg = fs::read("../../captured-background.jpg")?;
    send_image(&device, &bg_jpeg)?;
    println!("✅ Background sent\n");
    
    thread::sleep(Duration::from_millis(300));
    
    // Send colored buttons to known addresses
    println!("=== Sending Button Images (100x100) ===\n");
    
    let colors = [
        (255, 0, 0),    // Red
        (0, 255, 0),    // Green  
        (0, 0, 255),    // Blue
    ];
    
    for (i, (button_id, data_bytes)) in BUTTON_ADDRESSES.iter().enumerate() {
        let color = colors[i % colors.len()];
        
        println!("🎨 Button 0x{:02x} (address {:02x} {:02x})...", 
                 button_id, data_bytes[0], data_bytes[1]);
        
        // Send BAT command
        let bat_cmd = make_button_cmd(*button_id, data_bytes);
        device.write(&bat_cmd)?;
        thread::sleep(Duration::from_millis(10));
        
        // Send 100x100 colored JPEG
        let button_jpeg = create_button_jpeg(color.0, color.1, color.2);
        print!("   Sending {} bytes ... ", button_jpeg.len());
        send_image(&device, &button_jpeg)?;
        println!("✅\n");
        
        thread::sleep(Duration::from_millis(100));
    }
    
    drop(device);
    println!("✅ Control channel closed\n");
    
    thread::sleep(Duration::from_secs(1));
    
    // Listen for button presses
    println!("🔌 Opening event channel...");
    let event_device = api.open_path(&event_path)?;
    println!("✅ Connected\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS NOW! 👆                           ║");
    println!("║                                                      ║");
    println!("║   You should see:                                    ║");
    println!("║   - BLACK background                                 ║");
    println!("║   - 3 colored squares (RED, GREEN, BLUE)            ║");
    println!("║                                                      ║");
    println!("║   Press buttons and note colors!                     ║");
    println!("║   Monitoring for 10 seconds...                       ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut button_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 10 {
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
        println!("🎉 SUCCESS! Button detection working!");
        println!("\n📝 Next step: Map all 15 buttons");
        println!("   Which colors did you see for each button?");
    } else {
        println!("💭 No button events.");
        println!("   But did you see the colored buttons on screen?");
    }
    
    Ok(())
}
