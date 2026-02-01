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
- Button count: 15
- Layout: 3 rows × 5 columns
- Button IDs: 0x01 through 0x0f
- Image format: 100×100 JPEG, quality 85
- Color space: RGB, 3 components
- JPEG type: JFIF 1.01, baseline, precision 8

**Protocol Version: V2**
- Init sequence: DIS, LIG, QUCMD, LIG, CLE, BAT
- Button command: `CRT\0\0BAT\0\0[XX][YY][ButtonID]`
- Event format: `ACK\0\0OK\0\0[ButtonID][State]`
- Clear command: `CRT\0\0CLE\0\0[data]`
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

The `a1 01 00 01 00 00 00 02` command appears to be:
- **a1** - Query/Get command type
- **01** - Version/identification request
- Remaining bytes: parameters/padding

This suggests a standardized query/response protocol that could be used to:
- Detect device model automatically
- Query button count
- Query display capabilities
- Get firmware version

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
