use hidapi::{HidApi, HidDevice};
use std::error::Error;
use std::fs;
use std::thread;
use std::time::Duration;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Command payloads captured from the official app (before zero padding to 512 bytes)
const INIT_SEQUENCE: &[(&str, &[u8])] = &[
    ("DIS", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00]),
    ("LIG", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("QUCMD", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44, 0x11, 0x11, 0x00, 0x11, 0x00, 0x11]),
    ("LIG", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("CLE", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00, 0x00, 0xff]),
];

const HAN_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x48, 0x41, 0x4e, 0x00, 0x00];
const DIS_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00];
const STP_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x53, 0x54, 0x50, 0x00, 0x00];

const IMAGE_PATHS: [&str; 3] = [
    "../../labeled-buttons/button-r1-c1.jpg",
    "../../labeled-buttons/button-r1-c2.jpg",
    "../../labeled-buttons/button-r1-c3.jpg",
];

fn main() -> Result<(), Box<dyn Error>> {
    println!("══════════════════════════════════════════════════════");
    println!("🔧 Fifine D6 – full panel image updater");
    println!("   • Uses CRT BAT/STP protocol captured from USB trace");
    println!("   • Streams padded 512‑byte packets like the OEM app");
    println!("   • Cycles 3 extracted 100×100 JPGs across all 15 keys");
    println!("══════════════════════════════════════════════════════\n");

    let api = HidApi::new()?;
    let control = open_interface(&api, 0x0001)?;
    println!("✅ Connected to usage 0x0001 (command channel)\n");

    send_init_sequence(&control)?;

    // Load 3 images once, reuse them across buttons.
    let images: Vec<(String, Vec<u8>)> = IMAGE_PATHS
        .iter()
        .map(|path| {
            let data = fs::read(path)
                .map_err(|e| format!("Failed to read {path}: {e}"))?;
            if data.len() > 0xffff {
                return Err(format!(
                    "Image {path} is {} bytes (max 65535 supported)",
                    data.len()
                ));
            }
            // Simple sanity check: make sure this looks like a JPEG
            if !data.starts_with(&[0xff, 0xd8]) {
                return Err(format!("{path} is not a JPEG (missing FF D8 header)"));
            }
            Ok((path.to_string(), data))
        })
        .collect::<Result<_, _>>()?;
    println!("📦 Loaded {} images (cycling per button)\n", images.len());

    for (idx, button_id) in (1u8..=15).enumerate() {
        let (name, data) = &images[idx % images.len()];
        println!("➡️  Button {:02} ← {}", button_id, name);
        send_button_image(&control, button_id, data)?;
        thread::sleep(Duration::from_millis(40));

        // Keep firmware happy by committing + poking heartbeat regularly
        send_command(&control, "STP", STP_COMMAND)?;
        if (idx + 1) % 5 == 0 {
            send_command(&control, "HAN", HAN_COMMAND)?;
            send_command(&control, "DIS", DIS_COMMAND)?;
        }
        thread::sleep(Duration::from_millis(40));
    }

    println!("\n🎉 All 15 slots were updated. Check the hardware!");
    Ok(())
}

fn open_interface(api: &HidApi, usage: u16) -> Result<HidDevice, Box<dyn Error>> {
    api.device_list()
        .find(|dev| {
            dev.vendor_id() == FIFINE_VID
                && dev.product_id() == FIFINE_PID
                && dev.usage_page() == USAGE_PAGE
                && dev.usage() == usage
        })
        .ok_or_else(|| format!("Could not find usage 0x{usage:04x}").into())
        .and_then(|info| info.open_device(api).map_err(|e| e.into()))
}

fn write_padded(device: &HidDevice, payload: &[u8]) -> Result<(), Box<dyn Error>> {
    if payload.len() > 512 {
        return Err("payload exceeds 512 bytes".into());
    }
    let mut packet = [0u8; 512];
    packet[..payload.len()].copy_from_slice(payload);
    device.write(&packet)?;
    Ok(())
}

fn send_command(device: &HidDevice, name: &str, payload: &[u8]) -> Result<(), Box<dyn Error>> {
    write_padded(device, payload)?;
    println!("   ↳ {name} command sent");
    thread::sleep(Duration::from_millis(10));
    Ok(())
}

fn send_init_sequence(device: &HidDevice) -> Result<(), Box<dyn Error>> {
    println!("=== Phase 1: CRT init (exact bytes from capture) ===");
    for (name, payload) in INIT_SEQUENCE {
        send_command(device, name, payload)?;
    }
    println!("=== Phase 1 complete ===\n");
    Ok(())
}

fn send_button_image(device: &HidDevice, button_id: u8, data: &[u8]) -> Result<(), Box<dyn Error>> {
    let len = data.len() as u16;
    let mut header = [0u8; 13];
    header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
    header[10] = (len >> 8) as u8;
    header[11] = (len & 0xff) as u8;
    header[12] = button_id;
    write_padded(device, &header)?;
    thread::sleep(Duration::from_millis(10));

    // Stream JPEG data in 512-byte packets, padding the last chunk
    let chunk_size = 512;
    let mut offset = 0;
    while offset < data.len() {
        let end = usize::min(offset + chunk_size, data.len());
        let mut packet = [0u8; 512];
        packet[..end - offset].copy_from_slice(&data[offset..end]);
        device.write(&packet)?;
        offset = end;
        thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}
