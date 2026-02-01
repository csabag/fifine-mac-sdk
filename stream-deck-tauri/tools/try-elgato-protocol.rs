use hidapi::HidApi;
use std::time::Duration;
use std::thread;

const VENDOR_ID: u16 = 0x3142;  // Fifine
const PRODUCT_ID: u16 = 0x0007; // Fifine D6

fn main() {
    println!("🧪 Testing Elgato Protocol on Fifine Device\n");
    
    let api = HidApi::new().expect("Failed to init HID API");
    let device = api.open(VENDOR_ID, PRODUCT_ID).expect("Failed to open device");
    
    println!("✅ Connected to Fifine D6\n");
    
    // Try Elgato Stream Deck initialization sequences
    
    println!("📤 Trying Elgato reset command...");
    let reset = vec![0x03, 0x02];
    match device.send_feature_report(&reset) {
        Ok(_) => println!("   ✓ Sent reset"),
        Err(e) => println!("   ✗ Failed: {}", e),
    }
    thread::sleep(Duration::from_millis(200));
    
    println!("📤 Trying Elgato brightness (50%)...");
    let brightness = vec![0x03, 0x08, 50, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    match device.send_feature_report(&brightness) {
        Ok(_) => println!("   ✓ Sent brightness"),
        Err(e) => println!("   ✗ Failed: {}", e),
    }
    thread::sleep(Duration::from_millis(200));
    
    println!("📤 Trying Elgato firmware version query...");
    let mut version_buf = vec![0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    match device.get_feature_report(&mut version_buf) {
        Ok(size) => {
            println!("   ✓ Got {} bytes:", size);
            print!("     ");
            for b in &version_buf[..size.min(16)] {
                print!("{:02x} ", b);
            }
            println!();
        }
        Err(e) => println!("   ✗ Failed: {}", e),
    }
    thread::sleep(Duration::from_millis(200));
    
    println!("📤 Trying Elgato serial number query...");
    let mut serial_buf = vec![0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    match device.get_feature_report(&mut serial_buf) {
        Ok(size) => {
            println!("   ✓ Got {} bytes:", size);
            print!("     ");
            for b in &serial_buf[..size.min(16)] {
                print!("{:02x} ", b);
            }
            println!();
        }
        Err(e) => println!("   ✗ Failed: {}", e),
    }
    
    println!();
    println!("📤 Trying some write commands...");
    
    // Try basic write commands
    let commands = vec![
        ("Start/Init", vec![0x02, 0x01]),
        ("Enable reporting", vec![0x03, 0x01]),
        ("Wake device", vec![0x01, 0x01]),
    ];
    
    for (name, cmd) in &commands {
        println!("   {} - {:?}", name, cmd);
        match device.write(cmd) {
            Ok(written) => println!("     ✓ Wrote {} bytes", written),
            Err(e) => println!("     ✗ Failed: {}", e),
        }
        thread::sleep(Duration::from_millis(100));
    }
    
    println!();
    println!("📡 Now monitoring for button events...");
    println!("   Press buttons on the device!");
    println!();
    
    let mut buf = [0u8; 512];
    let mut event_count = 0;
    let start_time = std::time::Instant::now();
    
    // Monitor for 30 seconds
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
                    println!("\n");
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
    
    if event_count == 0 {
        println!("\n❌ No events received. Elgato protocol doesn't work.");
    } else {
        println!("\n📊 Received {} events", event_count);
    }
}
