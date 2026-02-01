use hidapi::{HidApi, HidDevice};
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;

fn try_init_sequence(device: &HidDevice, name: &str, data: &[u8], use_feature: bool) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n=== Testing: {} ===", name);
    println!("Data: {:02x?}", &data[..std::cmp::min(20, data.len())]);
    
    let result = if use_feature {
        device.send_feature_report(data).map(|_| data.len())
    } else {
        device.write(data)
    };

    match result {
        Ok(bytes) => {
            println!("✅ Sent {} bytes successfully", bytes);
            
            // Wait a bit for device to respond
            thread::sleep(Duration::from_millis(100));
            
            // Try to read response
            let mut buf = [0u8; 65];
            match device.read_timeout(&mut buf, 500) {
                Ok(n) if n > 0 => {
                    println!("📥 Received {} bytes: {:02x?}", n, &buf[..n]);
                }
                Ok(_) => println!("📭 No response (timeout)"),
                Err(e) => println!("⚠️  Read error: {}", e),
            }
            
            Ok(())
        }
        Err(e) => {
            println!("❌ Failed: {}", e);
            Err(Box::new(e))
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("FIFINE D6 Initialization Sequence Tester\n");
    
    let api = HidApi::new()?;
    let device = api.open(FIFINE_VID, FIFINE_PID)?;
    
    println!("✅ Connected to FIFINE D6");
    println!("Manufacturer: {:?}", device.get_manufacturer_string()?);
    println!("Product: {:?}", device.get_product_string()?);
    
    // Test 1: Stream Deck reset command
    let mut reset_cmd = vec![0x0B, 0x63];
    reset_cmd.resize(17, 0x00);
    try_init_sequence(&device, "Stream Deck Reset (0x0B 0x63)", &reset_cmd, true)?;
    
    thread::sleep(Duration::from_secs(1));
    
    // Test 2: Stream Deck brightness (50%)
    let mut brightness_cmd = vec![0x05, 0x55, 0xaa, 0xd1, 0x01, 50];
    brightness_cmd.resize(17, 0x00);
    try_init_sequence(&device, "Stream Deck Brightness", &brightness_cmd, true)?;
    
    thread::sleep(Duration::from_secs(1));
    
    // Test 3: Reset key stream
    let mut reset_stream = vec![0x02];
    reset_stream.resize(8191, 0x00);
    try_init_sequence(&device, "Stream Deck Reset Key Stream", &reset_stream, false)?;
    
    thread::sleep(Duration::from_secs(1));
    
    // Test 4: Simple ACK response
    let ack_response = vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b]; // "ACK OK"
    try_init_sequence(&device, "ACK Response", &ack_response, false)?;
    
    thread::sleep(Duration::from_secs(1));
    
    // Test 5: Try reading after all init sequences
    println!("\n=== Monitoring for button events (10 seconds) ===");
    println!("Press buttons now!");
    
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 10 {
        let mut buf = [0u8; 65];
        match device.read_timeout(&mut buf, 100) {
            Ok(n) if n > 0 => {
                println!("📥 [{:6.2}s] Received {} bytes: {:02x?}", 
                    start.elapsed().as_secs_f32(), n, &buf[..n]);
            }
            _ => {}
        }
    }
    
    println!("\n✅ Test complete");
    
    Ok(())
}
