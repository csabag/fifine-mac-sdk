# 🔬 Reverse Engineering Guide - Better Methods

You asked for better ways to reverse engineer the USB connection. Here are **much more effective** approaches than manual testing!

---

## 🎯 Best Methods (Ranked)

### 1. ⭐ HID Packet Logger (BEST - Use This!)

**What it does:** Continuously monitors and logs ALL USB HID traffic from your Fifine device.

**Advantages:**
- ✅ Captures everything in real-time
- ✅ Beautiful color-coded output
- ✅ Saves to log file
- ✅ Shows ASCII decoding
- ✅ Analyzes patterns automatically

**How to use:**

```bash
cd tools/hid-logger

# Build the logger
cargo build --release

# Run it (will continuously monitor)
cargo run --release

# In another terminal, use the Fifine app and press buttons
# Watch the logger capture everything!
```

**What you'll see:**
```
[14:23:45.123] IF0 ◀ READ 64 bytes
  0000  41 43 4b 00 00 4f 4b 00  00 05 01 00 00 00 00 00  |ACK..OK.........|
  0010  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  ...
  ASCII: ACK..OK.........
  🤝 Handshake ACK detected
  ✓ Contains 'OK' marker

[14:23:46.456] IF0 ◀ READ 32 bytes
  0000  02 01 00 01 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  ...
  📍 Non-zero bytes at positions: [0, 1, 3]
```

**Workflow:**
1. Start the logger
2. Launch Fifine app
3. Press buttons / change settings
4. Logger captures EVERYTHING
5. Analyze the log file

---

### 2. 🔍 Monitor Fifine App System Calls

**What it does:** Watches what the official Fifine app is doing at the system level.

**How to use:**

```bash
# Make the script executable
chmod +x tools/monitor-fifine-app.sh

# Run it
sudo ./tools/monitor-fifine-app.sh
```

**Or manually:**

```bash
# Find the Fifine app process
pgrep -il fifine

# Monitor its system calls
sudo dtruss -p [PID] 2>&1 | grep -E '(read|write|ioctl|send|recv)'

# Monitor file/device operations
sudo fs_usage -w -f filesys -p [PID] | grep -i hid
```

**What you'll see:**
- Every read/write to the USB device
- All data sent/received
- Timing information

---

### 3. 🔎 Analyze Fifine App Binary

**What it does:** Extracts protocol information directly from the app.

#### A. Search for Strings

```bash
# Find the Fifine app
FIFINE_APP="/Applications/Fifine.app/Contents/MacOS/Fifine"

# Or wherever it's installed - find it with:
find /Applications -name "*[Ff]ifine*" -type f 2>/dev/null

# Extract all strings
strings "$FIFINE_APP" > fifine-strings.txt

# Look for interesting patterns
grep -i "button\|key\|press\|image\|lcd\|display" fifine-strings.txt
grep -E "0x[0-9a-f]{2}" fifine-strings.txt  # Hex values
grep -E "ACK|OK|CMD|SET|GET" fifine-strings.txt  # Commands
```

#### B. Check for Protocol Documentation

```bash
# Look for embedded resources/config files
cd /Applications/Fifine.app/Contents/
find . -type f -name "*.json" -o -name "*.xml" -o -name "*.plist" -o -name "*.conf"

# Read any plists
plutil -p Info.plist
```

#### C. Disassemble (Advanced)

```bash
# If you have Hopper or IDA Pro
# Open the Fifine app binary and search for HID-related functions

# Or use lldb to inspect at runtime
lldb "$FIFINE_APP"
```

---

### 4. 📦 Wireshark USB Capture (Complex but Comprehensive)

**What it does:** Captures ALL USB traffic system-wide.

**Setup (macOS - requires system modifications):**

```bash
# Install Wireshark
brew install wireshark

# Enable USB capture (requires reboot)
# Follow: https://wiki.wireshark.org/CaptureSetup/USB

# After setup:
# 1. Open Wireshark
# 2. Select USB interface
# 3. Filter: usb.idVendor == 0x3142
# 4. Start capture
# 5. Use Fifine app
# 6. Stop and analyze
```

**Pros:**
- ✅ Captures EVERYTHING
- ✅ Can see multiple devices
- ✅ Professional protocol analysis tools

**Cons:**
- ❌ Complex setup on modern macOS
- ❌ Requires kernel extensions
- ❌ May need SIP disabled
- ❌ Overkill for this use case

---

### 5. 🔧 Create a HID Proxy (Advanced)

Write a program that sits between the Fifine app and device:

```rust
// Pseudo-code concept
struct HIDProxy {
    real_device: HidDevice,
    virtual_device: VirtualHID,
}

impl HIDProxy {
    fn forward_read(&self) -> Vec<u8> {
        let data = self.real_device.read();
        log!("READ: {:02x?}", data);  // Log everything
        data
    }
    
    fn forward_write(&self, data: &[u8]) {
        log!("WRITE: {:02x?}", data);  // Log everything
        self.real_device.write(data);
    }
}
```

**This is complex** - the HID logger (Method 1) is simpler and works just as well.

---

## 🚀 Recommended Workflow

### **Use the HID Logger** (simplest & most effective)

```bash
# Terminal 1: Start the logger
cd tools/hid-logger
cargo run --release

# Terminal 2: Use the device
# 1. Launch Fifine app
# 2. Press buttons
# 3. Change settings
# 4. Update button images

# Terminal 1 will show EVERYTHING
```

**You'll capture:**
- Initial handshake
- Button press events
- Image update commands
- Brightness/settings changes
- Everything else!

---

## 📊 What to Look For in Logs

### Pattern Recognition

**Button Presses:**
```
Look for messages that:
- Appear when you press buttons
- Change based on which button
- Might have press/release pairs
- Contain button index/number
```

**Image Updates:**
```
Look for:
- Large data transfers (images are big)
- JPEG headers (FF D8 FF ...)
- Chunked/sequential messages
- Commands before data transfer
```

**Settings/Commands:**
```
Look for:
- Short messages with specific patterns
- Messages sent before visible changes
- ACK/response patterns
```

---

## 💡 Analysis Tips

### 1. Create Test Scenarios

**Scenario A: Single Button Press**
```
1. Start logger
2. Clear screen/reset
3. Press ONE button
4. Note EXACTLY what messages appear
5. Repeat for each button
```

**Scenario B: Image Update**
```
1. Start logger
2. Change ONE button's icon in Fifine app
3. Capture all messages
4. Analyze the protocol
```

**Scenario C: Brightness Change**
```
1. Start logger
2. Change brightness
3. Look for short command messages
```

### 2. Compare Differences

```bash
# Save logs for different actions
cargo run > log-button1-press.txt
cargo run > log-button2-press.txt

# Compare
diff log-button1-press.txt log-button2-press.txt
```

### 3. Look for Patterns

- **Consistent headers** (first few bytes)
- **Command bytes** (specific values for different actions)
- **Data length indicators**
- **Checksums** (last byte(s))
- **Sequence numbers**

---

## 🎯 Expected Results

After running the HID logger while using the Fifine app, you should see:

**At startup:**
```
Handshake/initialization sequence
```

**When pressing button 1:**
```
Message with button index = 1
```

**When pressing button 2:**
```
Message with button index = 2
```

**When updating an image:**
```
Multiple messages containing JPEG data
Probably chunked into smaller packets
```

---

## 📝 Next Steps

1. **Run the HID logger:**
   ```bash
   cd tools/hid-logger
   cargo run --release
   ```

2. **Interact with your device** via the Fifine app

3. **Analyze the captured data:**
   - Look for button press patterns
   - Find image update sequences
   - Identify command structures

4. **Share the logs** - I can help decode the protocol!

---

## 🛠️ Quick Commands

```bash
# Build and run HID logger
cd tools/hid-logger && cargo run --release

# Extract strings from Fifine app
strings /Applications/Fifine.app/Contents/MacOS/* > fifine-strings.txt

# Monitor Fifine app (requires sudo)
sudo dtruss -p $(pgrep -i fifine) 2>&1 | grep -E '(read|write|ioctl)'

# Alternative: Use fs_usage
sudo fs_usage -w -f filesys | grep -i fifine
```

---

## 🎉 Why This is Better

**Manual Testing (what we were doing):**
- ❌ Slow and tedious
- ❌ Easy to miss data
- ❌ Can't see what official app does
- ❌ Requires guessing

**HID Logger (recommended):**
- ✅ Captures everything automatically
- ✅ See exactly what official app sends
- ✅ Color-coded, easy to read
- ✅ Saved to file for analysis
- ✅ Real-time monitoring

**Result:** You'll understand the full protocol in minutes instead of hours! 🚀

---

## 🚀 Ready to Go!

```bash
cd stream-deck-tauri/tools/hid-logger
cargo run --release
```

Then use your Fifine app and watch the magic happen! ✨
