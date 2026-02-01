use hidapi::{HidApi, HidDevice};
use image::{ImageBuffer, Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

// Fifine Amploigame D6 constants
const VENDOR_ID: u16 = 0x3142;
const PRODUCT_ID: u16 = 0x0007;

// Fifine Amploigame D6 has 15 buttons (confirmed via testing)
const NUM_KEYS: usize = 15;
const ICON_SIZE: u32 = 72;  // TODO: Verify actual LCD size

// Protocol constants (discovered via USB packet capture)
// The device uses ASCII-based "CRT" commands with NULL-BYTE PADDING:
//
// Command format: [C][R][T][0x00][0x00][CMD_TEXT][0x00][0x00][optional_data]
// Response format: [A][C][K][0x00][0x00][O][K][0x00][0x00][data]
//
// Examples:
//   CRT\0\0CONNECT -> ACK\0\0OK\0\0 (initialization handshake)
//   CRT\0\0DIS\0\0  -> Display/Mode setting
//   CRT\0\0LIG\0\0* -> Lighting/Brightness control
//   CRT\0\0CLE\0\0  -> Clear screen/buffer
//   CRT\0\0BAT\0\0: -> Battery status request
//   CRT\0\0STP\0\0  -> Stop stream/session
//
// Button events come as: ACK\0\0OK\0\0 followed by button ID and state
const ACK_HEADER: [u8; 9] = [0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00]; // "ACK" + padding + "OK"
const BUTTON_PRESSED: u8 = 0x01;
const BUTTON_RELEASED: u8 = 0x00;

/// Build a CRT protocol command with proper null-byte padding
/// Format: CRT\0\0<command>\0\0[optional_suffix]
fn build_crt_command(command: &str, suffix: Option<&str>) -> Vec<u8> {
    let mut cmd = Vec::new();
    cmd.extend_from_slice(b"CRT");
    cmd.push(0x00);
    cmd.push(0x00);
    cmd.extend_from_slice(command.as_bytes());

    if let Some(s) = suffix {
        cmd.extend_from_slice(s.as_bytes());
    }

    cmd
}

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
    device: Option<HidDevice>,
    connected: bool,
}

impl FifineDeck {
    pub fn new() -> Self {
        FifineDeck {
            device: None,
            connected: false,
        }
    }

    pub fn connect(&mut self) -> Result<(), String> {
        let api = HidApi::new().map_err(|e| format!("Failed to init HID API: {}", e))?;

        match api.open(VENDOR_ID, PRODUCT_ID) {
            Ok(device) => {
                log::info!("✅ Connected to Fifine Amploigame D6");
                
                // Try to get device info
                if let Ok(Some(manufacturer)) = device.get_manufacturer_string() {
                    log::info!("Manufacturer: {}", manufacturer);
                }
                if let Ok(Some(product)) = device.get_product_string() {
                    log::info!("Product: {}", product);
                }
                if let Ok(Some(serial)) = device.get_serial_number_string() {
                    log::info!("Serial: {}", serial);
                }
                
                self.device = Some(device);
                self.connected = true;
                
                // Try to initialize the device
                log::info!("Attempting device initialization...");
                if let Err(e) = self.initialize() {
                    log::warn!("Initialization failed (device may still work): {}", e);
                }
                
                Ok(())
            }
            Err(e) => {
                log::warn!("Failed to connect to Fifine device: {}", e);
                self.connected = false;
                Err(format!("Failed to connect: {}", e))
            }
        }
    }
    
    /// Initialize the device using CRT protocol
    /// Send "CRT\0\0CONNECT" and wait for "ACK\0\0OK\0\0" response
    fn initialize(&self) -> Result<(), String> {
        let device = self.device.as_ref().ok_or("Not connected")?;

        log::info!("Sending CRT CONNECT command...");

        // Send CRT CONNECT command with proper null-byte padding
        let connect_cmd = build_crt_command("CONNECT", None);

        // Log what we're sending (hex dump for debugging)
        log::debug!("Sending {} bytes: {:02x?}", connect_cmd.len(), connect_cmd);

        device.write(&connect_cmd)
            .map_err(|e| format!("Failed to send CRT CONNECT: {}", e))?;

        log::info!("📤 Sent: CRT\\0\\0CONNECT");

        // Wait for ACK OK response
        let mut buf = [0u8; 512];

        log::info!("📥 Waiting for ACK OK response...");

        for attempt in 0..10 {
            match device.read_timeout(&mut buf, 500) {
                Ok(size) if size > 0 => {
                    // Check for ACK OK pattern (can be ASCII or binary)
                    let has_ack = size >= 3 && buf[0] == b'A' && buf[1] == b'C' && buf[2] == b'K';
                    let has_ok = buf[..size].windows(2).any(|w| w == b"OK");

                    if has_ack && has_ok {
                        log::info!("✅ Received ACK OK response ({} bytes)", size);

                        // Log the response for debugging
                        let ascii: String = buf[..size.min(20)]
                            .iter()
                            .map(|&b| if b >= 0x20 && b <= 0x7E { b as char } else { '.' })
                            .collect();
                        log::debug!("Response: {} (ASCII: {})",
                            buf[..size.min(20)]
                                .iter()
                                .map(|b| format!("{:02x}", b))
                                .collect::<Vec<_>>()
                                .join(" "),
                            ascii
                        );

                        // Device is now initialized
                        log::info!("🎉 Device initialized successfully!");
                        return Ok(());
                    }

                    log::debug!("Received {} bytes (not ACK OK): {:02x?}", size, &buf[..size.min(16)]);
                }
                Ok(_) => {
                    log::debug!("Attempt {}/10: timeout", attempt + 1);
                }
                Err(e) => {
                    log::warn!("Read error during initialization: {}", e);
                    return Err(format!("Read error: {}", e));
                }
            }
        }

        log::warn!("⚠️  No ACK OK response received after 10 attempts");
        log::warn!("Device may not support CRT protocol or may need different initialization");

        Err("Timeout waiting for ACK OK".to_string())
    }

    pub fn is_connected(&self) -> bool {
        self.connected && self.device.is_some()
    }

    pub fn disconnect(&mut self) {
        // Try to send stop command before disconnecting
        if let Some(ref device) = self.device {
            let stop_cmd = build_crt_command("STP", None);
            let _ = device.write(&stop_cmd);
            log::info!("Sent CRT\\0\\0STP (stop) command");
        }

        self.device = None;
        self.connected = false;
        log::info!("Fifine device disconnected");
    }

    /// Send CRT DIS command (Display/Mode setting)
    pub fn send_display_command(&self) -> Result<(), String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        let cmd = build_crt_command("DIS", None);
        device.write(&cmd)
            .map_err(|e| format!("Failed to send CRT DIS: {}", e))?;
        log::info!("Sent CRT\\0\\0DIS command");
        Ok(())
    }

    /// Send CRT LIG command (Lighting/Brightness control)
    /// The '*' suffix might indicate a parameter
    pub fn send_light_command(&self, level: Option<&str>) -> Result<(), String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        let suffix = level.unwrap_or("*");
        let cmd = build_crt_command("LIG", Some(suffix));
        device.write(&cmd)
            .map_err(|e| format!("Failed to send CRT LIG: {}", e))?;
        log::info!("Sent CRT\\0\\0LIG{} command", suffix);
        Ok(())
    }

    /// Send CRT CLE command (Clear screen/buffer)
    pub fn send_clear_command(&self) -> Result<(), String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        let cmd = build_crt_command("CLE", None);
        device.write(&cmd)
            .map_err(|e| format!("Failed to send CRT CLE: {}", e))?;
        log::info!("Sent CRT\\0\\0CLE command");
        Ok(())
    }

    /// Send CRT BAT command (Battery status request)
    /// Returns the response which should contain battery info
    pub fn request_battery_status(&self) -> Result<String, String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        let cmd = build_crt_command("BAT", Some(":"));
        device.write(&cmd)
            .map_err(|e| format!("Failed to send CRT BAT: {}", e))?;
        log::info!("Sent CRT\\0\\0BAT: command");

        // Read response
        let mut buf = [0u8; 512];
        match device.read_timeout(&mut buf, 1000) {
            Ok(size) if size > 0 => {
                let response = String::from_utf8_lossy(&buf[..size]).to_string();
                log::info!("Battery response: {}", response);
                Ok(response)
            }
            Ok(_) => Err("Timeout waiting for battery response".to_string()),
            Err(e) => Err(format!("Read error: {}", e)),
        }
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
                    PxScale::from(28.0)
                } else if label.len() <= 6 {
                    PxScale::from(18.0)
                } else {
                    PxScale::from(14.0)
                };

                // Calculate text position (center horizontally)
                let label_width = calc_text_width(label, label_scale, &font);
                let label_x = ((ICON_SIZE as f32 - label_width) / 2.0).max(2.0) as i32;

                // If we have a sublabel, position both lines centered vertically
                let label_y = if sublabel.is_some() { 18 } else { 28 };

                // Draw main label
                draw_text_mut(&mut img, white, label_x, label_y, label_scale, &font, label);

                // Draw sublabel if present
                if let Some(sub) = sublabel {
                    let sub_scale = if sub.len() <= 2 {
                        PxScale::from(16.0)
                    } else {
                        PxScale::from(13.0)
                    };
                    let sub_width = calc_text_width(sub, sub_scale, &font);
                    let sub_x = ((ICON_SIZE as f32 - sub_width) / 2.0).max(2.0) as i32;
                    draw_text_mut(&mut img, white, sub_x, 42, sub_scale, &font, sub);
                }
            }
            Err(e) => {
                log::warn!("Failed to load font for button rendering: {:?}", e);
            }
        }

        // Convert RGBA to RGB (JPEG doesn't support alpha channel)
        let rgb_img: image::RgbImage = image::DynamicImage::ImageRgba8(img).into_rgb8();

        // Convert to JPEG format
        let mut jpeg_data = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut jpeg_data);
        if let Err(e) = rgb_img.write_to(&mut cursor, image::ImageFormat::Jpeg) {
            log::warn!("Failed to encode JPEG: {:?}", e);
        }

        jpeg_data
    }

    /// Test: Try to read raw data from the device
    pub fn test_read(&self, timeout_ms: i32) -> Result<Vec<u8>, String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        
        let mut buf = [0u8; 512];
        
        match device.read_timeout(&mut buf, timeout_ms) {
            Ok(size) if size > 0 => {
                log::info!("Read {} bytes from Fifine device", size);
                
                // Try to decode ASCII if present
                let ascii_preview: String = buf[..size.min(20)]
                    .iter()
                    .map(|&b| if b >= 0x20 && b <= 0x7E { b as char } else { '.' })
                    .collect();
                log::info!("ASCII preview: {}", ascii_preview);
                
                Ok(buf[..size].to_vec())
            }
            Ok(_) => {
                Err("Timeout - no data received".to_string())
            }
            Err(e) => {
                Err(format!("Read error: {}", e))
            }
        }
    }
    
    /// Send ACK response to handshake
    pub fn send_ack(&self) -> Result<(), String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        
        // Try responding with ACK OK
        let ack_response = vec![0x41, 0x43, 0x4b, 0x00, 0x00, 0x4f, 0x4b, 0x00, 0x00];
        
        device.write(&ack_response)
            .map_err(|e| format!("Failed to send ACK: {}", e))?;
        
        log::info!("Sent ACK response");
        Ok(())
    }
    
    /// Continuous read with callback (for monitoring button presses)
    pub fn start_monitoring<F>(&self, timeout_ms: i32, max_reads: usize, mut callback: F) -> Result<Vec<Vec<u8>>, String>
    where
        F: FnMut(&[u8]),
    {
        let device = self.device.as_ref().ok_or("Not connected")?;
        let mut results = Vec::new();
        
        for _ in 0..max_reads {
            let mut buf = [0u8; 512];
            
            match device.read_timeout(&mut buf, timeout_ms) {
                Ok(size) if size > 0 => {
                    let data = buf[..size].to_vec();
                    callback(&data);
                    results.push(data);
                }
                Ok(_) => {
                    // Timeout, continue
                }
                Err(e) => {
                    log::warn!("Read error during monitoring: {}", e);
                    break;
                }
            }
        }
        
        Ok(results)
    }

    /// Test: Try to send a feature report
    pub fn test_send_feature(&self, data: &[u8]) -> Result<(), String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        
        device.send_feature_report(data)
            .map_err(|e| format!("Failed to send feature report: {}", e))?;
        
        log::info!("Sent {} bytes as feature report", data.len());
        Ok(())
    }

    /// Test: Try to write data
    pub fn test_write(&self, data: &[u8]) -> Result<(), String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        
        device.write(data)
            .map_err(|e| format!("Failed to write: {}", e))?;
        
        log::info!("Wrote {} bytes", data.len());
        Ok(())
    }

    /// Placeholder: Set button image (protocol unknown, needs discovery)
    pub fn set_key_image(&self, _key_index: usize, _image_data: &[u8]) -> Result<(), String> {
        if !self.is_connected() {
            return Err("Not connected".to_string());
        }
        
        // TODO: Implement once we discover the protocol
        log::warn!("set_key_image not implemented yet - need to discover protocol");
        Err("Protocol not yet discovered".to_string())
    }

    /// Read button states from Fifine device
    /// Protocol: [ACK header 9 bytes] [button_index 1-15] [state 0x01=pressed/0x00=released] [zeros...]
    pub fn read_keys(&self, timeout_ms: i32) -> Result<Option<Vec<bool>>, String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        
        let mut buf = [0u8; 512];
        
        match device.read_timeout(&mut buf, timeout_ms) {
            Ok(size) if size > 0 => {
                // Check for ACK header
                if size >= 11 && &buf[0..9] == &ACK_HEADER {
                    let button_index = buf[9] as usize;
                    let state = buf[10];
                    
                    // Button indices are 1-15, convert to 0-14
                    if button_index >= 1 && button_index <= NUM_KEYS {
                        log::debug!("Button {} {}", button_index, if state == BUTTON_PRESSED { "pressed" } else { "released" });
                        
                        // Return button index (0-based) and state
                        // For now, we'll return this as a single event
                        // A full implementation would track all button states
                        Ok(Some(vec![state == BUTTON_PRESSED; NUM_KEYS]))
                    } else {
                        log::warn!("Invalid button index: {}", button_index);
                        Ok(None)
                    }
                } else {
                    log::trace!("Unexpected HID data (size={})", size);
                    Ok(None)
                }
            }
            Ok(_) => Ok(None), // Timeout
            Err(e) => Err(format!("Read error: {}", e)),
        }
    }
    
    /// Parse a single button event from the device
    /// Returns (button_index_0_based, is_pressed)
    pub fn parse_button_event(&self, timeout_ms: i32) -> Result<Option<(usize, bool)>, String> {
        let device = self.device.as_ref().ok_or("Not connected")?;
        
        let mut buf = [0u8; 512];
        
        match device.read_timeout(&mut buf, timeout_ms) {
            Ok(size) if size > 0 => {
                // Check for ACK header
                if size >= 11 && &buf[0..9] == &ACK_HEADER {
                    let button_index = buf[9] as usize;
                    let state = buf[10];
                    
                    // Button indices are 1-15, convert to 0-14
                    if button_index >= 1 && button_index <= NUM_KEYS {
                        let zero_based_index = button_index - 1;
                        let is_pressed = state == BUTTON_PRESSED;
                        
                        log::debug!("Button {} (index {}) {}", 
                            button_index, zero_based_index,
                            if is_pressed { "pressed" } else { "released" });
                        
                        Ok(Some((zero_based_index, is_pressed)))
                    } else {
                        log::warn!("Invalid button index: {}", button_index);
                        Ok(None)
                    }
                } else {
                    log::trace!("Unexpected HID data (size={})", size);
                    Ok(None)
                }
            }
            Ok(_) => Ok(None), // Timeout
            Err(e) => Err(format!("Read error: {}", e)),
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
    pub fn new() -> Self {
        FifineManager {
            deck: Arc::new(Mutex::new(FifineDeck::new())),
        }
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

    pub fn test_read(&self, timeout_ms: i32) -> Result<Vec<u8>, String> {
        let deck = self.deck.lock().map_err(|_| "Lock error")?;
        deck.test_read(timeout_ms)
    }

    pub fn test_write(&self, data: Vec<u8>) -> Result<(), String> {
        let deck = self.deck.lock().map_err(|_| "Lock error")?;
        deck.test_write(&data)
    }
    
    pub fn send_ack(&self) -> Result<(), String> {
        let deck = self.deck.lock().map_err(|_| "Lock error")?;
        deck.send_ack()
    }
    
    pub fn monitor_continuous(&self, timeout_ms: i32, max_reads: usize) -> Result<Vec<Vec<u8>>, String> {
        let deck = self.deck.lock().map_err(|_| "Lock error")?;
        deck.start_monitoring(timeout_ms, max_reads, |data| {
            // Try to decode as ASCII
            let ascii: String = data[..data.len().min(20)]
                .iter()
                .map(|&b| if b >= 0x20 && b <= 0x7E { b as char } else { '.' })
                .collect();
            log::info!("Received {} bytes: {}", data.len(), ascii);
        })
    }
}
