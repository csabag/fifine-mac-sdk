# Fifine Amploigame D6 SDK

**Rust library and tools for controlling the Fifine Amploigame D6 USB macro pad**

Fully reverse-engineered protocol with working examples for custom button controllers, animations, and event handling.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

---

## 🎯 What is this?

The Fifine Amploigame D6 is a 15-button USB macro pad with LCD displays on each button. This SDK provides:

- ✅ **Complete USB protocol implementation** in Rust
- ✅ **15 programmable buttons** with 100×100 JPEG displays
- ✅ **Button event monitoring** (press/release detection)
- ✅ **Animation support** (built-in 3D spinning cube example)
- ✅ **Cross-platform** (macOS tested, Linux/Windows compatible)
- ✅ **No vendor software required** - Direct USB HID communication

---

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs))
- Fifine Amploigame D6 device (VID:0x3142, PID:0x0007)

### Run the Demo

```bash
cd examples
cargo run --release --bin load_and_animate

# You'll see:
# - All 15 buttons populated with images
# - Button 15 (top-right) animating with a spinning 3D cube
# - Press any button to cycle cube colors (Green→Blue→Yellow→Red)
```

---

## 📦 Installation

### As a Library

Add to your `Cargo.toml`:

```toml
[dependencies]
fifine-d6 = { path = "../fifine-d6-sdk" }  # Or publish to crates.io
hidapi = "2.4"
image = "0.25"
```

### As a Standalone Tool

```bash
git clone https://github.com/yourusername/fifine-d6-sdk.git
cd fifine-d6-sdk/examples
cargo build --release
./target/release/load_and_animate
```

---

## 💡 Use Cases

### For Builders & Makers

**🎮 Custom Game Controllers**
- Macro buttons for MMOs, FPS games
- Quick-cast abilities, item shortcuts
- Build orders, combos

**🎵 Audio/Music Production**
- DAW transport controls (play, stop, record)
- Plugin parameter toggles
- Sample triggers, loop controls

**🎨 Creative Tools**
- Photoshop/Lightroom shortcuts
- Brush presets, color swatches
- Undo/redo, layer controls

**📺 Live Streaming**
- Scene switchers (OBS Studio)
- Mute/unmute, camera toggle
- Sound effects, alerts

**🏠 Home Automation**
- Smart light controls (Hue, LIFX)
- Thermostat adjustments
- Device toggles (fan, TV, etc.)

**👨‍💻 Developer Tools**
- CI/CD pipeline triggers
- Deploy buttons, test runners
- Git commands, database queries

**🚀 IoT & Hardware Projects**
- Serial command sender
- GPIO controller (via Raspberry Pi)
- Robot controls, motor triggers

---

## 📚 Examples Included

### 1. `load_and_animate.rs` (Recommended Starting Point)
**What it does:**
- Initializes the device
- Loads button images from `assets/`
- Animates button 15 with a 3D spinning cube
- Monitors button presses/releases

**Run it:**
```bash
cargo run --release --bin load_and_animate
```

### 2. `simple_controller.rs`
**What it does:**
- Minimal example - display static text on all buttons
- Shows basic button image generation

**Run it:**
```bash
cargo run --release --bin simple_controller
```

### 3. `button_event_logger.rs`
**What it does:**
- Logs all button press/release events to console
- Good for testing button mappings

**Run it:**
```bash
cargo run --release --bin button_event_logger
```

---

## 🔧 API Overview

### Basic Usage

```rust
use fifine_d6::{FifineManager, ButtonConfig};

fn main() -> Result<(), String> {
    // Initialize device
    let manager = FifineManager::new()?;
    manager.connect()?;

    // Create a button image (100×100 JPEG)
    let image = FifineManager::create_button_image(
        "Play",           // Main label
        Some("▶"),        // Sub-label (emoji)
        "#00FF00"         // Background color (hex)
    );

    // Update button 1 (bottom-left)
    manager.set_key_image(0, image)?;  // 0-indexed

    // Monitor button events
    loop {
        if let Some((button_index, is_pressed)) = manager.parse_button_event(100)? {
            println!("Button {} {}", button_index, if is_pressed { "pressed" } else { "released" });
            
            if button_index == 0 && is_pressed {
                println!("Play button pressed!");
                // Your action here
            }
        }
    }
}
```

### Animation Example

```rust
use fifine_d6::ButtonAnimator;

let mut animator = ButtonAnimator::new(15); // 15 FPS

loop {
    let frame = animator.next_frame(); // Returns JPEG bytes
    manager.set_key_image(14, frame)?; // Button 15 (0-indexed as 14)
    
    std::thread::sleep(Duration::from_millis(66)); // ~15 FPS
}
```

---

## 🗺️ Button Mapping

⚠️ **Important:** The device has an inverted layout!

```
Screen Positions (what you see):
┌────┬────┬────┬────┬────┐
│ 11 │ 12 │ 13 │ 14 │ 15 │  Row 1 (top)
├────┼────┼────┼────┼────┤
│  6 │  7 │  8 │  9 │ 10 │  Row 2 (middle)
├────┼────┼────┼────┼────┤
│  1 │  2 │  3 │  4 │  5 │  Row 3 (bottom)
└────┴────┴────┴────┴────┘

API indices (0-based):
┌────┬────┬────┬────┬────┐
│ 10 │ 11 │ 12 │ 13 │ 14 │  Row 1 (top)
├────┼────┼────┼────┼────┤
│  5 │  6 │  7 │  8 │  9 │  Row 2 (middle)
├────┼────┼────┼────┼────┤
│  0 │  1 │  2 │  3 │  4 │  Row 3 (bottom)
└────┴────┴────┴────┴────┘
```

**All images are automatically rotated 180°** by the SDK to appear right-side up.

See `docs/BUTTON-MAPPING.md` for details.

---

## 📖 Documentation

- **[PROTOCOL.md](docs/PROTOCOL.md)** - Complete USB protocol specification
- **[BUTTON-MAPPING.md](docs/BUTTON-MAPPING.md)** - Button layout and image orientation
- **[ANIMATION-GUIDE.md](docs/ANIMATION-GUIDE.md)** - Creating custom animations
- **[API.md](docs/API.md)** - Full API reference

---

## 🔨 Building Your Own Controller

### Step 1: Define Your Buttons

```rust
struct MyController {
    manager: FifineManager,
}

impl MyController {
    fn setup_buttons(&self) -> Result<(), String> {
        // Button 0 (bottom-left): Volume Up
        let img = FifineManager::create_button_image("VOL", Some("🔊"), "#1E90FF");
        self.manager.set_key_image(0, img)?;

        // Button 1: Volume Down
        let img = FifineManager::create_button_image("VOL", Some("🔉"), "#4169E1");
        self.manager.set_key_image(1, img)?;

        // Button 2: Mute
        let img = FifineManager::create_button_image("MUTE", Some("🔇"), "#DC143C");
        self.manager.set_key_image(2, img)?;

        Ok(())
    }
}
```

### Step 2: Handle Button Presses

```rust
fn event_loop(&self) -> Result<(), String> {
    loop {
        if let Some((btn, pressed)) = self.manager.parse_button_event(100)? {
            if !pressed { continue; } // Only handle press, not release

            match btn {
                0 => self.volume_up(),
                1 => self.volume_down(),
                2 => self.toggle_mute(),
                _ => {}
            }
        }
    }
}

fn volume_up(&self) {
    #[cfg(target_os = "macos")]
    std::process::Command::new("osascript")
        .args(["-e", "set volume output volume (output volume of (get volume settings) + 10)"])
        .spawn();
}
```

### Step 3: Add State & Feedback

```rust
struct ButtonState {
    muted: bool,
    volume: u8,
}

impl MyController {
    fn toggle_mute(&mut self) {
        self.state.muted = !self.state.muted;
        
        // Update button display
        let color = if self.state.muted { "#FF0000" } else { "#00FF00" };
        let img = FifineManager::create_button_image("MUTE", Some("🔇"), color);
        self.manager.set_key_image(2, img).ok();
        
        // Execute command
        self.execute_mute(self.state.muted);
    }
}
```

---

## ⚠️ Known Limitations

### macOS Exclusive Access

You **cannot** open both USB endpoints (control and events) simultaneously. The SDK handles this automatically by alternating:

```
1. Open control endpoint
2. Send button image
3. Close control endpoint
4. Open event endpoint
5. Read button events
6. Repeat
```

This means:
- Button events may have 10-50ms latency during image updates
- Rapid animation (>20 FPS) may miss button presses
- Recommended: 6-15 FPS for animations

**This is a hardware/OS limitation, not a bug in the SDK.**

---

## 🛠️ Troubleshooting

### "Device not found"
- Check USB connection
- Run `system_profiler SPUSBDataType | grep -A 10 Fifine` (macOS)
- Verify VID:0x3142, PID:0x0007

### "Permission denied"
- macOS: May need to grant input monitoring permission
- Linux: Add udev rule (see `docs/LINUX-SETUP.md`)
- Windows: Install WinUSB driver (see `docs/WINDOWS-SETUP.md`)

### "Corrupted button images"
- Ensure JPEGs are exactly 100×100 pixels
- Use quality 85 encoding
- The SDK handles rotation automatically

### Button presses not detected
- Increase `parse_button_event()` timeout (try 100-200ms)
- Reduce animation FPS to allow more event polling time
- Check button mapping (remember: inverted layout!)

---

## 🤝 Contributing

Contributions welcome! Areas we'd love help with:

- **Windows testing** - Protocol should work, needs verification
- **Linux support** - Add udev rules, test on various distros
- **More animations** - Bouncing balls, text scrolling, etc.
- **Higher-level abstractions** - Scene managers, button groups
- **Documentation** - Tutorials, more examples

See `CONTRIBUTING.md` for guidelines.

---

## 📜 License

MIT License - See `LICENSE` file

**TL;DR:** Use it for anything, commercial or personal, just include the license.

---

## 🙏 Acknowledgments

- Reverse-engineered through USB packet capture analysis
- No affiliation with Fifine
- Built for the maker/hacker community

---

## 📧 Contact

- **Issues:** [GitHub Issues](https://github.com/yourusername/fifine-d6-sdk/issues)
- **Discussions:** [GitHub Discussions](https://github.com/yourusername/fifine-d6-sdk/discussions)
- **Discord:** [Join our server](https://discord.gg/yourserver) (optional)

---

**Built with ❤️ by the community, for the community**

⭐ **Star this repo if you find it useful!** ⭐
