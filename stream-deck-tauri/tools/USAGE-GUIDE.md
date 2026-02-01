# 🔧 Usage Guide - Solving "Device Already Open"

## ⚠️ The Problem

You got this error:
```
⚠️  Could not open interface: exclusive access and device already open
```

**This is normal!** HID devices can only be opened by **one application at a time**.

---

## ✅ Solution: Close Other Apps First

### Step-by-Step:

**1. Close ALL apps using the Fifine device:**
```bash
# Close your Tauri app (if running)
# Close the official Fifine app
# Close any other apps that might be using it
```

**2. Then run the HID logger:**
```bash
cd tools/hid-logger
cargo run --release
```

**3. It should connect successfully now!**

---

## 🎯 Two Different Workflows

### Workflow A: Monitor Fifine App (Recommended)

**Goal:** See what the official Fifine app sends to the device

**Problem:** Both apps can't open device simultaneously

**Solution:** Use system-level monitoring

```bash
# Close everything
# Run this instead:
sudo ./tools/packet-trace.sh

# In another terminal:
# Launch Fifine app
# Press buttons
# First terminal shows all traffic!
```

### Workflow B: Direct Device Access

**Goal:** Test our own commands

**Steps:**
1. **Close Fifine app** (important!)
2. **Close Tauri app** (if running)
3. Run HID logger:
   ```bash
   cd tools/hid-logger
   cargo run --release
   ```
4. Device will connect
5. Press buttons on the physical device
6. Logger captures everything!

---

## 🔍 Which Method to Use?

### Use HID Logger (Workflow B) When:
- ✅ You want to test button presses directly
- ✅ You want to send commands from the logger
- ✅ You're exploring basic protocol
- ✅ Fifine app is NOT needed

**Steps:**
```bash
# 1. Quit Fifine app
# 2. Quit Tauri app
# 3. Run logger
cd tools/hid-logger
cargo run --release

# 4. Press buttons on device
# Logger captures them!
```

### Use System Monitor (Workflow A) When:
- ✅ You want to see what Fifine app does
- ✅ You need to capture image updates
- ✅ You need to see settings changes
- ✅ Fifine app IS needed

**Steps:**
```bash
# 1. Close everything first
# 2. Run system monitor
sudo ./tools/packet-trace.sh

# 3. Launch Fifine app
# 4. Use it normally
# Monitor captures everything!
```

---

## 🚀 Recommended: Start with Direct Access

**This is simpler and gives you immediate results:**

```bash
# 1. Close EVERYTHING
killall Fifine  # or quit from menu
# Quit Tauri app if running

# 2. Run logger
cd tools/hid-logger
cargo run --release

# 3. You should see:
# ✅ Connected to Fifine D6: Interface 0
# 📡 Starting continuous monitoring...

# 4. Press buttons on your device
# Watch the data appear!
```

---

## 🐛 Troubleshooting

### "Could not open interface"

**Check what's using the device:**
```bash
# List all processes using USB devices
lsof | grep -i hid

# Or check specifically for Fifine
ps aux | grep -i fifine
```

**Kill any processes using it:**
```bash
# If you find the Fifine app running:
killall Fifine

# Or use Activity Monitor and quit it
```

### Still not working?

**Try unplugging and replugging:**
```bash
# 1. Unplug Fifine D6
# 2. Wait 5 seconds
# 3. Plug it back in
# 4. Run logger immediately
cd tools/hid-logger
cargo run --release
```

### Permission issues?

**Try with sudo:**
```bash
sudo cargo run --release
```

---

## 📊 What Happens When It Works

**Successful connection:**
```
🔍 Fifine Amploigame D6 HID Logger
==================================

📝 Logging to: fifine-hid-log-20260125-224150.txt

✅ Connected to Fifine D6: Interface 0
   Serial: 988F0C213555

📡 Starting continuous monitoring...
Press Ctrl+C to stop
```

**When you press a button:**
```
[22:42:15.123] IF0 ◀ READ 32 bytes
  0000  02 01 00 01 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  0010  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  📍 Non-zero bytes at positions: [0, 1, 3]
```

---

## 💡 Alternative: Test with Our Tauri App

If you want to test with our Tauri app instead:

```bash
# 1. Close Fifine app
# 2. Close HID logger
# 3. Run Tauri app
cd stream-deck-tauri
npm run tauri dev

# 4. Go to "🎛️ Fifine Testing" tab
# 5. Click "Connect"
# 6. Click "Monitor"
# 7. Press buttons
```

**But HID logger is better for analysis!**

---

## 🎯 Quick Decision Tree

```
Do you need to see what Fifine app does?
├─ YES → Use packet-trace.sh (sudo ./tools/packet-trace.sh)
└─ NO  → Use HID logger directly
          ├─ Close all apps using device
          ├─ Run: cd tools/hid-logger && cargo run --release
          └─ Press buttons on device
```

---

## 📝 Summary

**The Error:**
- Device already open by another app

**The Fix:**
- Close other apps first!

**Best Workflow:**
```bash
# Simple 3-step process:
1. killall Fifine  # Close Fifine app
2. cd tools/hid-logger && cargo run --release
3. Press buttons on device → See data!
```

---

## 🚀 Try It Now

```bash
# Close everything
killall Fifine
# Quit Tauri app if running

# Run logger
cd tools/hid-logger
cargo run --release

# Press button 1 on your device
# You should see data appear! 🎉
```

Then share what you see and we can decode the protocol! 🔬
