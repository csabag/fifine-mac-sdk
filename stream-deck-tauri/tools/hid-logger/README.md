# 🔍 Fifine HID Logger

Real-time USB HID packet monitor for reverse engineering the Fifine Amploigame D6 protocol.

## 🚀 Quick Start

```bash
# Build and run
cargo run --release

# The logger will:
# 1. Connect to your Fifine D6
# 2. Monitor ALL USB traffic
# 3. Display it in color-coded format
# 4. Save to a log file
```

Then in another window, use your Fifine app and press buttons!

---

## 📊 What You'll See

```
🔍 Fifine Amploigame D6 HID Logger
==================================

📝 Logging to: fifine-hid-log-20260125-143022.txt

✅ Connected to Fifine D6: Interface 0
   Manufacturer: Unknown
   Product: Unknown
   Serial: 988F0C213555

📡 Starting continuous monitoring...
Press Ctrl+C to stop

────────────────────────────────────────────────────────────────────────────

[14:30:25.123] IF0 ◀ READ 64 bytes
  0000  41 43 4b 00 00 4f 4b 00  00 05 01 00 00 00 00 00  |ACK..OK.........|
  0010  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  0020  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  0030  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  ASCII: ACK..OK.........
  🤝 Handshake ACK detected
  ✓ Contains 'OK' marker

[14:30:27.456] IF0 ◀ READ 32 bytes
  0000  02 01 05 01 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  0010  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  📍 Non-zero bytes at positions: [0, 1, 2, 3]
```

---

## 🎯 How to Use

### 1. Start the Logger

```bash
cargo run --release
```

### 2. Use Your Fifine Device

In another window:
1. Launch the official Fifine app
2. Press buttons
3. Change settings
4. Update images

### 3. Watch the Output

The logger will show:
- ⏰ **Timestamp** for each message
- 🔢 **Interface number**
- 📏 **Data length**
- 📊 **Hex dump** (16 bytes per line)
- 📝 **ASCII decoding** (for text data)
- 🤖 **Automatic pattern detection**

### 4. Analyze the Log

Check the saved log file:
```bash
cat fifine-hid-log-*.txt
```

---

## 🔬 Testing Scenarios

### Test 1: Button Presses

```bash
# Start logger
cargo run --release

# In Fifine app: Press button 1, then button 2, then button 3
# Compare the messages - what changes?
```

### Test 2: Image Updates

```bash
# Start logger
cargo run --release

# In Fifine app: Change one button's icon
# Look for large data transfers (JPEG)
```

### Test 3: Settings

```bash
# Start logger
cargo run --release

# In Fifine app: Change brightness
# Look for short command messages
```

---

## 📋 What We're Looking For

### Button Press Format
```
Expected pattern when pressing button 5:
[report_id] [event_type] [button_index] [state] [...]
    ??          ??            0x05          0x01   ...
                                            ^^^^
                                         Button 5
```

### Image Update Format
```
Expected for JPEG transfer:
[command] [button_index] [chunk_size] [data...]
   ??          ??            ????      [JPEG...]
```

### Common Patterns
- **Report ID**: First byte identifies message type
- **Button Index**: Which button (0-14? 1-15?)
- **State**: Pressed (1) or Released (0)?
- **Checksums**: Last byte validation?

---

## 💡 Tips

### Pattern Recognition

**Look for:**
1. **Repeated structures** - Same format across messages
2. **Changing bytes** - What changes when you press different buttons?
3. **Data size** - Button events are small, images are large
4. **ASCII text** - Commands might be text-based

### Comparing Messages

```bash
# Save multiple logs
cargo run > button1.log
cargo run > button2.log

# Compare
diff button1.log button2.log
```

### Focus on Non-Zero Bytes

The logger highlights non-zero byte positions:
```
📍 Non-zero bytes at positions: [0, 1, 3, 7]
```

These are usually the interesting ones!

---

## 🐛 Troubleshooting

**"No Fifine D6 devices found!"**
- Make sure device is plugged in
- Check: `VID: 0x3142, PID: 0x0007`
- Try unplugging/replugging

**No messages appearing**
- The device only sends data when things happen
- Try pressing buttons
- Make sure Fifine app is running

**Permission denied**
- May need to run with sudo on some systems
- `sudo cargo run --release`

---

## 📊 Output Format

### Color Coding

- 🔵 **Blue** - Direction indicators (◀ for read)
- 🟢 **Green** - Success/ACK messages
- 🟡 **Yellow** - ASCII text
- 🟣 **Magenta** - Analysis/patterns
- ⚪ **White** - Data values
- ⚫ **Gray** - Timestamps/metadata

### Hex Dump Format

```
  0000  41 43 4b 00 00 4f 4b 00  00 05 01 00 00 00 00 00  |ACK..OK.........|
  ^^^^  ^^^^^^^^^^^^^^^^^^^^^^^^  ^^^^^^^^^^^^^^^^^^^^^^^^  ^^^^^^^^^^^^^^^^
  Offset  Hex bytes (8+8)              More hex bytes         ASCII view
```

---

## 🎯 Expected Results

After capturing data, you should be able to:

1. **Map button indices**
   ```
   Button 1 → sends byte 0x01 at position X
   Button 2 → sends byte 0x02 at position X
   etc.
   ```

2. **Understand event format**
   ```
   [report] [event] [button] [state] ...
   ```

3. **Decode image protocol**
   ```
   [cmd] [button] [chunk_info] [JPEG_data]
   ```

---

## 📁 Log Files

Logs are saved as:
```
fifine-hid-log-YYYYMMDD-HHMMSS.txt
```

Example:
```
fifine-hid-log-20260125-143022.txt
```

Keep these logs! They're valuable for analysis.

---

## 🚀 Next Steps

1. **Run the logger** and interact with your device
2. **Analyze patterns** in button presses
3. **Share the logs** for protocol decoding
4. **Implement** the discovered protocol

---

## 📚 See Also

- `../../REVERSE-ENGINEERING.md` - Complete reverse engineering guide
- `../../PROTOCOL-DISCOVERY.md` - Protocol analysis documentation
- `../../FIFINE-STATUS.md` - Overall project status

---

**Happy logging!** 🎮🔬
