# 🎮 Virtual Stream Deck

A customizable virtual stream deck built with Tauri (Rust) and React. Create a grid of programmable buttons to execute commands, open URLs, and automate your workflow.

## Features

- **15 Customizable Buttons** (3x5 grid)
- **Command Execution** - Run shell commands at the click of a button
- **URL Launching** - Open websites in your default browser
- **Persistent Configuration** - Your button setup is saved automatically
- **Beautiful UI** - Modern, dark-themed interface
- **Cross-Platform** - Works on Windows, macOS, and Linux
- **FIFINE D6 ready** - Includes tooling to push real button images + capture events (see “Hardware Support”)

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) (v18 or later)
- [Rust](https://rustup.rs/) (latest stable)

### Installation

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

## Usage

### Creating a Button

1. **Right-click** any empty slot in the grid
2. Fill in the configuration:
   - **Label**: The text displayed on the button
   - **Icon**: An emoji to display (e.g., 🎵, 🚀, 💻)
   - **Color**: Choose your button color
   - **Action Type**: Select "Command" or "URL"
   - **Action**: Enter the command or URL

### Example Buttons

**Open Website**
- Label: `GitHub`
- Icon: `🐙`
- Action Type: `URL`
- Action: `https://github.com`

**Run Command (macOS/Linux)**
- Label: `Screenshot`
- Icon: `📸`
- Action Type: `Command`
- Action: `screencapture -i ~/Desktop/screenshot.png`

**Run Command (Windows)**
- Label: `Calculator`
- Icon: `🔢`
- Action Type: `Command`
- Action: `calc.exe`

**Volume Control (macOS)**
- Label: `Mute`
- Icon: `🔇`
- Action Type: `Command`
- Action: `osascript -e "set volume output muted true"`

**Open Application**
- Label: `VS Code`
- Icon: `💻`
- Action Type: `Command`
- Action: `code` (macOS/Linux) or `code.cmd` (Windows)

### Editing a Button

- **Right-click** an existing button to edit its configuration
- Click **Save** to update
- Click **Delete** to remove the button

### Using a Button

- **Left-click** a button to execute its action
- Command results are logged to the console (open DevTools with F12)

## Configuration

Button configurations are stored in:
- **macOS**: `~/Library/Application Support/stream-deck/deck_config.json`
- **Linux**: `~/.config/stream-deck/deck_config.json`
- **Windows**: `%APPDATA%/stream-deck/deck_config.json`

You can backup this file to save your button layouts.

## Development

### Project Structure

```
stream-deck-tauri/
├── src/                  # React frontend
│   ├── App.tsx          # Main app component
│   └── App.css          # Styles
├── src-tauri/           # Rust backend
│   └── src/
│       └── main.rs      # Tauri commands & logic
└── package.json
```

### Adding New Features

The Rust backend (`src-tauri/src/main.rs`) exposes these commands:
- `execute_command` - Run shell commands
- `open_url` - Open URLs in default browser
- `save_config` - Save button configuration
- `load_config` - Load button configuration

You can add more commands by:
1. Adding a function with `#[tauri::command]` in `main.rs`
2. Registering it in the `invoke_handler!` macro
3. Calling it from React using `invoke("command_name", { args })`

### Hardware Support (FIFINE D6)

The reverse-engineered protocol and helper utilities live under `tools/`:

- `tools/init-tester/src/bin/update-all-buttons.rs` – replays the CRT BAT/STP protocol and refreshes all 15 hardware buttons with 100×100 JPGs
- `tools/init-tester/src/bin/complete-working-test.rs` – full demo: init, paint, then monitor ACK…OK button events
- `tools/init-tester/src/bin/load_extracted_images.rs` – loads the captured assets, animates button 15, and logs button presses/releases (lower the `fps` constant if you need a longer event window)
- `tools/init-tester/src/bin/fifine-daemon.rs` – macOS-only Unix-socket daemon (`cargo run --release --bin fifine-daemon --manifest-path tools/init-tester/Cargo.toml`) that auto-runs the captured init sequence on first use, renders button 15 with a press-driven counter (increments every time you press it), and exposes a newline-delimited JSON API at `/tmp/fifine-d6.sock` (`{"type":"init"}`, `{"type":"set_button_image","button":7,"data":"<base64>"}`, `{"type":"subscribe_events"}`, `{"type":"shutdown"}`).
- `tools/extract-button-images.py` – pulls the OEM images straight out of `fifine-d6-static-buttons-usb-capture.pcapng`, saving them as `extracted-button-images/button_img_<row>_<col>.jpg` (upside down, as the firmware expects)

> ⚠️ **HID quirk:** macOS grants exclusive access per HID usage. You can’t keep usage `0x0001` (CRT/BAT image/upload channel) and usage `0x0002` (ACK button-event channel) open at the same time or `IOHIDDevice … exclusive access` errors occur. The working pattern—mirrored in `load_extracted_images.rs`—is to open usage `0x0001`, send a frame, close it, then open usage `0x0002` to drain events before the next frame deadline.

#### ⚠️ Button Mapping

The Fifine D6 has an **inverted button layout**:

```
Screen Positions (what you see):
┌────┬────┬────┬────┬────┐
│ 11 │ 12 │ 13 │ 14 │ 15 │  Row 1 (top)
├────┼────┼────┼────┼────┤
│  6 │  7 │  8 │  9 │ 10 │  Row 2 (middle)
├────┼────┼────┼────┼────┤
│  1 │  2 │  3 │  4 │  5 │  Row 3 (bottom)
└────┴────┴────┴────┴────┘
```

**All images must be rotated 180°** to appear right-side up!

See `BUTTON-MAPPING.md` for complete details and conversion functions.

#### Documentation

- `PROTOCOL-FINAL-WORKING.md` – Complete USB protocol specification
- `BUTTON-MAPPING.md` – Button-to-screen mapping and image orientation
- `ANIMATED-CUBE.md` – 3D animation API and usage guide
- `ANIMATION-SUMMARY.md` – Quick start guide for animations
- `SUCCESS-SUMMARY.md` – Current implementation status

## Security Note

This app can execute arbitrary commands on your system. Be careful when:
- Running commands from untrusted sources
- Sharing your configuration file
- Executing commands with elevated privileges

## License

MIT

## Credits

Built with:
- [Tauri](https://tauri.app/) - Rust + Web framework
- [React](https://react.dev/) - UI library
- [TypeScript](https://www.typescriptlang.org/) - Type safety
