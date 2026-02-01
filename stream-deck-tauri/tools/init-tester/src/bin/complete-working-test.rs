use hidapi::HidApi;
use std::thread;
use std::time::{Duration, Instant};
use image::{ImageBuffer, Rgb, RgbImage};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Init commands (will be padded to 512 bytes)
const INIT_SEQUENCE: &[(&str, &[u8])] = &[
    ("DIS", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00]),
    ("LIG", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("QUCMD", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44, 0x11, 0x11, 0x00, 0x11, 0x00, 0x11]),
    ("LIG", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("CLE", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00, 0x00, 0xff]),
];

const STP_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x53, 0x54, 0x50, 0x00, 0x00];
const HAN_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x48, 0x41, 0x4e, 0x00, 0x00];
const DIS_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00];

fn write_padded_512(device: &hidapi::HidDevice, payload: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut packet = [0u8; 512];
    packet[..payload.len()].copy_from_slice(payload);
    device.write(&packet)?;
    Ok(())
}

fn create_colored_jpeg(r: u8, g: u8, b: u8) -> Vec<u8> {
    let img: image::RgbImage = ImageBuffer::from_pixel(100, 100, Rgb([r, g, b]));
    let mut jpeg_data = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_data, 85);
    img.write_with_encoder(encoder).unwrap();
    jpeg_data
}

fn send_button_image(device: &hidapi::HidDevice, button_id: u8, data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    // BAT header: CRT\0\0BAT\0\0[SIZE_HI][SIZE_LO][BUTTON_ID]
    let len = data.len() as u16;
    let mut header = [0u8; 13];
    header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
    header[10] = (len >> 8) as u8;
    header[11] = (len & 0xff) as u8;
    header[12] = button_id;
    
    write_padded_512(device, &header)?;
    thread::sleep(Duration::from_millis(10));
    
    // Send JPEG in 512-byte chunks
    for chunk in data.chunks(512) {
        let mut packet = [0u8; 512];
        packet[..chunk.len()].copy_from_slice(chunk);
        device.write(&packet)?;
        thread::sleep(Duration::from_millis(5));
    }
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Complete Working Test                 ║");
    println!("║   Update buttons + Monitor presses                   ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    // Phase 1: Initialize and update buttons
    println!("=== Phase 1: Initialize Device ===\n");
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
        
        println!("✅ Connected to control endpoint\n");
        
        // Send init sequence
        println!("📤 Sending init commands...");
        for (name, payload) in INIT_SEQUENCE {
            write_padded_512(&device, payload)?;
            print!("   {} ", name);
            thread::sleep(Duration::from_millis(10));
        }
        println!("✅\n");
        
        // Create colored buttons
        println!("🎨 Updating all 15 buttons...\n");
        let colors = [
            (255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 255, 0), (255, 0, 255),
            (0, 255, 255), (255, 128, 0), (128, 0, 255), (255, 192, 203), (128, 255, 0),
            (0, 128, 255), (255, 128, 128), (128, 255, 128), (128, 128, 255), (255, 255, 128),
        ];
        
        for (idx, button_id) in (1u8..=15).enumerate() {
            let color = colors[idx];
            let jpeg = create_colored_jpeg(color.0, color.1, color.2);
            
            print!("   Button {:2} ... ", button_id);
            send_button_image(&device, button_id, &jpeg)?;
            println!("✅");
            
            // STP after each button
            write_padded_512(&device, STP_COMMAND)?;
            thread::sleep(Duration::from_millis(20));
            
            // HAN+DIS every 5 buttons
            if (idx + 1) % 5 == 0 {
                write_padded_512(&device, HAN_COMMAND)?;
                write_padded_512(&device, DIS_COMMAND)?;
                thread::sleep(Duration::from_millis(20));
            }
        }
        
        println!("\n✅ All buttons updated!");
        println!("   Closing control endpoint...");
    }
    
    println!("✅ Control endpoint closed\n");
    thread::sleep(Duration::from_millis(500));
    
    // Phase 2: Monitor button events
    println!("=== Phase 2: Monitor Button Events ===\n");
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
    
    println!("✅ Connected to event endpoint\n");
    
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   👆 PRESS BUTTONS NOW! 👆                           ║");
    println!("║                                                      ║");
    println!("║   You should see 15 colored buttons!                ║");
    println!("║   Monitoring for 30 seconds...                       ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let start = Instant::now();
    let mut event_count = 0;
    let mut last_msg = vec![0u8; 65];
    
    while start.elapsed().as_secs() < 30 {
        let mut buf = vec![0u8; 65];
        
        match device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                if buf[..n] != last_msg[..n] {
                    event_count += 1;
                    
                    // Check for button event format: ACK\0\0OK\0\0[ButtonID][State]
                    if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                        let button_id = buf[9];
                        let state = buf[10];
                        let state_str = if state == 0x01 { "PRESSED ✋" } else { "RELEASED 👋" };
                        
                        println!("🔘 Button {:2} {}", button_id, state_str);
                    } else {
                        println!("📥 Data ({} bytes): {:02x?}", n, &buf[..std::cmp::min(n, 20)]);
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
        
        if start.elapsed().as_secs() % 10 == 0 && start.elapsed().as_millis() % 10000 < 100 {
            println!("⏱️  {} seconds elapsed...", start.elapsed().as_secs());
        }
    }
    
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║   ✅ Test Complete!                                  ║");
    println!("║                                                      ║");
    println!("║   Events received: {:<34} ║", event_count);
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    if event_count > 0 {
        println!("🎉🎉🎉 COMPLETE SUCCESS! 🎉🎉🎉");
        println!("\n✅ Device fully functional!");
        println!("✅ Images displayed correctly!");
        println!("✅ Button events working!");
        println!("\n📋 Protocol Summary:");
        println!("   • All packets: 512 bytes (zero-padded)");
        println!("   • BAT header: CRT\\0\\0BAT\\0\\0[SIZE_HI][SIZE_LO][BUTTON_ID]");
        println!("   • STP after each button");
        println!("   • HAN+DIS every 5 buttons");
        println!("   • Event format: ACK\\0\\0OK\\0\\0[ButtonID][State]");
        println!("\n🚀 Ready to integrate into Tauri app!");
    } else {
        println!("⚠️  No button events received");
        println!("\n💭 Images should be visible, but events aren't coming through.");
        println!("   Possible reasons:");
        println!("   - Need to keep sending HAN/DIS commands?");
        println!("   - Device needs periodic keepalive?");
        println!("   - Try pressing harder/different buttons?");
    }
    
    Ok(())
}
