use hidapi::HidApi;
use image::{
    imageops::{self, FilterType},
    ImageBuffer, Rgb, RgbImage,
};
use std::collections::HashSet;
use std::f32::consts::PI;
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

const INIT_SEQUENCE: &[(&str, &[u8])] = &[
    ("DIS",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00]),
    ("LIG",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("QUCMD", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44, 0x11, 0x11, 0x00, 0x11, 0x00, 0x11]),
    ("LIG",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("CLE",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00, 0x00, 0xff]),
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

fn send_button_image(device: &hidapi::HidDevice, button_id: u8, data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let len = data.len() as u16;
    let mut header = [0u8; 13];
    header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
    header[10] = (len >> 8) as u8;
    header[11] = (len & 0xff) as u8;
    header[12] = button_id;
    
    write_padded_512(device, &header)?;
    thread::sleep(Duration::from_millis(10));
    
    for chunk in data.chunks(512) {
        let mut packet = [0u8; 512];
        packet[..chunk.len()].copy_from_slice(chunk);
        device.write(&packet)?;
        thread::sleep(Duration::from_millis(5));
    }
    
    write_padded_512(device, STP_COMMAND)?;
    thread::sleep(Duration::from_millis(20));
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔═══════════════════════════════════════════════════════╗");
    println!("║   Load Extracted Button Images - Fifine D6           ║");
    println!("╚═══════════════════════════════════════════════════════╝\n");
    
    let api = HidApi::new()?;
    
    // Open control endpoint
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
 
    println!("✅ Connected to Fifine D6\n");
    
    // Send init sequence
    println!("📤 Sending init commands...");
    for (name, payload) in INIT_SEQUENCE {
        write_padded_512(&device, payload)?;
        print!("   {} ", name);
        thread::sleep(Duration::from_millis(10));
    }
    println!("✅\n");
    
    // Image path
    let base_path = "../../extracted-button-images";
    
    println!("📸 Loading extracted images from: {}\n", base_path);
    
    // Map filename row/col to button IDs
    // Treat filename coordinates as button IDs directly:
    // - button_img_1_1.jpg = button 1
    // - button_img_1_5.jpg = button 5
    // - button_img_2_1.jpg = button 6
    // - button_img_3_5.jpg = button 15
    
    let mapping = [
        // (file_row, file_col) -> button_id
        (1, 1,  1), (1, 2,  2), (1, 3,  3), (1, 4,  4), (1, 5,  5),
        (2, 1,  6), (2, 2,  7), (2, 3,  8), (2, 4,  9), (2, 5, 10),
        (3, 1, 11), (3, 2, 12), (3, 3, 13), (3, 4, 14), (3, 5, 15),
    ];
    
    let mut loaded_count = 0;
    let mut button_count = 0;
    
    for (file_row, file_col, button_id) in mapping {
        let filename = format!("{}/button_img_{}_{}.jpg", base_path, file_row, file_col);
        
        match fs::read(&filename) {
            Ok(jpeg_data) => {
                println!("📂 Loaded: button_img_{}_{}.jpg ({} bytes)", file_row, file_col, jpeg_data.len());
                println!("   → Sending to button {} ...", button_id);
                
                // Send image WITHOUT rotation (already upside down)
                send_button_image(&device, button_id, &jpeg_data)?;
                
                println!("   ✅ Button {} updated", button_id);
                
                loaded_count += 1;
                button_count += 1;
                
                // Wait 50ms between button updates to avoid overwhelming the device
                thread::sleep(Duration::from_millis(50));
                
                // HAN+DIS every 5 buttons
                if button_count % 5 == 0 {
                    write_padded_512(&device, HAN_COMMAND)?;
                    write_padded_512(&device, DIS_COMMAND)?;
                    thread::sleep(Duration::from_millis(20));
                    println!("   🔄 Sent HAN+DIS sync");
                }
                
                println!();
            }
            Err(e) => {
                println!("⚠️  Skipping button_img_{}_{}.jpg: {}\n", file_row, file_col, e);
            }
        }
    }
    
    println!("╔═══════════════════════════════════════════════════════╗");
    println!("║   ✅ Images Loaded!                                   ║");
    println!("║                                                       ║");
    println!("║   Loaded: {} images                                  ║", loaded_count);
    println!("║   Sent to device: {} buttons                         ║", button_count);
    println!("╚═══════════════════════════════════════════════════════╝\n");
    
    if loaded_count < 15 {
        println!("⚠️  Warning: Only {} of 15 images were found", loaded_count);
        println!("   Some buttons may remain blank or show old content\n");
    }
    
    // Drop device to close control endpoint before animation
    drop(device);
    thread::sleep(Duration::from_millis(100));

    // Now start animated cube on button 15 (screen position 5, top-right corner)
    println!("╔═══════════════════════════════════════════════════════╗");
    println!("║   🎬 Starting Animated Cube                           ║");
    println!("║   Position: Button 15 (screen position 5, top-right) ║");
    println!("║   Press any button to cycle colors!                  ║");
    println!("╚═══════════════════════════════════════════════════════╝\n");
    
    let fps: u32 = 6;
    let frame_duration = Duration::from_millis(1000 / fps as u64);
    let animator = Arc::new(Mutex::new(ButtonAnimator::new(fps)));
    let mut last_color = CubeColor::Green;
    let mut frame_counter = 0u32;
    let mut frame_pause = false;
    let mut held_buttons: HashSet<u8> = HashSet::new();
    
    loop {
        let pressed_state = !held_buttons.is_empty();
        let frame_start = Instant::now();
        let frame_deadline = frame_start + frame_duration;

        {
            let control = api
                .device_list()
                .find(|dev| {
                    dev.vendor_id() == FIFINE_VID
                        && dev.product_id() == FIFINE_PID
                        && dev.usage_page() == USAGE_PAGE
                        && dev.usage() == 0x0001
                })
                .ok_or("Control endpoint not found")?
                .open_device(&api)?;

            let frame = {
                let mut anim = animator.lock().unwrap();
                anim.render_frame(pressed_state, frame_pause)
            };

            if let Err(e) = send_button_image(&control, 15, &frame) {
                eprintln!("⚠️  Failed to send frame: {}", e);
            }
        }

        if !frame_pause {
            frame_counter += 1;
            if frame_counter % 12 == 0 {
                print!(".");
                std::io::Write::flush(&mut std::io::stdout()).ok();
            }
        } else if frame_counter % fps == 0 {
            print!("⏸️");
            std::io::Write::flush(&mut std::io::stdout()).ok();
        }

        {
            let event = api
                .device_list()
                .find(|dev| {
                    dev.vendor_id() == FIFINE_VID
                        && dev.product_id() == FIFINE_PID
                        && dev.usage_page() == USAGE_PAGE
                        && dev.usage() == 0x0002
                })
                .ok_or("Event endpoint not found")?
                .open_device(&api)?;

            let mut buf = vec![0u8; 65];
            loop {
                let now = Instant::now();
                if now >= frame_deadline {
                    break;
                }
                let remaining = frame_deadline - now;
                let timeout_ms = remaining.as_millis().clamp(1, 200) as i32;

                match event.read_timeout(&mut buf, timeout_ms) {
                    Ok(n) if n >= 11 && &buf[0..7] == b"ACK\0\0OK" => {
                        let button_id = buf[9];
                        let state = buf[10];
                        if state == 0x01 {
                            if held_buttons.insert(button_id) {
                                frame_pause = true;
                                println!("\n🔽 Button {} pressed (down)", button_id);
                                let mut anim = animator.lock().unwrap();
                                anim.on_button_press();
                                let new_color = anim.get_current_color();
                                if new_color != last_color {
                                    println!("🎨 Color changed: {} → {}", last_color.name(), new_color.name());
                                    last_color = new_color;
                                }
                            }
                        } else if held_buttons.remove(&button_id) {
                            println!("\n🔼 Button {} released (up)", button_id);
                            if held_buttons.is_empty() {
                                frame_pause = false;
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("⚠️  Event read error: {}", e);
                        break;
                    }
                }
            }
        }

        let now = Instant::now();
        if now < frame_deadline {
            thread::sleep(frame_deadline - now);
        }
    }
}

// Animation code (from animated_cube_interactive)

const BUTTON_SIZE: u32 = 100;
const CUBE_SIZE: f32 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum CubeColor {
    Green,
    Blue,
    Yellow,
    Red,
}

impl CubeColor {
    fn to_rgb(&self) -> (u8, u8, u8) {
        match self {
            CubeColor::Green => (0, 255, 0),
            CubeColor::Blue => (0, 128, 255),
            CubeColor::Yellow => (255, 255, 0),
            CubeColor::Red => (255, 0, 0),
        }
    }
    
    fn name(&self) -> &str {
        match self {
            CubeColor::Green => "Green",
            CubeColor::Blue => "Blue",
            CubeColor::Yellow => "Yellow",
            CubeColor::Red => "Red",
        }
    }
}

#[derive(Clone, Copy)]
struct Point3D {
    x: f32,
    y: f32,
    z: f32,
}

impl Point3D {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Point3D { x, y, z }
    }

    fn rotate_x(&self, angle: f32) -> Point3D {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Point3D {
            x: self.x,
            y: self.y * cos_a - self.z * sin_a,
            z: self.y * sin_a + self.z * cos_a,
        }
    }

    fn rotate_y(&self, angle: f32) -> Point3D {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Point3D {
            x: self.x * cos_a + self.z * sin_a,
            y: self.y,
            z: -self.x * sin_a + self.z * cos_a,
        }
    }

    fn rotate_z(&self, angle: f32) -> Point3D {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Point3D {
            x: self.x * cos_a - self.y * sin_a,
            y: self.x * sin_a + self.y * cos_a,
            z: self.z,
        }
    }

    fn project(&self) -> (i32, i32) {
        let scale = 200.0 / (200.0 + self.z);
        let x = (self.x * scale + BUTTON_SIZE as f32 / 2.0) as i32;
        let y = (self.y * scale + BUTTON_SIZE as f32 / 2.0) as i32;
        (x, y)
    }
}

struct AnimatedCube {
    vertices: Vec<Point3D>,
    edges: Vec<(usize, usize)>,
    frame: u32,
    total_frames: u32,
}

impl AnimatedCube {
    fn new(fps: u32, rotation_duration_secs: f32) -> Self {
        let total_frames = (fps as f32 * rotation_duration_secs) as u32;
        
        let s = CUBE_SIZE / 2.0;
        let vertices = vec![
            Point3D::new(-s, -s, -s),
            Point3D::new(s, -s, -s),
            Point3D::new(s, s, -s),
            Point3D::new(-s, s, -s),
            Point3D::new(-s, -s, s),
            Point3D::new(s, -s, s),
            Point3D::new(s, s, s),
            Point3D::new(-s, s, s),
        ];

        let edges = vec![
            (0, 1), (1, 2), (2, 3), (3, 0),
            (4, 5), (5, 6), (6, 7), (7, 4),
            (0, 4), (1, 5), (2, 6), (3, 7),
        ];

        AnimatedCube {
            vertices,
            edges,
            frame: 0,
            total_frames,
        }
    }

    fn next_frame(&mut self) {
        self.frame = (self.frame + 1) % self.total_frames;
    }

    fn render_frame(&self, color: CubeColor, pressed: bool) -> Vec<u8> {
        let mut img: RgbImage = ImageBuffer::from_pixel(
            BUTTON_SIZE,
            BUTTON_SIZE,
            Rgb([0, 0, 0])
        );

        let t = self.frame as f32 / self.total_frames as f32;
        let angle_x = t * 2.0 * PI;
        let angle_y = t * 2.0 * PI * 0.7;
        let angle_z = t * 2.0 * PI * 0.5;

        let transformed: Vec<Point3D> = self.vertices
            .iter()
            .map(|v| v.rotate_x(angle_x).rotate_y(angle_y).rotate_z(angle_z))
            .collect();

        let projected: Vec<(i32, i32)> = transformed
            .iter()
            .map(|v| v.project())
            .collect();

        let (r, g, b) = color.to_rgb();
        let line_color = Rgb([r, g, b]);

        for &(start, end) in &self.edges {
            let (x0, y0) = projected[start];
            let (x1, y1) = projected[end];
            draw_line(&mut img, x0, y0, x1, y1, line_color);
        }

        // Rotate 180° for Fifine D6 (images are displayed upside down)
        img = imageops::rotate180(&img);

        if pressed {
            let shrink_ratio = 0.85;
            let shrink = (BUTTON_SIZE as f32 * shrink_ratio).round() as u32;
            if shrink > 0 && shrink < BUTTON_SIZE {
                let scaled = imageops::resize(&img, shrink, shrink, FilterType::Lanczos3);
                let dim = |c: u8| ((c as f32) * 0.15).round() as u8;
                let mut pressed_frame = ImageBuffer::from_pixel(
                    BUTTON_SIZE,
                    BUTTON_SIZE,
                    Rgb([dim(r), dim(g), dim(b)]),
                );
                let offset = ((BUTTON_SIZE - shrink) / 2) as i64;
                imageops::replace(&mut pressed_frame, &scaled, offset, offset);
                img = pressed_frame;
            }
        }

        let mut jpeg_data = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut jpeg_data);
        img.write_to(&mut cursor, image::ImageFormat::Jpeg).unwrap();

        jpeg_data
    }
}

fn draw_line(img: &mut RgbImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb<u8>) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx - dy;
    let mut x = x0;
    let mut y = y0;

    loop {
        if x >= 0 && x < BUTTON_SIZE as i32 && y >= 0 && y < BUTTON_SIZE as i32 {
            img.put_pixel(x as u32, y as u32, color);
        }

        if x == x1 && y == y1 {
            break;
        }

        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
    }
}

struct ButtonAnimator {
    cube: AnimatedCube,
    current_color: CubeColor,
    color_sequence: Vec<CubeColor>,
    color_index: usize,
}

impl ButtonAnimator {
    fn new(fps: u32) -> Self {
        ButtonAnimator {
            cube: AnimatedCube::new(fps, 2.0),
            current_color: CubeColor::Green,
            color_sequence: vec![
                CubeColor::Green,
                CubeColor::Blue,
                CubeColor::Yellow,
                CubeColor::Red,
            ],
            color_index: 0,
        }
    }

    fn on_button_press(&mut self) {
        self.color_index = (self.color_index + 1) % self.color_sequence.len();
        self.current_color = self.color_sequence[self.color_index];
    }
    
    fn get_current_color(&self) -> CubeColor {
        self.current_color
    }

    fn render_frame(&mut self, pressed: bool, paused: bool) -> Vec<u8> {
        let frame_data = self.cube.render_frame(self.current_color, pressed);
        if !paused {
            self.cube.next_frame();
        }
        frame_data
    }
}
