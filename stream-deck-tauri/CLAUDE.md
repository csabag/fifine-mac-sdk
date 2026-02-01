# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

A customizable virtual stream deck built with Tauri (Rust backend + React frontend) that can execute commands, open URLs, and control physical Fifine Amploigame D6 hardware. The project includes extensive reverse engineering work to integrate with the Fifine D6 stream deck hardware.

## Common Development Commands

### Development & Build

```bash
# Run in development mode (hot-reload enabled)
npm run tauri dev

# Build for production
npm run tauri build

# Frontend only (Vite dev server)
npm run dev

# Build frontend assets
npm run build
```

### Testing USB/HID Devices

```bash
# Run standalone Rust tools for testing (from tools/ directory)
cd tools

# Monitor button events on Usage 0x0002 endpoint
cargo run --bin monitor-usage2 --release

# Monitor control endpoint (Usage 0x0001)
cargo run --bin button-monitor --release

# Test dual endpoint initialization
cargo run --bin dual-endpoint-test --release

# Enumerate all HID devices
cargo run --bin enumerate-all-hid --release
```

### Utility Scripts

```bash
# Quick dev run
./run.sh

# Open built DMG (macOS)
./open-dmg.sh

# Show DMG contents (macOS)
./show-dmg.sh
```

## Architecture Overview

### Frontend (React + TypeScript)

- **src/App.tsx**: Main application with three modes:
  - Virtual Deck: 3x5 grid of programmable buttons
  - USB Detection: List and search for connected HID devices
  - Fifine Testing: Direct communication interface for hardware reverse engineering
- **src/UsbDetector.tsx**: USB device enumeration UI
- **src/FifineTester.tsx**: Fifine hardware testing interface

### Backend (Rust + Tauri)

- **src-tauri/src/main.rs**: Tauri commands and app entry point
  - Button configuration (save/load)
  - Command execution (`execute_command`)
  - URL launching (`open_url`)
  - USB device enumeration
  - Fifine hardware control (connect/disconnect/read/write/monitor)

- **src-tauri/src/fifine.rs**: Fifine Amploigame D6 hardware integration
  - Dual HID endpoint architecture
  - Device initialization and handshake
  - Button event parsing (ACK/OK protocol)
  - Image rendering for LCD buttons

- **src-tauri/src/usb_detect.rs**: Generic HID device enumeration

### Key Dependencies

- **Rust**: `hidapi` (USB/HID), `image` + `imageproc` (button graphics), `ab_glyph` (text rendering)
- **Frontend**: React 19, Tauri API v2
- **Build**: Vite (frontend bundler), Tauri CLI v2

## Fifine D6 Hardware Integration

### Device Specifications

- **Vendor ID**: 0x3142
- **Product ID**: 0x0007
- **15 buttons** with individual LCDs (72x72px estimated)
- **Dual HID endpoints**:
  - **Usage 0x0001**: Control/initialization endpoint
  - **Usage 0x0002**: Button event stream

### Protocol Details

**CRT Command Protocol** (ASCII-based):
The device uses clear-text ASCII commands with "CRT" prefix:
```
CRT CONNECT  → ACK OK    (initialization handshake)
CRT DIS                  (display/mode setting)
CRT LIG *                (lighting/brightness control)
CRT CLE                  (clear screen/buffer)
CRT BAT :                (battery status request)
CRT STP                  (stop stream/session)
```

**Button Event Format** (binary, but with ASCII ACK/OK header):
```
[41 43 4B 00 00 4F 4B 00 00 BUTTON_ID STATE 00 ...]
 "A  C  K"        "O  K"        ^        ^
                                |        └─ 0x01=pressed, 0x00=released
                                └─ Button ID (1-15)
```

**Initialization**: Send `CRT CONNECT` command and wait for `ACK OK` response. This must be done before any other operations.

### Current Status

- ✅ Protocol fully decoded (ASCII CRT commands)
- ✅ Initialization sequence complete (CRT CONNECT → ACK OK)
- ✅ Button press/release detection working
- ✅ Button event parsing complete
- ✅ Control commands implemented (display, light, clear, battery, stop)
- ⏳ Image/LCD update protocol (JPEG format confirmed, upload command unknown)

## Configuration & Data

Button configurations are stored in platform-specific locations:
- **macOS**: `~/Library/Application Support/stream-deck/deck_config.json`
- **Linux**: `~/.config/stream-deck/deck_config.json`
- **Windows**: `%APPDATA%/stream-deck/deck_config.json`

Format:
```json
{
  "buttons": [
    {
      "id": "btn-0",
      "label": "GitHub",
      "action_type": "url",
      "action": "https://github.com",
      "icon": "🐙",
      "color": "#6366f1"
    }
  ]
}
```

## State Management

- **FifineManager**: Managed via Tauri's state system (`Mutex<FifineManager>`)
  - Single device instance shared across all frontend calls
  - Handles connection lifecycle and HID device reference
  - Thread-safe access to hardware

## Development Notes

### Adding New Tauri Commands

1. Define command function with `#[tauri::command]` in `main.rs`
2. Add to `invoke_handler!` macro in `main()`
3. Call from frontend: `invoke("command_name", { args })`

### Testing Hardware Integration

The `tools/` directory contains standalone Rust programs for hardware reverse engineering:
- Build with: `cargo build --bin <name> --release`
- Located in: `tools/target/release/<name>`
- See BREAKTHROUGH-FINDINGS.md for protocol discoveries

### Security Considerations

- The app can execute arbitrary shell commands via `execute_command`
- Commands run with user permissions (no sandboxing)
- Config files should not be shared if they contain sensitive commands
- Never commit real device serial numbers or user-specific paths

### Modifying Grid Size

Change button count in `src/App.tsx`:
```typescript
const [gridSize] = useState({ rows: 3, cols: 5 });
```

## Related Documentation

Key files to read for context:
- **CRT-PROTOCOL-DISCOVERY.md**: Complete ASCII protocol specification (LATEST!)
- **BREAKTHROUGH-FINDINGS.md**: Original binary protocol discoveries
- **TESTING-GUIDE.md**: How to test hardware integration
- **BUTTON-EVENTS-DECODED.md**: Button protocol specification
- **HARDWARE-NOTES.md**: Physical device details
- **tools/**: Standalone test programs for protocol reverse engineering
  - **tools/crt-connect-test.rs**: Test CRT CONNECT handshake

## Build Output

Production builds are located at:
- **macOS**: `src-tauri/target/release/bundle/dmg/`
- **Linux**: `src-tauri/target/release/bundle/appimage/` or `deb/`
- **Windows**: `src-tauri/target/release/bundle/msi/`
