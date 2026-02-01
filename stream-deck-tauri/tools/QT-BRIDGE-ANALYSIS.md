# 🔬 Qt Bridge Analysis - Finding the Protocol

## 🎯 The Architecture

You identified the correct architecture:

```
┌─────────────────────────────┐
│  JavaScript (Chromium/CEF)  │  ← UI Layer
│  - Button clicks            │
│  - Image updates            │
└──────────┬──────────────────┘
           │ CallBridge
           ↓
┌─────────────────────────────┐
│  Qt C++ Application         │  ← Protocol is HERE! 🎯
│  - HID communication        │
│  - USB protocol             │
│  - Device management        │
└──────────┬──────────────────┘
           │ HID/IOKit
           ↓
┌─────────────────────────────┐
│  Fifine Device (USB HID)    │
│  VID: 0x3142, PID: 0x0007   │
└─────────────────────────────┘
```

**Key insight:** The HID protocol is in the **Qt C++ binary**, not the JavaScript!

---

## 🔍 How to Extract the Protocol

### Method 1: Analyze the Binary

I created tools to extract information:

```bash
# Quick search
./tools/quick-protocol-search.sh

# Full analysis
./tools/analyze-fifine-app.sh
```

**What they do:**
- Extract all strings from the Qt executable
- Search for HID/USB related code
- Find hex patterns (commands)
- List button/image handling code
- Identify linked libraries

---

### Method 2: Dynamic Analysis (BEST!)

Since logs are empty, let's trace the **running app**:

#### A. Use dtrace to Monitor System Calls

```bash
# Find the Fifine app process
pgrep -l "fifine"

# Monitor its HID/USB operations
sudo dtrace -n 'syscall::write:entry /execname == "fifine Control Deck"/ { 
    printf("%d bytes to FD %d", arg2, arg0); 
    tracemem(arg1, arg2);
}'
```

#### B. Use dtruss (System Call Tracer)

```bash
# Get process ID
PID=$(pgrep -i "fifine control deck" | head -1)

# Trace all system calls
sudo dtruss -p $PID 2>&1 | grep -E "write\|read\|ioctl"
```

#### C. Monitor IOKit HID Calls

```bash
# Monitor IOHIDDevice operations
sudo dtrace -n '
    fbt::IOHIDDevice*::entry
    /execname == "fifine Control Deck"/
    {
        printf("%s -> %s\n", probefunc, probename);
    }
'
```

---

### Method 3: Runtime Hooking (Advanced)

Use **LLDB** to hook into the running app and intercept HID writes:

```bash
# Attach to running Fifine app
lldb -p $(pgrep -i "fifine control deck" | head -1)

# Set breakpoint on HID write functions
(lldb) br set -r ".*write.*"
(lldb) br set -r ".*HID.*"
(lldb) br set -n IOHIDDeviceSetReport

# Continue and watch
(lldb) c

# When breakpoint hits, examine data
(lldb) memory read $arg1
```

---

## 🚀 Recommended Approach

### Step 1: Static Analysis

```bash
# Run analysis scripts
./tools/analyze-fifine-app.sh

# Review results
cat fifine-analysis/hid-strings.txt
cat fifine-analysis/hex-patterns.txt
```

Look for:
- HID library name (which HID framework?)
- VID/PID references (0x3142, 0x0007)
- Command patterns
- Function names

### Step 2: Dynamic Tracing

**While Fifine app is running:**

```bash
# Terminal 1: Start monitoring
sudo dtruss -p $(pgrep "fifine" | head -1) 2>&1 | tee fifine-trace.log

# Terminal 2: Use the Fifine app
# - Press buttons
# - Change images
# - Adjust settings

# Terminal 1: See all USB/HID operations!
```

### Step 3: Combine with Our Logger

```bash
# Start Fifine app (it initializes device)
# Quit Fifine app quickly
# Run our logger immediately:
cd tools/fifine-init-test
cargo run --release

# Device might still be initialized!
# Press buttons → Capture data
```

---

## 💡 What to Look For in Analysis

### In Binary Strings:

```bash
# HID library being used
libhidapi
IOKit
IOHIDDevice
CoreUSB

# Device identifiers
0x3142
0x0007
"Fifine"
"Amploigame"

# Command patterns
0x02, 0x01  # Button event?
0x02, 0x07  # Image update?
0x03, 0x08  # Settings?
0x41, 0x43, 0x4b  # ACK handshake

# Function names
HIDWrite
HIDRead
SendReport
SetReport
GetReport
```

### In Dynamic Traces:

```bash
# HID writes (commands to device)
write(fd, [0x02, 0x07, ...], 1024)  # Image data?
write(fd, [0x03, 0x08, 0x64], 32)   # Brightness?

# HID reads (data from device)
read(fd, buffer, 512)  # Button events?
```

---

## 🎯 Alternative: Reverse Engineer Qt Plugins

The app might use Qt plugins for HID:

```bash
# Find Qt plugins
find "/Applications/fifine Control Deck.app" -name "*.dylib" -o -name "*.so"

# Check for HID plugin
find "/Applications/fifine Control Deck.app" -name "*hid*" -o -name "*usb*"

# If found, analyze it
strings /path/to/hid-plugin.dylib
```

---

## 🔬 Example: Find Write Commands

```bash
# Extract binary
APP="/Applications/fifine Control Deck.app/Contents/MacOS/fifine Control Deck"

# Look for sequences that look like HID commands
strings "$APP" | grep -E "^.{0,5}(\x02|\x03|\x41)" | xxd -r -p | xxd

# Or search for hex arrays in code
strings "$APP" | grep -E "\{.*0x.*,.*0x.*\}"
```

---

## 📊 Summary of Approaches

| Method | Difficulty | Information Gained |
|--------|-----------|-------------------|
| **Binary string analysis** | Easy | Function names, constants, patterns |
| **dtruss/dtrace** | Medium | **Real HID commands!** ⭐ |
| **LLDB hooking** | Hard | Complete protocol + data |
| **Disassembly** | Very Hard | Full source reconstruction |

**Recommendation:** Start with **dtruss** while using the Fifine app!

---

## 🚀 Try This Now

**Quick test (5 minutes):**

```bash
# Terminal 1: Start tracing
sudo dtruss -p $(pgrep "fifine" | head -1) 2>&1 | grep -E "write\|read" | tee trace.log

# Terminal 2: Use Fifine app
# - Press button 1
# - Wait 2 seconds
# - Press button 2
# - Wait 2 seconds
# - Press button 3

# Terminal 1: Stop tracing (Ctrl+C)
# Review trace.log → Should show HID writes!
```

---

## 💡 Expected Results

If successful, you'll see something like:

```
write(0x5, "\x02\x01\x00\x01\x00\x00...", 32) = 32
read(0x5, "\x02\x01\x00\x01\x00\x00...", 512) = 32
write(0x5, "\x02\x07\x00\x01...[JPEG]...", 1024) = 1024
```

This gives us the **exact protocol**! 🎯

---

Want to start with the static analysis or jump straight to dynamic tracing? 🔬
