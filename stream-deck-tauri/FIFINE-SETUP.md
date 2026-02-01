# 🎛️ Fifine Amploigame D6 Integration Guide

## Step 1: Detect Your Device

Your app now has USB device detection built in!

### Run the App

```bash
cd stream-deck-tauri
npm run tauri dev
```

### Find Your Device

1. **Make sure your Fifine Amploigame D6 is plugged in via USB**
2. Click the **"🔌 USB Detection"** tab
3. Click **"Scan All"** or search for "fifine"
4. Look for the **green highlighted device** - that's your stream deck!
5. **Note down these values:**
   - Vendor ID (e.g., `0x####`)
   - Product ID (e.g., `0x####`)

---

## Step 2: What We Know About Stream Decks

Based on the Elgato code, here's what we learned:

### Communication Method
- **Protocol:** USB HID (Human Interface Device)
- **Image Format:** JPEG
- **Button Layout:** Grid (rows × columns)
- **Icon Size:** 72x72 pixels (for Elgato)

### What We Need to Figure Out (for Fifine)
1. ✅ Vendor ID and Product ID (you'll get this from detection)
2. ❓ Number of buttons (how many does your D6 have?)
3. ❓ Icon/LCD size per button
4. ❓ HID protocol for:
   - Setting button images
   - Reading button presses
   - Setting brightness

---

## Step 3: Manual Testing (Optional)

Once you have the Vendor/Product IDs, we can try connecting:

### Test Connection

Create a test file `src-tauri/src/fifine_test.rs`:

```rust
use hidapi::HidApi;

pub fn test_fifine_connection(vendor_id: u16, product_id: u16) -> Result<(), String> {
    let api = HidApi::new().map_err(|e| format!("Failed to init HID: {}", e))?;
    
    match api.open(vendor_id, product_id) {
        Ok(device) => {
            println!("✅ Connected to Fifine device!");
            
            // Try to get device info
            if let Ok(manufacturer) = device.get_manufacturer_string() {
                println!("Manufacturer: {}", manufacturer);
            }
            if let Ok(product) = device.get_product_string() {
                println!("Product: {}", product);
            }
            
            Ok(())
        }
        Err(e) => {
            Err(format!("Failed to connect: {}", e))
        }
    }
}
```

---

## Step 4: Research Fifine Protocol

We need to reverse-engineer or find documentation for the Fifine protocol.

### Option A: Look for Existing Software

1. **Check if Fifine has official software**
   - Install it and see what it does
   - Monitor USB traffic (using tools like Wireshark with USBPcap)

2. **Search GitHub for:**
   - "fifine amploigame"
   - "fifine d6"
   - "fifine stream deck"

### Option B: Reverse Engineer

If you're comfortable, we can try to:

1. **Monitor USB traffic** while using Fifine's software
2. **Analyze the HID reports** sent to/from the device
3. **Figure out the protocol** for:
   - Button press events
   - Image updates
   - Brightness control

### Tools for USB Analysis (macOS)
```bash
# Install Wireshark with USB capture
brew install wireshark

# Or use `ioreg` to inspect USB devices
ioreg -p IOUSB -l -w 0
```

---

## Step 5: Implementation Plan

Once we know the protocol, here's what we'll build:

### 1. Create `src-tauri/src/fifine.rs`

```rust
use hidapi::{HidApi, HidDevice};

// Constants (to be discovered)
const VENDOR_ID: u16 = 0x????;  // Your device's vendor ID
const PRODUCT_ID: u16 = 0x????; // Your device's product ID
const NUM_KEYS: usize = ??;     // Number of buttons
const ICON_SIZE: u32 = ??;      // LCD size per button

pub struct FifineDeck {
    device: Option<HidDevice>,
}

impl FifineDeck {
    pub fn connect() -> Result<Self, String> {
        let api = HidApi::new().map_err(|e| format!("HID error: {}", e))?;
        let device = api.open(VENDOR_ID, PRODUCT_ID)
            .map_err(|e| format!("Failed to open device: {}", e))?;
        
        Ok(FifineDeck {
            device: Some(device),
        })
    }

    pub fn set_button_image(&self, button: usize, image: &[u8]) -> Result<(), String> {
        // TODO: Implement based on protocol discovery
        todo!()
    }

    pub fn read_buttons(&self) -> Result<Vec<bool>, String> {
        // TODO: Implement based on protocol discovery
        todo!()
    }
}
```

### 2. Integrate with Virtual Deck

Once the Fifine module works, we'll:
- Detect which mode to use (virtual vs hardware)
- Mirror virtual button configs to hardware
- Handle hardware button presses

---

## Next Steps

### Immediate Action Items

1. **Run the app and detect your device:**
   ```bash
   npm run tauri dev
   ```

2. **Document what you find:**
   - Vendor ID: `0x____`
   - Product ID: `0x____`
   - Device name: `_______`

3. **Share those IDs with me** and we'll continue!

### Optional Research

- Search for Fifine SDK or protocol documentation
- Check if there's existing open-source code
- Install Fifine's official software to test

---

## Useful Resources

- [HIDApi Documentation](https://github.com/libusb/hidapi)
- [Elgato Stream Deck Protocol](https://github.com/Lange/node-elgato-stream-deck/wiki/Protocol)
- [USB HID Usage Tables](https://usb.org/sites/default/files/hut1_5.pdf)

---

## Questions to Answer

1. **How many buttons does your Fifine D6 have?**
2. **What's the LCD screen size per button?**
3. **Does Fifine provide official software?** If yes, what's it called?
4. **Do you want to try USB traffic monitoring?** (advanced)

Once we have the Vendor/Product IDs and understand the protocol, we can make your virtual deck control the physical hardware! 🎉
