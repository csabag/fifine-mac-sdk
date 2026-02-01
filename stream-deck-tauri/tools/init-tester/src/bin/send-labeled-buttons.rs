use hidapi::HidApi;
use std::fs;
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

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

// All 15 button BAT addresses from USB capture
const BUTTON_ADDRESSES: &[(u8, [u8; 2], &str)] = &[
    (0x01, [0x0c, 0xff], "Red"),
    (0x02, [0x11, 0x8f], "Green"),
    (0x03, [0x08, 0x7a], "Blue"),
    (0x04, [0x0f, 0x91], "Yellow"),
    (0x05, [0x0d, 0x50], "Magenta"),
    (0x06, [0x12, 0xb0], "Cyan"),
    (0x07, [0x0e, 0xb3], "Orange"),
    (0x08, [0x09, 0x19], "Purple"),
    (0x09, [0x07, 0xb9], "Pink"),
    (0x0a, [0x06, 0x77], "Lime"),
    (0x0b, [0x0e, 0x85], "Sky Blue"),
    (0x0c, [0x07, 0x2c], "Lavender"),
    (0x0d, [0x07, 0x3e], "Peach"),
    (0x0e, [0x07, 0xdc], "Mint"),
    (0x0f, [0x09, 0x22], "Violet"),
];

fn make_button_cmd(button_id: u8, data: &[u8; 2]) -> Vec<u8> {
    vec![
        0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
        data[0], data[1], button_id, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ]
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
    println!("║   FIFINE D6 - Send All 15 Labeled Buttons           ║");
    println!("║   Color-coded button mapping test                   ║");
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
    
    // Send all 15 button images
    // Assuming row-major order: buttons 01-05 = row 1, 06-0a = row 2, 0b-0f = row 3
    println!("=== Sending All 15 Button Images ===\n");
    
    for (idx, (button_id, data_bytes, color_name)) in BUTTON_ADDRESSES.iter().enumerate() {
        let row = (idx / 5) + 1;
        let col = (idx % 5) + 1;
        
        let filename = format!("../../labeled-buttons/button-r{}-c{}.jpg", row, col);
        
        println!("🎨 Button 0x{:02x} → {} (guessing row {}, col {})", 
                 button_id, color_name, row, col);
        
        // Load the button image
        let img_data = match fs::read(&filename) {
            Ok(data) => data,
            Err(_) => {
                println!("   ⚠️  File not found: {}, skipping", filename);
                continue;
            }
        };
        
        // Send BAT command
        let bat_cmd = make_button_cmd(*button_id, data_bytes);
        device.write(&bat_cmd)?;
        thread::sleep(Duration::from_millis(10));
        
        // Send image
        send_image(&device, &img_data)?;
        println!("   ✅ Sent {} bytes\n", img_data.len());
        
        thread::sleep(Duration::from_millis(50));
    }
    
    println!("✅ All 15 buttons sent!\n");
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👀 CHECK YOUR DEVICE!                              ║");
    println!("║                                                      ║");
    println!("║   You should see 15 different colored buttons!       ║");
    println!("║                                                      ║");
    println!("║   COLOR KEY (our guess):                             ║");
    println!("║   Row 1: Red, Green, Blue, Yellow, Magenta           ║");
    println!("║   Row 2: Cyan, Orange, Purple, Pink, Lime            ║");
    println!("║   Row 3: Sky Blue, Lavender, Peach, Mint, Violet     ║");
    println!("║                                                      ║");
    println!("║   Press each button and note:                        ║");
    println!("║   - Which color you see                              ║");
    println!("║   - Which button ID it reports                       ║");
    println!("║                                                      ║");
    println!("║   This will give us the exact button mapping! 🎯     ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    Ok(())
}
