//! # Fifine Amploigame D6 SDK
//!
//! Rust library for controlling the Fifine Amploigame D6 USB macro pad.
//!
//! ## Quick Start
//!
//! ```no_run
//! use fifine_d6::FifineManager;
//!
//! let manager = FifineManager::new()?;
//! manager.connect()?;
//!
//! // Create and set a button image
//! let image = FifineManager::create_button_image("Play", Some("▶"), "#00FF00");
//! manager.set_key_image(0, image)?;
//!
//! // Monitor button events
//! loop {
//!     if let Some((button, pressed)) = manager.parse_button_event(100)? {
//!         println!("Button {} {}", button, if pressed { "pressed" } else { "released" });
//!     }
//! }
//! # Ok::<(), String>(())
//! ```
//!
//! ## USB Protocol
//!
//! ## Button-to-Screen Mapping
//!
//! ⚠️ IMPORTANT: Button IDs and screen positions are INVERTED!
//!
//! To display an image at the TOP-LEFT position, send to button 11, NOT button 1!
//!
//! ```text
//! Screen Layout (physical device):
//! ┌────┬────┬────┬────┬────┐
//! │ 11 │ 12 │ 13 │ 14 │ 15 │  Row 1 (top)
//! ├────┼────┼────┼────┼────┤
//! │  6 │  7 │  8 │  9 │ 10 │  Row 2 (middle)
//! ├────┼────┼────┼────┼────┤
//! │  1 │  2 │  3 │  4 │  5 │  Row 3 (bottom)
//! └────┴────┴────┴────┴────┘
//! ```
//!
//! ## Image Orientation
//!
//! All images are automatically rotated 180° by `create_button_image()` and
//! `set_key_image()` to appear right-side up on the device.

pub mod animated_cube;

pub use animated_cube::{ButtonAnimator, CubeColor};

use hidapi::{HidApi, HidDevice};
use image::{ImageBuffer, Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

// Fifine Amploigame D6 constants
const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

// Fifine Amploigame D6 has 15 buttons (3 rows × 5 columns)
const NUM_KEYS: usize = 15;
const ICON_SIZE: u32 = 100;  // 100×100 JPEG images

// Protocol constants - ALL packets must be exactly 512 bytes
const PACKET_SIZE: usize = 512;

// Initialization sequence (sent when connecting)
const INIT_SEQUENCE: &[(&str, &[u8])] = &[
    ("DIS",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00]),
    ("LIG",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("QUCMD", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44, 0x11, 0x11, 0x00, 0x11, 0x00, 0x11]),
    ("LIG",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("CLE",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00, 0x00, 0xff]),
];

// Command constants
const STP_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x53, 0x54, 0x50, 0x00, 0x00]; // Stop
const HAN_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x48, 0x41, 0x4e, 0x00, 0x00]; // Handle
const DIS_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00]; // Display

// Button event format: ACK\0\0OK\0\0[ButtonID][State]
const ACK_HEADER: &[u8] = b"ACK\0\0OK";
const BUTTON_PRESSED: u8 = 0x01;
const BUTTON_RELEASED: u8 = 0x00;

// Embed a font for text rendering
const EMBEDDED_FONT: &[u8] = include_bytes!("../fonts/Inter-Bold.ttf");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonConfig {
    pub id: u32,
    pub label: String,
    pub sublabel: Option<String>,
    pub color: String,
}

pub struct FifineDeck {
    api: Arc<HidApi>,
    connected: bool,
}

impl FifineDeck {
    pub fn new() -> Result<Self, String> {
        let api = HidApi::new().map_err(|e| format!("Failed to init HID API: {}", e))?;
        
        Ok(FifineDeck {
            api: Arc::new(api),
            connected: false,
        })
    }

    /// Open the control endpoint (usage 0x0001) for sending images/commands
    fn open_control(&self) -> Result<HidDevice, String> {
        self.api
            .device_list()
            .find(|dev| {
                dev.vendor_id() == VENDOR_ID
                && dev.product_id() == PRODUCT_ID
                && dev.usage_page() == USAGE_PAGE
                && dev.usage() == 0x0001
            })
            .ok_or("Control endpoint not found")?
            .open_device(&self.api)
            .map_err(|e| format!("Failed to open control endpoint: {}", e))
    }

    /// Open the event endpoint (usage 0x0002) for receiving button events
    fn open_events(&self) -> Result<HidDevice, String> {
        self.api
            .device_list()
            .find(|dev| {
                dev.vendor_id() == VENDOR_ID
                && dev.product_id() == PRODUCT_ID
                && dev.usage_page() == USAGE_PAGE
                && dev.usage() == 0x0002
            })
            .ok_or("Event endpoint not found")?
            .open_device(&self.api)
            .map_err(|e| format!("Failed to open event endpoint: {}", e))
    }

    /// Write a payload padded to 512 bytes
    fn write_padded_512(device: &HidDevice, payload: &[u8]) -> Result<(), String> {
        let mut packet = [0u8; PACKET_SIZE];
        packet[..payload.len()].copy_from_slice(payload);
        device.write(&packet)
            .map_err(|e| format!("Write failed: {}", e))?;
        Ok(())
    }

    pub fn connect(&mut self) -> Result<(), String> {
        log::info!("✅ Connecting to Fifine Amploigame D6...");
        
        // Test connection by opening control endpoint
        let device = self.open_control()?;
        
        // Get device info
        if let Ok(Some(manufacturer)) = device.get_manufacturer_string() {
            log::info!("Manufacturer: {}", manufacturer);
        }
        if let Ok(Some(product)) = device.get_product_string() {
            log::info!("Product: {}", product);
        }
        if let Ok(Some(serial)) = device.get_serial_number_string() {
            log::info!("Serial: {}", serial);
        }
        
        // Send initialization sequence
        log::info!("📤 Sending init commands...");
        for (name, payload) in INIT_SEQUENCE {
            Self::write_padded_512(&device, payload)?;
            log::debug!("   Sent {}", name);
            thread::sleep(Duration::from_millis(10));
        }
        
        log::info!("🎉 Device initialized successfully!");
        self.connected = true;
        
        // Close control endpoint (will reopen when needed)
        drop(device);
        
        Ok(())
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }

    pub fn disconnect(&mut self) {
        self.connected = false;
        log::info!("Fifine device disconnected");
    }

    /// Create a button image with label and optional sublabel
    pub fn create_button_image(label: &str, sublabel: Option<&str>, bg_color: &str) -> Vec<u8> {
        let mut img: RgbaImage = ImageBuffer::new(ICON_SIZE, ICON_SIZE);

        // Parse hex color
        let (r, g, b) = parse_hex_color(bg_color);

        // Fill background
        for pixel in img.pixels_mut() {
            *pixel = Rgba([r, g, b, 255]);
        }

        // Load font for text rendering
        match FontRef::try_from_slice(EMBEDDED_FONT) {
            Ok(font) => {
                let white = Rgba([255u8, 255u8, 255u8, 255u8]);

                // Calculate actual text width using glyph metrics
                let calc_text_width = |text: &str, scale: PxScale, f: &FontRef| -> f32 {
                    let scaled_font = f.as_scaled(scale);
                    text.chars()
                        .map(|c| scaled_font.h_advance(f.glyph_id(c)))
                        .sum()
                };

                // Calculate font sizes based on text length
                let label_scale = if label.len() <= 2 {
                    PxScale::from(32.0)
                } else if label.len() <= 6 {
                    PxScale::from(20.0)
                } else {
                    PxScale::from(16.0)
                };

                // Calculate text position (center horizontally)
                let label_width = calc_text_width(label, label_scale, &font);
                let label_x = ((ICON_SIZE as f32 - label_width) / 2.0).max(2.0) as i32;

                // If we have a sublabel, position both lines centered vertically
                let label_y = if sublabel.is_some() { 28 } else { 38 };

                // Draw main label
                draw_text_mut(&mut img, white, label_x, label_y, label_scale, &font, label);

                // Draw sublabel if present
                if let Some(sub) = sublabel {
                    let sub_scale = if sub.len() <= 2 {
                        PxScale::from(18.0)
                    } else {
                        PxScale::from(14.0)
                    };
                    let sub_width = calc_text_width(sub, sub_scale, &font);
                    let sub_x = ((ICON_SIZE as f32 - sub_width) / 2.0).max(2.0) as i32;
                    draw_text_mut(&mut img, white, sub_x, 55, sub_scale, &font, sub);
                }
            }
            Err(e) => {
                log::warn!("Failed to load font for button rendering: {:?}", e);
            }
        }

        // Convert RGBA to RGB (JPEG doesn't support alpha channel)
        let mut rgb_img: image::RgbImage = image::DynamicImage::ImageRgba8(img).into_rgb8();

        // Rotate 180° for Fifine D6 (device displays images upside down)
        use image::imageops;
        rgb_img = imageops::rotate180(&rgb_img);

        // Convert to JPEG format with quality 85 (matches working protocol)
        let mut jpeg_data = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut jpeg_data);
        
        match rgb_img.write_to(&mut cursor, image::ImageFormat::Jpeg) {
            Ok(_) => {},
            Err(e) => {
                log::warn!("Failed to encode JPEG: {:?}", e);
            }
        }

        jpeg_data
    }

    /// Set button image using the complete working protocol
    /// Button IDs are 1-15 (NOT zero-indexed!)
    pub fn set_key_image(&self, key_index: usize, image_data: &[u8]) -> Result<(), String> {
        if !self.is_connected() {
            return Err("Not connected".to_string());
        }
        
        if key_index >= NUM_KEYS {
            return Err(format!("Invalid key index: {} (must be 0-14)", key_index));
        }
        
        // Convert 0-based index to 1-based button ID (1-15)
        let button_id = (key_index + 1) as u8;
        
        log::debug!("Setting image for button {} (index {})", button_id, key_index);
        
        // Open control endpoint
        let device = self.open_control()?;
        
        // Send BAT header: CRT\0\0BAT\0\0[SIZE_HI][SIZE_LO][BUTTON_ID]
        let len = image_data.len() as u16;
        let mut header = [0u8; 13];
        header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
        header[10] = (len >> 8) as u8;    // High byte of size
        header[11] = (len & 0xff) as u8;  // Low byte of size
        header[12] = button_id;
        
        Self::write_padded_512(&device, &header)?;
        thread::sleep(Duration::from_millis(10));
        
        // Send JPEG data in 512-byte chunks
        for chunk in image_data.chunks(PACKET_SIZE) {
            let mut packet = [0u8; PACKET_SIZE];
            packet[..chunk.len()].copy_from_slice(chunk);
            device.write(&packet)
                .map_err(|e| format!("Failed to send image chunk: {}", e))?;
            thread::sleep(Duration::from_millis(5));
        }
        
        // Send STP command
        Self::write_padded_512(&device, STP_COMMAND)?;
        thread::sleep(Duration::from_millis(20));
        
        log::debug!("✅ Button {} image updated", button_id);
        
        Ok(())
    }

    /// Set multiple button images at once (more efficient)
    /// Button IDs in the map should be 0-based (0-14)
    pub fn set_multiple_images(&self, images: &[(usize, Vec<u8>)]) -> Result<(), String> {
        if !self.is_connected() {
            return Err("Not connected".to_string());
        }
        
        let device = self.open_control()?;
        
        for (idx, (key_index, image_data)) in images.iter().enumerate() {
            if *key_index >= NUM_KEYS {
                log::warn!("Skipping invalid key index: {}", key_index);
                continue;
            }
            
            let button_id = (*key_index + 1) as u8;
            
            // Send BAT header
            let len = image_data.len() as u16;
            let mut header = [0u8; 13];
            header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
            header[10] = (len >> 8) as u8;
            header[11] = (len & 0xff) as u8;
            header[12] = button_id;
            
            Self::write_padded_512(&device, &header)?;
            thread::sleep(Duration::from_millis(10));
            
            // Send JPEG chunks
            for chunk in image_data.chunks(PACKET_SIZE) {
                let mut packet = [0u8; PACKET_SIZE];
                packet[..chunk.len()].copy_from_slice(chunk);
                device.write(&packet)
                    .map_err(|e| format!("Failed to send image chunk: {}", e))?;
                thread::sleep(Duration::from_millis(5));
            }
            
            // Send STP
            Self::write_padded_512(&device, STP_COMMAND)?;
            thread::sleep(Duration::from_millis(20));
            
            // Send HAN+DIS every 5 buttons
            if (idx + 1) % 5 == 0 {
                Self::write_padded_512(&device, HAN_COMMAND)?;
                Self::write_padded_512(&device, DIS_COMMAND)?;
                thread::sleep(Duration::from_millis(20));
            }
            
            log::debug!("✅ Button {} updated ({}/{})", button_id, idx + 1, images.len());
        }
        
        Ok(())
    }

    /// Read button events from the event endpoint
    /// Returns (button_index_0_based, is_pressed) or None if no event
    pub fn parse_button_event(&self, timeout_ms: i32) -> Result<Option<(usize, bool)>, String> {
        let device = self.open_events()?;
        
        let mut buf = vec![0u8; 65];
        
        match device.read_timeout(&mut buf, timeout_ms) {
            Ok(n) if n >= 11 && &buf[0..7] == ACK_HEADER => {
                let button_id = buf[9] as usize;
                let state = buf[10];
                
                // Button IDs are 1-15, convert to 0-based index
                if button_id >= 1 && button_id <= NUM_KEYS {
                    let zero_based_index = button_id - 1;
                    let is_pressed = state == BUTTON_PRESSED;
                    
                    log::debug!("Button {} (index {}) {}", 
                        button_id, zero_based_index,
                        if is_pressed { "pressed" } else { "released" });
                    
                    Ok(Some((zero_based_index, is_pressed)))
                } else {
                    log::warn!("Invalid button ID: {}", button_id);
                    Ok(None)
                }
            }
            Ok(_) => Ok(None), // Timeout or unexpected data
            Err(e) => Err(format!("Read error: {}", e)),
        }
    }

    /// Legacy compatibility: read_keys returns array of button states
    pub fn read_keys(&self, timeout_ms: i32) -> Result<Option<Vec<bool>>, String> {
        // For now, just return None for timeout
        // A full implementation would track button state
        match self.parse_button_event(timeout_ms)? {
            Some(_) => {
                // Would need to track state to return full array
                Ok(None)
            }
            None => Ok(None),
        }
    }
}

fn parse_hex_color(hex: &str) -> (u8, u8, u8) {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        (r, g, b)
    } else {
        (0, 0, 0)
    }
}

// Manager for background operations
pub struct FifineManager {
    deck: Arc<Mutex<FifineDeck>>,
}

impl FifineManager {
    pub fn new() -> Result<Self, String> {
        Ok(FifineManager {
            deck: Arc::new(Mutex::new(FifineDeck::new()?)),
        })
    }

    pub fn connect(&self) -> Result<(), String> {
        let mut deck = self.deck.lock().map_err(|_| "Lock error")?;
        deck.connect()
    }

    pub fn is_connected(&self) -> bool {
        self.deck.lock().map(|d| d.is_connected()).unwrap_or(false)
    }

    pub fn disconnect(&self) {
        if let Ok(mut deck) = self.deck.lock() {
            deck.disconnect();
        }
    }

    pub fn set_key_image(&self, key_index: usize, image_data: Vec<u8>) -> Result<(), String> {
        let deck = self.deck.lock().map_err(|_| "Lock error")?;
        deck.set_key_image(key_index, &image_data)
    }

    pub fn set_multiple_images(&self, images: Vec<(usize, Vec<u8>)>) -> Result<(), String> {
        let deck = self.deck.lock().map_err(|_| "Lock error")?;
        deck.set_multiple_images(&images)
    }

    pub fn parse_button_event(&self, timeout_ms: i32) -> Result<Option<(usize, bool)>, String> {
        let deck = self.deck.lock().map_err(|_| "Lock error")?;
        deck.parse_button_event(timeout_ms)
    }
}
