# Quick Start Guide

Get up and running with the Fifine D6 SDK in 5 minutes!

## 1. Prerequisites

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Verify installation
rustc --version
cargo --version
```

## 2. Clone and Build

```bash
git clone https://github.com/yourusername/fifine-d6-sdk.git
cd fifine-d6-sdk
cargo build --release
```

## 3. Run Your First Example

**Plug in your Fifine D6 device**, then:

```bash
cargo run --release --example load_and_animate
```

You should see:
- All 15 buttons populate with images
- Button 15 (top-right) animating with a spinning cube
- Press any button to cycle colors!

## 4. Create Your Own Controller

Create a new file `my_controller.rs`:

```rust
use fifine_d6::FifineManager;

fn main() -> Result<(), String> {
    let manager = FifineManager::new()?;
    manager.connect()?;

    // Button 1: Play button
    let play_img = FifineManager::create_button_image(
        "PLAY",
        Some("▶"),
        "#32CD32"
    );
    manager.set_key_image(0, play_img)?;

    // Monitor presses
    loop {
        if let Some((btn, pressed)) = manager.parse_button_event(100)? {
            if btn == 0 && pressed {
                println!("Play pressed!");
                // Your action here
            }
        }
    }
}
```

Run it:
```bash
rustc my_controller.rs --edition 2021 -L target/release/deps
./my_controller
```

## 5. What's Next?

- Read the [full README](README.md) for detailed documentation
- Check out more [examples](examples/)
- Read [API documentation](docs/)
- Join the community!

## Common Issues

**"Device not found"**
- Check USB connection
- Verify device with: `system_profiler SPUSBDataType | grep -i fifine` (macOS)

**"Permission denied"**
- macOS: Grant input monitoring permission in System Settings
- Linux: Add udev rules (see docs/LINUX-SETUP.md)

**Need help?**
- Open an issue on GitHub
- Check existing issues for solutions

---

**Happy building!** 🚀
