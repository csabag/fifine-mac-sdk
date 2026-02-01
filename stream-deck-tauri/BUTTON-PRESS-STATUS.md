# Button Press Status - Where We Are

## ✅ What Works

1. **HID Device Detection**
   - Successfully connect to Fifine D6 (VID: 0x3142, PID: 0x0007)
   - Can open the device exclusively
   - Can read/write HID data

2. **Initialization Handshake Discovery**
   - Device sends: `41 43 4b 00 00 4f 4b ...` ("ACK OK")
   - We can read this handshake
   - We can write responses back

3. **Communication Tools Built**
   - `button-capture-test` - monitors HID events
   - `smart-init` - tries different initialization sequences  
   - `fifine-init-test` - dedicated init testing
   - `hid-logger` - continuous monitoring with analysis

## ❌ What Doesn't Work Yet

### The Core Problem

**The device requires a specific initialization sequence** that only the Fifine app knows:

```
Device State Flow:
┌──────────────┐     Fifine App      ┌─────────────┐     Button Presses     ┌──────────────┐
│ Pre-Init     │ ──────────────────> │ Initialized │ ────────────────────>  │ Sending      │
│ (Silent)     │   Secret handshake  │ (Active)    │   Button event data   │ Button Data  │
└──────────────┘                     └─────────────┘                        └──────────────┘
       ↑                                                                           
       │                                                                           
       └──────── Device Reset / Disconnect ───────────────────────────────────────┘
```

**Current Status:**
- Our tools can connect in pre-init state
- Device sends ACK handshake repeatedly
- We can echo/respond to handshake
- **BUT** device stays in handshake loop - won't send button events
- When Fifine app connects, device becomes active
- **BUT** we can't connect while Fifine app is running (exclusive access)

### What We've Tried

1. ✗ Echo back the ACK handshake → Device stays in loop
2. ✗ Send various ACK responses → Device stays in loop  
3. ✗ Try to connect to alternative interfaces → Only one HID interface exists
4. ✗ Monitor while Fifine app runs → Exclusive access blocks us

## 🔍 What We Need

To capture button press data, we need ONE of these:

### Option A: Full Initialization Sequence
Reverse engineer what the Fifine app sends to fully initialize the device:
- What exact bytes does it write after receiving ACK?
- Is there a feature report or special command?
- What triggers the device to enter "active" mode?

### Option B: System-Level Capture
Capture USB/HID traffic while Fifine app runs:
- Wireshark USB capture (requires ChmodBPF + reboot on macOS)
- DTrace system call tracing (shows calls but not data)
- USB packet sniffing hardware

### Option C: Reverse Engineer libSDLibrary.dylib
Deep dive into the 29MB library file:
- Disassemble with Hopper/Ghidra/IDA
- Find HID write functions
- Extract initialization sequence
- Find button event parsing code

## 📊 What We Know About Button Events

From similar HID stream decks (Elgato):

**Likely Format:**
```
Button Press:   [report_id, event_type, button_index, state, ...]
                 0x??       0x??        0-14          0x01/0x00

Example (hypothetical):
  Button 5 pressed:  02 01 05 01 00 00 ...
  Button 5 released: 02 01 05 00 00 00 ...
```

**What we need to verify:**
- Report ID (first byte)
- Event type byte
- Button index encoding (0-14 or 1-15?)
- Press/release states
- Any additional data (timestamp, pressure, etc.)

## 🛠️ Tools We've Created

Located in `stream-deck-tauri/tools/`:

| Tool | Purpose | Status |
|------|---------|--------|
| `button-capture-test` | Simple button event capture | ✅ Works, needs initialized device |
| `button-capture-alt` | Try alternate HID interfaces | ⚠️  No alt interfaces found |
| `smart-init` | Try multiple init sequences | ⚠️  Can't trigger full init |
| `fifine-init-test` | Dedicated init testing | ⚠️  Device stays in handshake |
| `hid-logger` | Continuous monitoring + analysis | ✅ Works well for what it can see |

## 🎯 Next Steps (Recommended Order)

###  1. Complete Wireshark USB Capture Setup
```bash
# Install ChmodBPF (already started)
brew install --cask wireshark-chmodbpf

# Reboot (required for ChmodBPF)
sudo reboot

# After reboot:
# 1. Start Wireshark
# 2. Capture on USB
# 3. Filter for device: usb.idVendor == 0x3142
# 4. Start Fifine app
# 5. Press buttons
# 6. Analyze captured packets
```

### 2. DTrace System Call Monitoring
```bash
# Monitor what Fifine app writes
sudo dtrace -n 'syscall::write:entry /execname == "fifine Control Deck"/ {
    printf("%d bytes to fd %d\n", arg2, arg0);
    tracemem(copyin(arg1, arg2), arg2);
}'
```

### 3. Reverse Engineer libSDLibrary
```bash
# Extract and analyze the protocol library
cd "/Applications/fifine Control Deck.app/Contents/MacOS/"
otool -tV libSDLibrary.1.0.25.dylib > disassembly.txt

# Look for:
# - hid_write calls
# - Initialization sequences
# - Button event handlers
```

## 💭 Hypotheses

### Why Simple ACK Echo Doesn't Work

The device probably needs:
1. **Specific timing** - wait X ms before responding
2. **Additional commands** - send feature reports or config
3. **Negotiation** - multi-step handshake (we're only doing step 1)
4. **Mode setting** - put device in "PC mode" vs "standalone mode"

### Similar Device Patterns

Looking at other stream decks:
- Elgato: Requires brightness + reset commands before button events
- Stream Deck+: Needs LCD init before touch events
- Fifine: Likely needs similar "enable reporting" command

## 📝 Raw Data We've Captured

### Handshake Pattern
```
Device sends repeatedly:
  41 43 4b 00 00 4f 4b 00 00 [XX] [YY] 00 00 ...
  "A  C  K"    "O  K"       [varies]

Byte 9-10 cycle through:
  02 00
  03 01
  03 00
  05 01
  05 00
  
This is the device saying "I'm ready to initialize"
But we don't know the correct response.
```

## 🎓 Lessons Learned

1. **Not all HID devices are created equal** - some need vendor-specific init
2. **Exclusive access is a blocker** - can't monitor + use simultaneously
3. **System-level capture is necessary** for full protocol reverse engineering
4. **Documentation would be nice** - but Fifine doesn't publish their protocol

## 🚀 Path Forward

**Short term:** Complete Wireshark capture to get the real button event format

**Medium term:** Build initialization sequence into our Tauri app

**Long term:** Full Fifine protocol implementation for community use

---

**Status:** We can communicate with the device, but we're missing the "magic words" to fully initialize it. Wireshark USB capture is our best next step.
