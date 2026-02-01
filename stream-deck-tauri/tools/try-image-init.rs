use hidapi::HidApi;
use std::time::Duration;
use std::thread;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🖼️  Testing Display/Image Initialization\n");
    
    let api = HidApi::new().expect("Failed to init HID API");
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");
    
    println!("✅ Connected to Fifine D6\n");
    
    // Try various display-related initialization commands
    
    println!("📤 Try 1: Display reset/init command");
    let cmd1 = vec![0x02, 0x0C, 0x00]; // Display init?
    match device.write(&cmd1) {
        Ok(w) => println!("   ✓ Wrote {} bytes", w),
        Err(e) => println!("   ✗ {}", e),
    }
    thread::sleep(Duration::from_millis(200));
    
    println!("📤 Try 2: Enable display reporting");
    let cmd2 = vec![0x02, 0x01, 0x01]; // Enable?
    match device.write(&cmd2) {
        Ok(w) => println!("   ✓ Wrote {} bytes", w),
        Err(e) => println!("   ✗ {}", e),
    }
    thread::sleep(Duration::from_millis(200));
    
    println!("📤 Try 3: Clear all displays (blank image)");
    // Try sending a blank image header to button 0
    let cmd3 = vec![0x02, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    match device.write(&cmd3) {
        Ok(w) => println!("   ✓ Wrote {} bytes", w),
        Err(e) => println!("   ✗ {}", e),
    }
    thread::sleep(Duration::from_millis(200));
    
    println!("📤 Try 4: Set brightness to 50%");
    let cmd4 = vec![0x02, 0x03, 50];
    match device.write(&cmd4) {
        Ok(w) => println!("   ✓ Wrote {} bytes", w),
        Err(e) => println!("   ✗ {}", e),
    }
    thread::sleep(Duration::from_millis(200));
    
    println!("📤 Try 5: Display ready command");
    let cmd5 = vec![0x02, 0x0D];
    match device.write(&cmd5) {
        Ok(w) => println!("   ✓ Wrote {} bytes", w),
        Err(e) => println!("   ✗ {}", e),
    }
    thread::sleep(Duration::from_millis(200));
    
    println!();
    println!("📡 Now monitoring for button events for 30 seconds...");
    println!("   Press buttons on the device!");
    println!();
    
    let mut buf = [0u8; 512];
    let mut event_count = 0;
    let start_time = std::time::Instant::now();
    
    while start_time.elapsed().as_secs() < 30 {
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                event_count += 1;
                
                let is_handshake = buf[0] == 0x41 && buf[1] == 0x43 && buf[2] == 0x4b;
                
                if !is_handshake {
                    println!("\n🎯 EVENT #{} - {} bytes", event_count, size);
                    print!("   ");
                    for i in 0..size.min(32) {
                        print!("{:02x} ", buf[i]);
                    }
                    println!();
                    
                    if size >= 4 {
                        println!("   Bytes [0-3]: {:02x} {:02x} {:02x} {:02x}", 
                                 buf[0], buf[1], buf[2], buf[3]);
                    }
                    println!();
                } else {
                    print!(".");
                    if event_count % 50 == 0 {
                        print!(" [{}]\n", event_count);
                    }
                    std::io::Write::flush(&mut std::io::stdout()).ok();
                }
            }
            Ok(_) => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                eprintln!("\n❌ Read error: {}", e);
                break;
            }
        }
    }
    
    println!("\n");
    if event_count == 0 {
        println!("❌ No events received");
    } else {
        println!("📊 Received {} events total", event_count);
    }
}
