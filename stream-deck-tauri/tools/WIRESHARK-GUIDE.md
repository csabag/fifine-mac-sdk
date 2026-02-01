# Wireshark USB Capture Guide - FIFINE D6

## Goal
Capture the exact USB traffic when the FIFINE Control Deck app initializes the device, so we can replicate the initialization sequence in our code.

## Prerequisites

1. **Wireshark installed:**
   ```bash
   brew install wireshark
   ```

2. **ChmodBPF installed** (for USB capture on macOS):
   ```bash
   brew install --cask wireshark-chmodbpf
   ```
   
   After install, **reboot** is required for USB capture to work.

3. **Close FIFINE app** before starting

## Step-by-Step Capture Process

### 1. Start Wireshark
```bash
sudo wireshark
```

### 2. Select USB Interface
- In Wireshark, look for "USB" or "usbmon" interface
- Double-click to start capture on USB
- If you don't see USB, you may need to reboot after installing wireshark-chmodbpf

### 3. Apply Filter
In the filter bar at the top, enter:
```
usb.idVendor == 0x3142
```
This will show only FIFINE D6 traffic.

### 4. Start Capture
- Click the blue shark fin icon (or press Cmd+E)
- Capture should start

### 5. Launch FIFINE App
```bash
open -a "fifine Control Deck"
```
- Wait for app to fully load (5-10 seconds)
- You should see packets appearing in Wireshark

### 6. Interact with Device
- Press a few buttons on the device
- This will help us see both init AND button event packets

### 7. Stop Capture
- After ~15 seconds, click the red square to stop capture
- Save the capture: File → Save As → `fifine-init-capture.pcapng`

## Analyzing the Capture

### What to Look For:

1. **URB_INTERRUPT Out** packets (host → device)
   - These are writes from the FIFINE app to the device
   - Look at the **Leftover Capture Data** field
   - This contains the actual bytes sent

2. **URB_INTERRUPT In** packets (device → host)
   - These are reads (button events, handshakes)
   - Also check Leftover Capture Data

3. **First few packets after app launch**
   - These are likely the initialization sequence
   - Note the exact byte sequences

### Example of What You'll See:

```
Frame 1: URB_INTERRUPT Out
  Leftover Capture Data: 41 43 4b 00 00 4f 4b 00 ...
  
Frame 2: URB_INTERRUPT In
  Leftover Capture Data: 41 43 4b 00 00 4f 4b 00 ...
  
Frame 3: URB_INTERRUPT Out
  Leftover Capture Data: 01 00 00 00 ...
```

### Extract Initialization Sequence:

1. Find the first OUT packet after app launch
2. Note the hex bytes in "Leftover Capture Data"
3. Find any subsequent OUT packets before button events start
4. These are the initialization commands!

## Quick Export of Init Packets

In Wireshark:
1. Right-click on a packet → Follow → USB Stream
2. Change "Show data as" to "Hex Dump"
3. Copy the hex bytes
4. Save to a file

## Alternative: tshark (Command Line)

If you prefer command line:

```bash
# Start capture
sudo tshark -i USB -f "usb.idVendor == 0x3142" -w fifine-capture.pcapng

# In another terminal, launch FIFINE app
open -a "fifine Control Deck"

# Wait 15 seconds, press some buttons

# Stop tshark (Ctrl+C)

# Read capture
tshark -r fifine-capture.pcapng -V
```

## Troubleshooting

### "No USB interface available"
- **Solution:** Install wireshark-chmodbpf and **reboot**
- Check: `ls -la /dev/bpf*` should show devices

### "Permission denied"
- **Solution:** Run with sudo: `sudo wireshark`

### "Too many packets"
- **Solution:** Apply the vendor ID filter before starting capture
- Or capture first, then filter afterwards

### Can't find initialization packets
- **Solution:** Look for packets in the first 5 seconds after app launch
- Look for URB_INTERRUPT Out (direction: host to device)

## What We're Looking For

The **magic bytes** that the FIFINE app sends to activate the device.

Example of what we might find:
```
Packet 1: 41 43 4b 00 00 4f 4b 00 00 01 00  ← ACK response
Packet 2: 03 0b 00 00 00 00 00 00           ← Unknown init command
Packet 3: 05 55 aa d1 01 32                 ← Brightness/config?
```

Once we have these, we can replicate them in our Rust code!

## Expected Result

After capturing and analyzing, we should be able to fill in:

```rust
// Initialization sequence discovered from Wireshark
const INIT_SEQUENCE: &[&[u8]] = &[
    &[0x41, 0x43, 0x4b, ...],  // First command
    &[0x03, 0x0b, ...],        // Second command
    // etc.
];
```

Then test if our code can initialize the device!

---

**Ready to capture?** Follow the steps above and share the interesting packets!
