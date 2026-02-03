# FIFINE D6 - Complete Working Protocol ✅

**Date:** 2026-02-01  
**Status:** FULLY FUNCTIONAL  
**Tested:** ✅ All 15 buttons + event monitoring working

---

## 🎯 Key Discovery: The Critical Details

### What We Got Wrong Initially:
- ❌ Packet size: 40 bytes (malformed!)
- ❌ BAT format: `CRT\0\0BAT\0\0[ADDRESS_BYTES][BUTTON_ID]`
- ❌ Missing STP/HAN/DIS commands

### What Actually Works:
- ✅ **Packet size: 512 bytes** (zero-padded)
- ✅ **BAT format: `CRT\0\0BAT\0\0[SIZE_HI][SIZE_LO][BUTTON_ID]`**
- ✅ **STP after each button, HAN+DIS every 5 buttons**

---

## 📋 Complete Protocol Specification

### Device Info
- **VID/PID:** 0x3142 / 0x0007
- **Usage Page:** 0xffa0
- **Endpoints:**
  - `0x0001` - Control (send commands/images)
  - `0x0002` - Events (receive button presses)
- **Button Layout:** 3 rows × 5 columns = 15 buttons
- **Button IDs:** 1-15 (decimal, NOT 0x01-0x0F!)
- **Image Format:** 100×100 JPEG, quality 85

### ⚠️ Critical: Button-to-Screen Mapping

**The button IDs and screen positions are INVERTED!**

Button ID 1 appears at screen position **bottom-left**, not top-left!

```
Screen Layout (what you see):
┌────┬────┬────┬────┬────┐
│ 11 │ 12 │ 13 │ 14 │ 15 │  Row 1 (top)
├────┼────┼────┼────┼────┤
│  6 │  7 │  8 │  9 │ 10 │  Row 2 (middle)
├────┼────┼────┼────┼────┤
│  1 │  2 │  3 │  4 │  5 │  Row 3 (bottom)
└────┴────┴────┴────┴────┘
```

**Image Orientation:** All images must be rotated **180°** to appear right-side up!

```rust
use image::imageops;
img = imageops::rotate180(&img);
```

---

## 🚀 Initialization Sequence

Send these commands in order (all padded to 512 bytes):

```rust
const INIT_SEQUENCE: &[(&str, &[u8])] = &[
    ("DIS",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00]),
    ("LIG",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("QUCMD", &[0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44, 0x11, 0x11, 0x00, 0x11, 0x00, 0x11]),
    ("LIG",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00]),
    ("CLE",   &[0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00, 0x00, 0xff]),
];
```

**Commands explained:**
- `DIS` - Display initialization
- `LIG` - Set brightness (0x2a = 42 decimal)
- `QUCMD` - Quick command / configuration
- `CLE` - Clear screen

---

## 🖼️ Sending Button Images

### Step 1: Prepare BAT Header

```rust
fn send_button_image(device: &HidDevice, button_id: u8, jpeg_data: &[u8]) {
    let len = jpeg_data.len() as u16;
    let mut header = [0u8; 13];
    
    // "CRT\0\0BAT\0\0"
    header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
    
    // Image size (big-endian u16)
    header[10] = (len >> 8) as u8;    // High byte
    header[11] = (len & 0xff) as u8;  // Low byte
    
    // Button ID (1-15)
    header[12] = button_id;
    
    // Send padded to 512 bytes
    write_padded_512(device, &header);
    sleep(10ms);
}
```

### Step 2: Stream JPEG Data

```rust
// Send JPEG in 512-byte chunks (pad last chunk with zeros)
for chunk in jpeg_data.chunks(512) {
    let mut packet = [0u8; 512];
    packet[..chunk.len()].copy_from_slice(chunk);
    device.write(&packet);
    sleep(5ms);
}
```

### Step 3: Send STP Command

```rust
const STP_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x53, 0x54, 0x50, 0x00, 0x00];
write_padded_512(device, STP_COMMAND);
sleep(20ms);
```

### Step 4: Periodic HAN+DIS (every 5 buttons)

```rust
if (button_count % 5 == 0) {
    const HAN_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x48, 0x41, 0x4e, 0x00, 0x00];
    const DIS_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00];
    
    write_padded_512(device, HAN_COMMAND);
    write_padded_512(device, DIS_COMMAND);
    sleep(20ms);
}
```

---

## 📥 Receiving Button Events

### Open Event Endpoint

```rust
let event_device = api.device_list()
    .find(|dev| {
        dev.vendor_id() == FIFINE_VID 
        && dev.product_id() == FIFINE_PID
        && dev.usage_page() == USAGE_PAGE
        && dev.usage() == 0x0002  // Event endpoint
    })
    .unwrap()
    .open_device(&api)?;
```

### Read Events

```rust
loop {
    let mut buf = vec![0u8; 65];
    
    match event_device.read_timeout(&mut buf, 100) {
        Ok(n) if n >= 11 && &buf[0..7] == b"ACK\0\0OK" => {
            let button_id = buf[9];   // 1-15
            let state = buf[10];      // 0x01 = pressed, 0x00 = released
            
            if state == 0x01 {
                println!("Button {} pressed", button_id);
            } else {
                println!("Button {} released", button_id);
            }
        }
        _ => {}
    }
}
```

**Event Format:**
```
Offset  Value           Description
0-6     "ACK\0\0OK"     Event signature (7 bytes)
7-8     0x00 0x00       Padding
9       1-15            Button ID
10      0x01 / 0x00     State (pressed/released)
```

---

## 🔄 Complete Workflow

### Initial Setup
1. Open control endpoint (usage 0x0001)
2. Send init sequence (DIS, LIG, QUCMD, LIG, CLE)
3. For each button (1-15):
   - Send BAT header with image size
   - Stream JPEG data in 512-byte chunks
   - Send STP command
   - Every 5 buttons: send HAN + DIS
4. Close control endpoint

### Event Loop
1. Open event endpoint (usage 0x0002)
2. Loop forever:
   - Read with timeout (100ms recommended)
   - Parse ACK\0\0OK events
   - Handle button press/release
3. To update images:
   - Close event endpoint
   - Open control endpoint
   - Send updated images (BAT + JPEG + STP)
   - Close control endpoint
   - Reopen event endpoint

---

## 💡 Critical Details

### Packet Padding
**ALL packets MUST be exactly 512 bytes:**
```rust
fn write_padded_512(device: &HidDevice, payload: &[u8]) -> Result<()> {
    let mut packet = [0u8; 512];
    packet[..payload.len()].copy_from_slice(payload);
    device.write(&packet)?;
    Ok(())
}
```

### BAT Header Size Field
The two bytes after "BAT\0\0" are **image size**, not address bytes:
- `0x03 0xa8` = 936 bytes (typical small JPEG)
- `0x0f 0x91` = 3985 bytes (larger image)

**NOT** magical button coordinates!

### Command Timing
- 10ms after BAT header before JPEG data
- 5ms between JPEG chunks
- 20ms after STP/HAN/DIS commands
- 40ms between buttons (total with STP)

### Endpoint Exclusivity
Cannot open both endpoints simultaneously. Pattern:
- Control open → send images → close
- Event open → monitor → (to send images: close → control → close → event)

---

## 📊 Test Results

**Tested on:** macOS (Darwin 24.3.0, arm64)  
**Device:** FIFINE D6 USB Control Deck  
**Result:** ✅ ALL FEATURES WORKING

### What Works:
- ✅ All 15 buttons display images
- ✅ Button press events detected
- ✅ Button release events detected
- ✅ Image updates work correctly
- ✅ `tools/init-tester/src/bin/update-all-buttons.rs` refreshes the entire deck in one run
- ✅ `tools/extract-button-images.py` rips the OEM 100×100 JPGs (kept upside-down the way firmware expects)
- ✅ `tools/init-tester/src/bin/load_extracted_images.rs` replays those extracted images, animates button 15, and logs button presses/releases (lower the `fps` constant there if you need a bigger event window)
- ✅ No FIFINE app required
- ✅ No malformed packet warnings

### Performance:
- Image update: ~40ms per button
- Event latency: <10ms
- Stable continuous operation

---

## 🚀 Next Steps

### For Integration:
1. Create Rust library with protocol functions
2. Wrap in Tauri command handlers
3. Add your button action logic
4. Start from the captured assets in `extracted-button-images/button_img_<row>_<col>.jpg` (or reuse `update-all-buttons.rs` to push new ones)
5. Package and ship!

### Example Integration:
```rust
// In your Tauri app
#[tauri::command]
fn update_button(button_id: u8, image_path: String) -> Result<(), String> {
    let device = open_fifine_device()?;
    let jpeg = fs::read(image_path)?;
    send_button_image(&device, button_id, &jpeg)?;
    Ok(())
}

#[tauri::command]
fn start_monitoring() {
    thread::spawn(|| {
        let device = open_fifine_events()?;
        loop {
            if let Some(event) = read_button_event(&device) {
                // Emit to frontend
                app.emit("button-pressed", event)?;
            }
        }
    });
}
```

---

## 🎉 Success!

**We successfully reverse-engineered the complete FIFINE D6 protocol!**

- Started with USB captures
- Decoded command structure
- Fixed packet size issues
- Discovered correct BAT format
- Achieved full two-way communication

**Result:** A fully functional Stream Deck alternative without vendor lock-in!

---

**Working Test:** `stream-deck-tauri/tools/init-tester/target/release/complete-working-test`

**Key Files:**
- Protocol: `PROTOCOL-FINAL-WORKING.md` (this file)
- Working code: `tools/init-tester/src/bin/complete-working-test.rs`
- Reference: `tools/init-tester/src/bin/update-all-buttons.rs`
