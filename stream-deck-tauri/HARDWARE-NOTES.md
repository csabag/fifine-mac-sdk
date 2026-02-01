# FIFINE D6 Hardware Notes

## Display Architecture

**Key Discovery:** The device has **ONE continuous screen**, not 15 individual LCDs.

This is similar to the original Elgato Stream Deck teardown by Adafruit (Lady Ada).

### Original Stream Deck (per Adafruit teardown):
- **Processor:** Atmel SAM9G45 (ARM926EJ-S based)
- **Display:** Single LCD panel divided into button zones
- **Method:** Composite image sent as one framebuffer

### FIFINE D6 (likely similar):
- **Processor:** Probably same or similar ARM-based MCU
- **Display:** Single LCD divided into 15 button zones (3x5 grid)
- **Implication:** Need to composite all button images into one frame

## Display Implementation Implications

### What This Means for Image Display:

**NOT like this (individual screens):**
```
┌────┐ ┌────┐ ┌────┐
│Img1│ │Img2│ │Img3│  ← 15 separate LCDs
└────┘ └────┘ └────┘
```

**Actually like this (one screen):**
```
┌──────────────────────┐
│ Img1 │ Img2 │ Img3  │
├──────┼──────┼───────┤
│ Img4 │ Img5 │ Img6  │  ← Single LCD
├──────┼──────┼───────┤
│ Img7 │ Img8 │ Img9  │
└──────────────────────┘
```

### How to Send Images:

1. **Create a full-screen framebuffer**
   - Calculate total dimensions (e.g., 720x480 for 15 buttons)
   - Each button zone is a portion of the screen

2. **Composite individual button images**
   - Position each 72x72 (or similar) button image in the grid
   - Render to the full framebuffer

3. **Send complete frame to device**
   - Likely via HID output reports on Usage 0x0001
   - May need to chunk large images (HID has packet size limits)
   - Similar to Stream Deck protocol (see python-elgato-streamdeck)

## USB Endpoint Roles (Updated Understanding)

### Usage 0x0001 (Control/Output):
- Device initialization/handshake
- Image data upload (likely)
- Brightness control (likely)
- Configuration commands

### Usage 0x0002 (Input):
- Button press/release events ONLY
- Read-only from our perspective
- Activated after init on 0x0001

## Exclusive Access Issue

**Problem:** Opening Usage 0x0001 locks out Usage 0x0002 (and vice versa)

**FIFINE app solution:** Unknown - either:
1. Uses them sequentially (init on 0x0001, release, then monitor 0x0002)
2. Uses separate processes/threads
3. Has special device mode we haven't discovered

**Our test:** `init-then-monitor` tries sequential access

## References

- **Adafruit Stream Deck Teardown:** [Link needed]
- **python-elgato-streamdeck:** Working Stream Deck library to reference
- **Stream Deck Protocol:** Image chunks via HID reports

## Next Steps for Image Display

Once we solve initialization:

1. **Study python-elgato-streamdeck image protocol**
   - How they chunk images
   - What HID report format they use
   - Header structure for image data

2. **Test with simple images**
   - Send solid color to all buttons
   - Verify display works
   - Test individual button updates

3. **Optimize performance**
   - Only update changed buttons
   - Efficient image compositing
   - Handle button animations

## Display Specs (To Be Determined)

Need to discover:
- [ ] Total screen resolution
- [ ] Individual button resolution
- [ ] Image format (RGB565? RGB888? JPEG?)
- [ ] Maximum image chunk size
- [ ] Frame rate capability

These will likely be in HID descriptor or discovered through testing.

---

**Status:** Hardware architecture understood. Focus on init sequence first, then images.
