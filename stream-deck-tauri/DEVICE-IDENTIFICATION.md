# FIFINE D6 - Device Identification Protocol

## Device Version Query

**Found in USB capture:**

### Request
```
Offset: 0x0020
Data: a1 01 00 01 00 00 00 02
```

### Response
```
Offset: 0x0020  
Data: 56 32 2e 44 36 2e 30 30 2e 30 30 32
ASCII: V2.D6.00.002
```

## Version String Format

**`V2.D6.00.002`** breaks down as:

- **`V2`** - Protocol version 2
- **`D6`** - Device model (FIFINE D6)
- **`00`** - Hardware revision
- **`002`** - Firmware version

## Device Specifications (FIFINE D6)

**Hardware:**
- Model: FIFINE D6 USB Control Deck
- VID/PID: 0x3142/0x0007
- USB Usage Page: 0xffa0
- Endpoints:
  - 0x0001 (control) - send commands/images
  - 0x0002 (events) - receive button presses

**Display:**
- Button count: 15 (3 × 5 grid)
- Button IDs: decimal 1–15 (0x01–0x0F on the wire)
- Image format: 100×100 JPEG, quality ~85 (upside down in storage)
- Color space: RGB, JFIF 1.01 baseline, 8-bit precision

**Protocol Version: V2**
- All HID writes padded to 512 bytes
- Init sequence: DIS → LIG → QUCMD → LIG → CLE
- Button command: `CRT\0\0BAT\0\0[SIZE_HI][SIZE_LO][ButtonID]` (size is big-endian JPEG length)
- Image transfer: 512-byte chunks, last chunk padded with zeros
- Commit command: `CRT\0\0STP\0\0` after every button; send HAN + DIS keepalives every 5 buttons
- Event format: `ACK\0\0OK\0\0[ButtonID][State]`
- Clear command: `CRT\0\0CLE\0\0[...]`
- Brightness: `CRT\0\0LIG\0\0[level]`

## Multi-Device Support

The FIFINE app likely queries device version on connect to determine:
- Number of buttons
- Image dimensions
- Protocol features
- Layout configuration

**Known variants (from plugin docs):**
- Image sizes: 72×72, 144×144 (other models)
- FIFINE D6: 100×100 (confirmed via USB capture)

## Query Command Analysis

The `a1 01 00 01 00 00 00 02` transaction is a HID **Get Feature Report** (bmRequestType 0xA1, bRequest 0x01) that returns the ASCII version string (`V2.D6.00.002`). Use it to detect the model, firmware, and select the proper profile before pushing images.

## Implementation Notes

For robust multi-device support, an app should:

1. **On device connect:**
   - Send version query (`a1 01...`)
   - Parse response to identify model
   - Load appropriate device profile

2. **Device profile should include:**
   - Button count and layout (rows × cols)
   - Image dimensions
   - BAT address mapping
   - Protocol variant (V1, V2, etc.)

3. **Graceful fallback:**
   - If version query fails, use USB VID/PID lookup
   - Default to standard protocol if unknown
