use hidapi::HidApi;
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Try sending as feature reports with report ID
const VERSION_QUERY: &[u8] = &[0xa1, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02];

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
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   FIFINE D6 - Feature Report Test                   ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    println!("🔌 Opening control endpoint...");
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
    
    // Try 1: Send version query as feature report
    println!("=== Test 1: Version Query via Feature Report ===\n");
    println!("📤 Trying send_feature_report...");
    
    match device.send_feature_report(VERSION_QUERY) {
        Ok(n) => {
            println!("✅ Sent {} bytes via feature report", n);
            
            // Try to read feature response
            let mut buf = [0u8; 128];
            buf[0] = 0xa1; // Report ID
            thread::sleep(Duration::from_millis(100));
            
            match device.get_feature_report(&mut buf) {
                Ok(n) => {
                    println!("📥 Got feature response ({} bytes): {:02x?}", n, &buf[..n]);
                }
                Err(e) => println!("⚠️  get_feature_report failed: {}", e),
            }
        }
        Err(e) => println!("❌ send_feature_report failed: {}", e),
    }
    
    println!();
    thread::sleep(Duration::from_millis(200));
    
    // Try 2: Send init commands as feature reports
    println!("=== Test 2: Init Commands via Feature Report ===\n");
    
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        print!("   Command {} ... ", i + 1);
        match device.send_feature_report(cmd) {
            Ok(n) => println!("✅ {} bytes", n),
            Err(e) => println!("❌ {}", e),
        }
        thread::sleep(Duration::from_millis(50));
    }
    
    println!();
    
    // Try 3: Regular write with report ID prefix
    println!("=== Test 3: Write with Report ID 0x00 ===\n");
    
    for (i, cmd) in INIT_COMMANDS.iter().enumerate() {
        let mut with_id = vec![0x00]; // Report ID 0
        with_id.extend_from_slice(cmd);
        
        print!("   Command {} (with report ID) ... ", i + 1);
        match device.write(&with_id) {
            Ok(n) => println!("✅ {} bytes", n),
            Err(e) => println!("❌ {}", e),
        }
        thread::sleep(Duration::from_millis(50));
    }
    
    println!();
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║                                                      ║");
    println!("║   Check device for any changes!                      ║");
    println!("║                                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    println!("💡 Tested 3 different USB transfer methods");
    println!("   1. Feature reports (HID configuration)");
    println!("   2. Feature reports for init");
    println!("   3. Regular write with report ID");
    
    Ok(())
}
