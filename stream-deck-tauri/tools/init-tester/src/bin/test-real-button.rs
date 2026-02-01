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
    println!("║   FIFINE D6 - Test Real Extracted Button Image      ║");
    println!("║   Send button-02 image to multiple positions        ║");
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
    
    // Init
    println!("📤 Sending init sequence...");
    for cmd in INIT_COMMANDS.iter() {
        device.write(cmd)?;
        thread::sleep(Duration::from_millis(50));
    }
    println!("✅ Init complete\n");
    
    thread::sleep(Duration::from_millis(200));
    
    // Load the REAL extracted button image
    println!("📂 Loading real button-02 image...");
    let button_jpeg = fs::read("../../button-02-clean.jpg")?;
    println!("✅ {} bytes loaded\n", button_jpeg.len());
    
    // Test sending to button 0x01, 0x05 using their addresses
    let test_buttons = [
        (0x01, [0x0c, 0xff], "Button 01"),
        (0x02, [0x11, 0x8f], "Button 02 (original)"),
        (0x05, [0x0d, 0x50], "Button 05"),
    ];
    
    println!("=== Sending Real Button Image to 3 Positions ===\n");
    
    for (button_id, data_bytes, label) in &test_buttons {
        println!("🎯 {} (0x{:02x}, address {:02x} {:02x})...", 
                 label, button_id, data_bytes[0], data_bytes[1]);
        
        // Send BAT command
        let bat_cmd = make_button_cmd(*button_id, data_bytes);
        device.write(&bat_cmd)?;
        thread::sleep(Duration::from_millis(10));
        
        // Send the real extracted image
        send_image(&device, &button_jpeg)?;
        println!("   ✅ Image sent\n");
        
        thread::sleep(Duration::from_millis(100));
    }
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👀 CHECK YOUR DEVICE!                              ║");
    println!("║                                                      ║");
    println!("║   Do you see the button image in 3 positions?        ║");
    println!("║   - Button 01 (new position)                         ║");
    println!("║   - Button 02 (original position)                    ║");
    println!("║   - Button 05 (new position)                         ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    Ok(())
}
