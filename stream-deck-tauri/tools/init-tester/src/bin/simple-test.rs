use hidapi::HidApi;
use std::{fs, io, thread};
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

const INIT_COMMANDS: &[&[u8]] = &[
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00, 
      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44,
      0x11, 0x11, 0x00, 0x11, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
      0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00,
      0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
      0x0e, 0x85, 0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
];

// All 15 buttons in the order they appear in USB capture
const BUTTON_ADDRESSES: &[(u8, [u8; 2])] = &[
    (0x0b, [0x0e, 0x85]),
    (0x0c, [0x07, 0x2c]),
    (0x0d, [0x07, 0x3e]),
    (0x0e, [0x07, 0xdc]),
    (0x0f, [0x09, 0x22]),
    (0x06, [0x12, 0xb0]),
    (0x07, [0x0e, 0xb3]),
    (0x08, [0x09, 0x19]),
    (0x09, [0x07, 0xb9]),
    (0x0a, [0x06, 0x77]),
    (0x01, [0x0c, 0xff]),
    (0x02, [0x11, 0x8f]),
    (0x03, [0x08, 0x7a]),
    (0x04, [0x0f, 0x91]),
    (0x05, [0x0d, 0x50]),
];

fn make_button_cmd(button_id: u8, data: &[u8; 2]) -> Vec<u8> {
    vec![
        0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
        data[0], data[1], button_id, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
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
    println!("=== FIFINE D6 Simple Test ===\n");
    println!("⚠️  IMPORTANT:");
    println!("   1. Close FIFINE app if running");
    println!("   2. Unplug and replug the device to reset it");
    println!("   3. Press Enter to continue...\n");
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    let api = HidApi::new()?;
    
    println!("1. Finding device...");
    let control_dev = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0001
        })
        .ok_or("Control endpoint not found")?;
    
    let event_dev = api
        .device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID 
            && dev.product_id() == FIFINE_PID
            && dev.usage_page() == USAGE_PAGE
            && dev.usage() == 0x0002
        })
        .ok_or("Event endpoint not found")?;
    
    println!("   ✅ Control: {:?}", control_dev.path());
    println!("   ✅ Event: {:?}\n", event_dev.path());
    
    let control_path = control_dev.path().to_owned();
    let event_path = event_dev.path().to_owned();
    
    // Init
    println!("2. Initializing device...");
    {
        let device = api.open_path(&control_path)?;
        for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
            device.write(cmd)?;
            println!("   ✅ Command {}", i+1);
            thread::sleep(Duration::from_millis(50));
        }
    }
    println!("   ✅ Init complete\n");
    
    // Send ALL 15 colored buttons (device might need all 15 to activate!)
    println!("3. Sending ALL 15 colored buttons...");
    {
        let device = api.open_path(&control_path)?;
        
        for (idx, (button_id, data_bytes)) in BUTTON_ADDRESSES.iter().enumerate() {
            let row = (idx / 5) + 1;
            let col = (idx % 5) + 1;
            let filename = format!("../../labeled-buttons/button-r{}-c{}.jpg", row, col);
            
            println!("   Button 0x{:02x} <- {}", button_id, filename);
            
            let img_data = fs::read(&filename)?;
            println!("     Loaded {} bytes", img_data.len());
            
            let bat_cmd = make_button_cmd(*button_id, data_bytes);
            device.write(&bat_cmd)?;
            println!("     BAT command sent");
            thread::sleep(Duration::from_millis(10));
            
            send_image(&device, &img_data)?;
            println!("     ✅ Image sent\n");
            
            thread::sleep(Duration::from_millis(100));
        }
    }
    println!("   ✅ All 15 images sent\n");
    
    thread::sleep(Duration::from_millis(500));
    
    // Listen for events
    println!("4. Listening for button events (10 seconds)...");
    println!("   Press buttons now!\n");
    
    {
        let device = api.open_path(&event_path)?;
        let start = std::time::Instant::now();
        let mut events_received = 0;
        
        while start.elapsed().as_secs() < 10 {
            let mut buf = vec![0u8; 65];
            
            match device.read_timeout(&mut buf, 100) {
                Ok(n) if n > 0 => {
                    events_received += 1;
                    println!("   📥 Event {} ({} bytes): {:02x?}", 
                             events_received, n, &buf[..std::cmp::min(n, 20)]);
                    
                    if n >= 11 && &buf[0..7] == b"ACK\0\0OK" {
                        let button_id = buf[9];
                        let state = buf[10];
                        println!("      🔘 Button 0x{:02x} {}", 
                                 button_id, 
                                 if state == 0x01 { "PRESSED" } else { "RELEASED" });
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    println!("   ⚠️  Read error: {}", e);
                    break;
                }
            }
        }
        
        println!("\n   Total events received: {}", events_received);
    }
    
    println!("\n✅ Test complete!");
    
    Ok(())
}
