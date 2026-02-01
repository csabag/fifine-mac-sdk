# 🎛️ Fifine Device Testing Guide

## 🎉 Device Detected!

Your Fifine Amploigame D6 has been identified:

```
Vendor ID:  0x3142
Product ID: 0x0007
Serial:     988F0C213555
```

---

## 🚀 Start Testing

**Run the app:**
```bash
cd stream-deck-tauri
npm run tauri dev
```

Then:
1. Click the **"🎛️ Fifine Testing"** tab
2. Click **"🔌 Connect"**
3. Start testing!

---

## 🧪 Testing Workflow

### Step 1: Connect to Device

1. Make sure your Fifine D6 is plugged in
2. Click **"🔌 Connect"**
3. You should see **"🟢 Connected"** status

If connection fails, try:
- Unplug and replug the device
- Check that no other app is using it
- Try running with `sudo` (macOS may need permissions)

---

### Step 2: Test Button Presses

This is the **most important test**! We need to figure out what data the device sends when you press buttons.

**Instructions:**
1. Click **"📥 Test Read"**
2. **Immediately press a button on your Fifine device**
3. Look at the output data (in hexadecimal)

**Example output:**
```
📥 Read 20 bytes: 01 00 0f 00 00 00 00 00 01 00 00 00 00 00 00 00 ...
```

---

### Step 3: Document Button Data

**For each button on your device:**
1. Press the button
2. Run "Test Read"
3. Note which bytes changed

**Create a mapping like this:**

| Button | Position | Data Received (hex) |
|--------|----------|---------------------|
| Button 1 | Top-left | `01 00 0f 00 01 ...` |
| Button 2 | Top-center | `01 00 0f 00 02 ...` |
| Button 3 | Top-right | `01 00 0f 00 03 ...` |
| ... | ... | ... |

**Questions to answer:**
- How many buttons does your D6 have total?
- Which byte(s) change when you press different buttons?
- Is there a pattern (sequential numbers, bit masks, etc.)?

---

### Step 4: Test Write Commands

Once we understand the read protocol, we can try sending commands.

**Click "📤 Test Write"** to send a test command.

We'll experiment with different byte sequences to:
- Set brightness
- Update button images
- Reset device
- etc.

---

## 📊 What We're Looking For

### Button Press Protocol

**Similar to Elgato Stream Deck:**
```rust
// Example Elgato format:
[0x01, 0x00, 0x0F, 0x00, key1, key2, key3, ...]
//  ^     ^     ^     ^
//  |     |     |     └─ Reserved
//  |     |     └─ Number of keys (15 = 0x0F)
//  |     └─ Reserved
//  └─ Report ID
```

**For Fifine, we need to discover:**
- What's the report ID?
- How are button states encoded?
- How many buttons are there?
- Are buttons numbered 0-14 or 1-15?

---

### Image Update Protocol

**Similar to Elgato Stream Deck:**
```rust
// Images are sent as JPEG data in chunks
[0x02, 0x07, key_index, is_last, size_low, size_high, page_low, page_high, ...jpeg_data...]
```

**For Fifine, we need to discover:**
- What's the command byte for image updates?
- What's the LCD size per button? (72x72 like Elgato? Or different?)
- Is data chunked? If so, what's the chunk size?
- Does it use JPEG or a different format?

---

## 🔬 Reverse Engineering Tips

### Method 1: Official Software Analysis

If Fifine provides official software:
1. Install it
2. Configure some buttons
3. Use a USB packet sniffer (Wireshark + USBPcap)
4. Capture the traffic
5. Analyze what commands are sent

### Method 2: Trial and Error

Start with Elgato's protocol and modify:
```rust
// Try Elgato's brightness command with different values
[0x03, 0x08, brightness, 0, 0, 0, ...]

// Try Elgato's reset command
[0x03, 0x02, 0, 0, 0, ...]
```

### Method 3: Community Research

- Search GitHub for "fifine d6" or "fifine amploigame"
- Check if anyone has reverse-engineered it
- Look for similar devices (same chip, same manufacturer)

---

## 💡 Next Steps

Once we understand the protocol:

### 1. Implement Button Reading
```rust
pub fn read_keys(&self, timeout_ms: i32) -> Result<Option<Vec<bool>>, String> {
    // Parse the received bytes into button states
    // Return which buttons are pressed
}
```

### 2. Implement Image Setting
```rust
pub fn set_key_image(&self, key_index: usize, image_data: &[u8]) -> Result<(), String> {
    // Send JPEG image data to specific button
    // Handle chunking if needed
}
```

### 3. Connect to Virtual Deck
- Auto-detect if Fifine is connected
- Mirror virtual button configs to hardware
- Handle hardware button presses
- Sync everything in real-time!

---

## 📝 Share Your Findings

**Please document and share:**
1. **Number of buttons** on your D6
2. **Data format** when buttons are pressed
3. **LCD size** per button (if you can measure it)
4. **Any patterns** you notice in the data

**Format:**
```
Device: Fifine Amploigame D6
Buttons: [NUMBER]
LCD Size: [WIDTHxHEIGHT] pixels (measured/estimated)

Button Press Format:
[Hex data you captured]

Notes:
[Any observations]
```

This will help us complete the integration! 🎉

---

## 🐛 Troubleshooting

**"Failed to connect"**
- Try unplugging and replugging the device
- Make sure no other software is using it
- Check USB permissions (macOS may need approval)

**"Timeout - no data received"**
- This is normal if no buttons are pressed
- Try pressing a button RIGHT AFTER clicking "Test Read"
- The device might only send data when buttons change state

**"Read error"**
- Device might be disconnected
- Try clicking "Disconnect" then "Connect" again
- Check if the device shows up in USB Detection mode

---

## 🎯 Current Status

✅ **Completed:**
- Device identification (VID: 0x3142, PID: 0x0007)
- Basic HID connection
- Read/write testing framework
- UI for experimentation

⏳ **Next:**
- Discover button press protocol
- Discover image update protocol
- Implement full integration

🎉 **Goal:**
- Make virtual stream deck control physical hardware!
