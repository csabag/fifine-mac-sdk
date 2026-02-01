use hidapi::HidApi;
use std::thread;
use std::time::{Duration, Instant};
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
    println!("║   FIFINE D6 - Full Init + Monitor Test              ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    println!("=== Phase 1: Initialize Device ===\n");
    println!("🔌 Opening control channel...");
    {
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
        
        println!("\n=== Phase 2: Send Button Images ===\n");
        
        // Create colored images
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
        
        for button_id in 0x01..=0x0f {
            let idx = (button_id - 1) as usize;
            let color = colors[idx];
            let jpeg = create_solid_jpeg(color.0, color.1, color.2);
            
            print!("🎨 Button 0x{:02x} ({}, {}, {}) ... ", 
                   button_id, color.0, color.1, color.2);
            send_button_image(&device, button_id, &jpeg)?;
            println!("✅");
        }
        
        println!("\n✅ All images sent!");
        println!("💤 Waiting for device to process...");
        thread::sleep(Duration::from_millis(500));
        
        println!("✅ Closing control endpoint...");
    }
    println!("✅ Control endpoint released\n");
    thread::sleep(Duration::from_millis(500));
    
    println!("=== Phase 3: Monitor Button Events ===\n");
    println!("🔌 Opening event channel...");
    let device = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Event endpoint not found")?
        .open_device(&api)?;
    println!("✅ Connected\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS ON THE DEVICE NOW! 👆             ║");
    println!("║                                                      ║");
    println!("║   You should see 15 colored buttons!                ║");
    println!("║   Monitoring for 30 seconds...                       ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut button_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 30 {
        let mut buf = vec![0u8; 65];
        
        match device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                if buf[..n] != last_msg[..n] {
                    button_count += 1;
                    
                    if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                        let button_id = buf[9];
                        let state = buf[10];
                        let state_str = if state == 0x01 { "PRESSED ✋" } else { "RELEASED 👋" };
                        
                        println!("🔘 Button 0x{:02X} {}", button_id, state_str);
                    } else {
                        println!("📥 Data: {:02x?}", &buf[..std::cmp::min(n, 20)]);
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
        
        let elapsed = start.elapsed().as_secs();
        if elapsed > 0 && elapsed % 10 == 0 && start.elapsed().as_millis() % 10000 < 100 {
            println!("⏱️  {} seconds elapsed...", elapsed);
        }
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Test Complete!                                  ║");
    println!("║                                                      ║");
    println!("║   Button events received: {:<26} ║", button_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if button_count > 0 {
        println!("🎉🎉🎉 SUCCESS! 🎉🎉🎉");
        println!("\n✅ Complete initialization sequence works!");
        println!("✅ Device is active and sending button events!");
        println!("\n📋 Confirmed sequence:");
        println!("   1. Send 6 init commands (DIS, LIG, QUCMD, LIG, CLE, BAT)");
        println!("   2. Send images to buttons (BAT address + JPEG chunks)");
        println!("   3. Device wakes up and responds to button presses!");
        println!("\n🚀 Ready to integrate into Tauri app!");
    } else {
        println!("❌ No button events received");
        println!("\n💭 Images were sent, but device may not be responding.");
        println!("   Check if the device shows the colored buttons.");
    }
    
    Ok(())
}
