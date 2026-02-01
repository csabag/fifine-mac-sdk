# Composite USB Device Findings

## Device Structure

The Fifine D6 is a **composite USB device** with multiple HID interfaces:

```
USB Device (VID: 0x3142, PID: 0x0007)
├─ HID Interface 0, Usage Page: 0xffa0
│  ├─ Usage 0x0001 (Endpoint 1 - Control/Handshake)
│  └─ Usage 0x0002 (Endpoint 2 - Unknown/Silent)
```

## Tested Endpoints

### Usage 0x0001 (Control Endpoint)
**Status:** Can connect and read
**Behavior:**
- Sends handshake messages: `41 43 4b 00 00 4f 4b ...` ("ACK OK")
- Handshake repeats in a loop
- **Does NOT send button events** even when buttons are pressed
- Requires proper initialization response to exit handshake loop

### Usage 0x0002 (Mystery Endpoint)  
**Status:** Can connect but no data
**Behavior:**
- Completely silent - no data received
- **Does NOT send button events** even when buttons are pressed
- Purpose unknown - might be for output (images/LEDs)?
- Might activate after initialization

## Test Results

### Test 1: Monitor Usage 0x0001
```
✅ Connected successfully
📡 Receiving handshakes
🔘 Pressed buttons → No events
```

### Test 2: Monitor Usage 0x0002
```
✅ Connected successfully  
📡 No data received
🔘 Pressed buttons → No events
```

### Test 3: Monitor Both (Attempted)
```
✅ Usage 0x0001 opens
❌ Usage 0x0002 fails (exclusive access)
```
Only one endpoint can be opened at a time due to exclusive access locking.

## Conclusion

**The device will not send button events from EITHER endpoint until properly initialized.**

Button presses are ignored in pre-initialized state:
- No data on Usage 0x0001 (only handshakes)
- No data on Usage 0x0002 (completely silent)

This is different from some HID devices that send events immediately. The Fifine requires a **specific initialization handshake** from the host before it will report button presses.

## Next Steps

Since we can't get button data without initialization, we need to:

1. **Capture initialization via Wireshark**
   - Reboot to activate ChmodBPF
   - Use Wireshark USB capture
   - Run Fifine app to see initialization
   - Extract the magic bytes

2. **Implement initialization in our code**
   - Add captured sequence to our tools
   - Device should then send button events
   - We can finally see button press data!

3. **Determine which endpoint sends buttons**
   - After initialization, monitor both
   - See which one reports button presses
   - Update our code accordingly

## Hypothesis

Based on the two endpoints, possible scenarios:

**Scenario A: Single Bidirectional Endpoint**
- Usage 0x0001 handles everything (in/out)
- After init: sends button events
- After init: receives commands (images, brightness, etc.)
- Usage 0x0002: unused or output-only

**Scenario B: Separate Input/Output**
- Usage 0x0001: Control (handshake, init, config)
- Usage 0x0002: Data (button events after init)
- Both required for full functionality

**Scenario C: Different Report Types**
- Usage 0x0001: Input reports (buttons)
- Usage 0x0002: Feature reports (config, images)
- Both using same physical HID interface

We'll know which one is correct after capturing the Fifine app's traffic!

---

**Bottom line:** We've confirmed the device structure. Button events require initialization. Wireshark capture is the definitive next step.
