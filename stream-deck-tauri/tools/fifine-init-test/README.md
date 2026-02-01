# 🔬 Fifine Initialization Test

Tests device initialization and captures button press data.

## 🚀 Quick Start

```bash
cargo run --release
```

## 📊 What It Does

1. **Connects** to Fifine D6
2. **Waits** for handshake (ACK OK message)
3. **Sends** ACK response  
4. **Monitors** for button presses (30 seconds)
5. **Analyzes** captured data

## ⚡ Workflow

### If You Get Handshake Immediately:

```bash
cargo run --release

# Output:
# ✅ Connected to Fifine D6
# 📡 Waiting for handshake...
# ✅ Received handshake!
# 📤 Sending ACK response...
# 📡 Monitoring for button presses...
#
# → Press buttons on your device!
# → Data will appear!
```

### If No Handshake (Device Needs Init):

```bash
# Terminal 1
cargo run --release
# (waiting for handshake...)

# Terminal 2 (quickly!)
# 1. Start Fifine app
# 2. Wait 5 seconds
# 3. Quit Fifine app

# Terminal 1:
# → Should receive handshake
# → Sends ACK
# → Monitors for buttons
```

## 📋 Expected Output

### Successful Run:

```
🔬 Fifine Initialization Test
==============================

✅ Connected to Fifine D6

📡 Step 1: Waiting for handshake from device...
✅ Received handshake!
Handshake data:
   41 43 4b 00 00 4f 4b 00 00 05 01 ...
   ASCII: ACK..OK.........

📤 Step 2: Sending ACK response...

📤 Trying: Echo handshake...
   ✓ Sent 512 bytes

📤 Trying: Simple ACK...
   ✓ Sent 3 bytes

...

📡 Step 3: Monitoring for button presses...
   Press buttons on your Fifine device!

[Message #1] 22:47:15.123
Data:
   02 01 00 01 00 00 ...
   ASCII: ........
   🔍 Non-zero bytes:
      Position 0: 0x02 (2)
      Position 1: 0x01 (1)
      Position 3: 0x01 (1)
   🎯 Possible button event (header: 0x02)
```

### If No Handshake:

```
⚠️  No handshake received
   The device might need the Fifine app to initialize it first.

   Try this:
   1. Start Fifine app
   2. Wait 5 seconds
   3. Quit Fifine app
   4. Run this tool immediately
```

## 🎯 What to Look For

When you press buttons, messages should appear showing:
- **Hex data** - Raw bytes from device
- **ASCII** - Text representation
- **Non-zero bytes** - Likely button indices
- **Pattern** - Does byte 3 = button number?

## 💡 Tips

**Device not responding?**
- Start Fifine app to initialize
- Quit it quickly
- Run this tool within seconds

**Multiple interfaces?**
- Tool tries all interfaces
- Only one needs to work

**No button data?**
- Make sure you're pressing physical buttons
- Try different buttons
- Device might still need full init sequence

## 📊 Next Steps

After capturing button data, share:
1. Button count (how many total?)
2. Data for each button
3. Patterns you notice

Example:
```
Button 1: 02 01 00 01 00 00 ...
Button 2: 02 01 01 01 00 00 ...
Button 3: 02 01 02 01 00 00 ...
          ^^^^^^^^
          Pattern: byte 2 = button index?
```

## 🔧 Troubleshooting

**Build fails?**
```bash
# Make sure Rust is installed
rustup update
cargo clean
cargo build --release
```

**Can't open device?**
```bash
# Close other apps
killall Fifine

# Or try
sudo cargo run --release
```

**Still issues?**
See `../INITIALIZATION-GUIDE.md` for detailed help.

---

**Ready?** Run it and share the output! 🚀
