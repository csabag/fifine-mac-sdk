# 🎮 Virtual Stream Deck

A customizable virtual stream deck built with Tauri (Rust) and React. Create a grid of programmable buttons to execute commands, open URLs, and automate your workflow.

## Features

- **15 Customizable Buttons** (3x5 grid)
- **Command Execution** - Run shell commands at the click of a button
- **URL Launching** - Open websites in your default browser
- **Persistent Configuration** - Your button setup is saved automatically
- **Beautiful UI** - Modern, dark-themed interface
- **Cross-Platform** - Works on Windows, macOS, and Linux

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
