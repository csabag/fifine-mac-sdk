use hidapi::HidApi;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use image::{ImageBuffer, Rgb, RgbImage};
use std::f32::consts::PI;

const BUTTON_SIZE: u32 = 100;
const CUBE_SIZE: f32 = 30.0;
const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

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

    fn render_frame(&self, color: CubeColor) -> Vec<u8> {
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

        // Rotate image 180 degrees (upside down for Fifine D6)
        use image::imageops;
        img = imageops::rotate180(&img);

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

    fn next_frame(&mut self) -> Vec<u8> {
        let frame_data = self.cube.render_frame(self.current_color);
        self.cube.next_frame();
        frame_data
    }
}

const STP_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x53, 0x54, 0x50, 0x00, 0x00];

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
    println!("║   Interactive Animated 3D Cube - Fifine D6           ║");
    println!("║   Press button 1 to cycle colors!                    ║");
    println!("╚═══════════════════════════════════════════════════════╝\n");
    
    let fps: u32 = 6;
    let frame_duration = Duration::from_millis(1000 / fps as u64);
    
    let animator = Arc::new(Mutex::new(ButtonAnimator::new(fps)));
    
    println!("🎬 Animation: 6 FPS spinning cube (rotated 180°)");
    println!("🎨 Initial color: Green");
    println!("🔄 Cycle: Green → Blue → Yellow → Red\n");
    println!("📍 Animating button ID: 11 (should be top-left)");
    println!("👆 Press ANY button to change colors!\n");
    
    let api = HidApi::new()?;
    let mut last_color = CubeColor::Green;
    let mut frame_counter = 0u32;
    
    loop {
        let loop_start = Instant::now();
        
        // Phase 1: Send animation frame (open control endpoint)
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
            
            let frame = {
                let mut anim = animator.lock().unwrap();
                anim.next_frame()
            };
            
            if let Err(e) = send_button_image(&device, 11, &frame) {
                eprintln!("⚠️  Failed to send frame: {}", e);
            }
            
            frame_counter += 1;
            if frame_counter % 12 == 0 {
                print!(".");
                std::io::Write::flush(&mut std::io::stdout()).ok();
            }
            
            // Device is dropped here, closing control endpoint
        }
        
        // Small delay before opening event endpoint
        thread::sleep(Duration::from_millis(5));
        
        // Phase 2: Check for button events (open event endpoint)
        {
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
            
            let mut buf = vec![0u8; 65];
            
            // Check for button events (longer timeout to catch presses)
            match device.read_timeout(&mut buf, 100) {
                Ok(n) if n >= 11 && &buf[0..7] == b"ACK\0\0OK" => {
                    let button_id = buf[9];
                    let state = buf[10];
                    
                    // Detect button press (down) and release (up) events
                    if state == 0x01 {
                        println!("\n🔽 Button {} pressed (down)", button_id);
                        
                        // Change color on button press
                        let mut anim = animator.lock().unwrap();
                        anim.on_button_press();
                        let new_color = anim.get_current_color();
                        
                        if new_color != last_color {
                            println!("🎨 Color changed: {} → {}", last_color.name(), new_color.name());
                            last_color = new_color;
                        }
                    } else if state == 0x00 {
                        println!("\n🔼 Button {} released (up)", button_id);
                    }
                }
                _ => {}
            }
            
            // Device is dropped here, closing event endpoint
        }
        
        // Maintain target FPS
        let elapsed = loop_start.elapsed();
        if elapsed < frame_duration {
            thread::sleep(frame_duration - elapsed);
        }
    }
}
