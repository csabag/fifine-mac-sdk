use hidapi::{HidApi, HidDevice};
use image::{DynamicImage, ImageBuffer, Rgba};
use std::error::Error;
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

const PALETTE: &[(u8, u8, u8)] = &[
    (220, 50, 50),
    (50, 220, 50),
    (50, 50, 220),
    (240, 200, 60),
    (220, 60, 220),
    (60, 220, 220),
    (245, 135, 40),
    (130, 60, 240),
    (240, 190, 200),
    (130, 230, 80),
];

fn main() -> Result<(), Box<dyn Error>> {
    println!("══════════════════════════════════════════════════════");
    println!("🔧 Fifine D6 – full panel image updater");
    println!("   • Uses CRT BAT/STP protocol captured from USB trace");
    println!("   • Generates numbered coordinates in-memory per button");
    println!("══════════════════════════════════════════════════════\n");

    let api = HidApi::new()?;
    let control = open_interface(&api, 0x0001)?;
    println!("✅ Connected to usage 0x0001 (command channel)\n");

    send_init_sequence(&control)?;

    for (idx, button_id) in (1u8..=15).enumerate() {
        let row = ((button_id - 1) / 5) + 1;
        let col = ((button_id - 1) % 5) + 1;
        let frame = idx as u32;
        let jpeg = generate_button_image(row, col, frame)?;

        println!("➡️  Button {:02} ← ({},{}) frame {}", button_id, row, col, frame);
        send_button_image(&control, button_id, &jpeg)?;
        thread::sleep(Duration::from_millis(40));

        // Keep firmware happy by committing + poking heartbeat regularly
        send_command(&control, "STP", STP_COMMAND)?;
        if (idx + 1) % 5 == 0 {
            send_command(&control, "HAN", HAN_COMMAND)?;
            send_command(&control, "DIS", DIS_COMMAND)?;
        }
        thread::sleep(Duration::from_millis(40));
    }

    println!("\n🎉 All 15 slots were updated with generated coordinate labels.");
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

fn generate_button_image(row: u8, col: u8, frame: u32) -> Result<Vec<u8>, Box<dyn Error>> {
    let idx = ((row - 1) * 5 + (col - 1)) as usize;
    let bg = PALETTE[(idx + frame as usize) % PALETTE.len()];

    let mut img = ImageBuffer::from_pixel(100, 100, Rgba([bg.0, bg.1, bg.2, 255]));
    let text = format!("{},{}", row, col);
    draw_simple_text(&mut img, &text);

    let rgb = DynamicImage::ImageRgba8(img).into_rgb8();
    let mut out = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut out);
    rgb.write_to(&mut cursor, image::ImageFormat::Jpeg)?;
    Ok(out)
}

const GLYPHS: &[(char, [&str; 7])] = &[
    (
        '0',
        [
            "11111",
            "10001",
            "10001",
            "10001",
            "10001",
            "10001",
            "11111",
        ],
    ),
    (
        '1',
        [
            "00100",
            "01100",
            "00100",
            "00100",
            "00100",
            "00100",
            "01110",
        ],
    ),
    (
        '2',
        [
            "11111",
            "00001",
            "00001",
            "11111",
            "10000",
            "10000",
            "11111",
        ],
    ),
    (
        '3',
        [
            "11111",
            "00001",
            "00001",
            "01111",
            "00001",
            "00001",
            "11111",
        ],
    ),
    (
        '4',
        [
            "10001",
            "10001",
            "10001",
            "11111",
            "00001",
            "00001",
            "00001",
        ],
    ),
    (
        '5',
        [
            "11111",
            "10000",
            "10000",
            "11111",
            "00001",
            "00001",
            "11111",
        ],
    ),
    (
        ',',
        [
            "00000",
            "00000",
            "00000",
            "00000",
            "00000",
            "00100",
            "01100",
        ],
    ),
];

fn draw_simple_text(img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, text: &str) {
    let scale = 10;
    let glyph_w = 5;
    let glyph_h = 7;
    let spacing = 1;
    let len = text.chars().count() as i32;
    let total_width = len * (glyph_w + spacing) * scale - spacing * scale;
    let start_x = ((100 - total_width) / 2).max(0);
    let start_y = ((100 - glyph_h * scale) / 2).max(0);

    for (i, ch) in text.chars().enumerate() {
        if let Some(pattern) = GLYPHS.iter().find(|(c, _)| *c == ch).map(|(_, p)| p) {
            let ox = start_x + i as i32 * (glyph_w + spacing) * scale;
            draw_pattern(img, pattern, ox, start_y, scale);
        }
    }
}

fn draw_pattern(
    img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    pattern: &[&str; 7],
    ox: i32,
    oy: i32,
    scale: i32,
) {
    for (row, line) in pattern.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '1' {
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = ox + (col as i32 * scale) + dx;
                        let y = oy + (row as i32 * scale) + dy;
                        if (0..100).contains(&x) && (0..100).contains(&y) {
                            img.put_pixel(x as u32, y as u32, Rgba([255, 255, 255, 255]));
                        }
                    }
                }
            }
        }
    }
}
