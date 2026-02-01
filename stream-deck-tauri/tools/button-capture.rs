use hidapi::HidApi;
use std::time::Duration;
use std::thread;

const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

fn main() {
    println!("🎯 Fifine Button Capture Test\n");
    
    let api = HidApi::new().expect("Failed to init HID API");
    
    // Open device
    let device = match api.open(VENDOR_ID, PRODUCT_ID) {
        Ok(d) => {
            println!("✅ Connected to Fifine D6\n");
            d
        }
        Err(e) => {
            eprintln!("❌ Failed to open device: {}", e);
            eprintln!("   Make sure Fifine app is NOT running!");
            return;
        }
    };
    
    // Send initialization ACK
    println!("📤 Sending initialization ACK...");
    let ack = vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00, 0x05, 0x01];
    match device.write(&ack) {
        Ok(written) => println!("   Wrote {} bytes\n", written),
        Err(e) => println!("   ⚠️  Write failed (might be OK): {}\n", e),
    }
    
    // Wait a moment
    thread::sleep(Duration::from_millis(500));
    
    println!("📡 Monitoring for button presses...");
    println!("   Press buttons on your Fifine device!");
    println!("   Press Ctrl+C to stop\n");
    println!("{}", "─".repeat(60));
    
    let mut buf = [0u8; 512];
    let mut press_count = 0;
    
    loop {
        match device.read_timeout(&mut buf, 100) {
            Ok(size) if size > 0 => {
                press_count += 1;
                println!("\n🔘 Button Event #{} ({} bytes)", press_count, size);
                
                // Print hex
                print!("   Hex: ");
                for i in 0..size {
                    print!("{:02x} ", buf[i]);
                    if (i + 1) % 16 == 0 && i < size - 1 {
                        print!("\n        ");
                    }
                }
                println!();
                
                // Print as binary for button state analysis
                if size >= 3 {
                    println!("   Byte 0: {:08b} ({})", buf[0], buf[0]);
                    println!("   Byte 1: {:08b} ({})", buf[1], buf[1]);
                    println!("   Byte 2: {:08b} ({})", buf[2], buf[2]);
                }
                
                println!("{}", "─".repeat(60));
            }
            Ok(_) => {
                // Timeout, no data
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                eprintln!("\n❌ Read error: {}", e);
                break;
            }
        }
    }
}
