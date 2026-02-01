# 🚀 Quick Start

## Run the App (Development Mode)

```bash
cd stream-deck-tauri
npm run tauri dev
```

This will:
1. Build the React frontend
2. Compile the Rust backend
3. Launch the app in a window

The app will hot-reload when you make changes to the frontend code.

## First Time Using the App

1. **Right-click** any button slot to configure it
2. Try these starter buttons:

### Simple URL Button
- Label: `Google`
- Icon: `🔍`
- Action Type: `URL`
- Action: `https://google.com`

### Simple Command Button (macOS)
- Label: `Say Hello`
- Icon: `👋`
- Action Type: `Command`
- Action: `say "Hello World"`

### Simple Command Button (Linux)
- Label: `Notify`
- Icon: `🔔`
- Action Type: `Command`
- Action: `notify-send "Hello" "From Stream Deck"`

### Simple Command Button (Windows)
- Label: `Notepad`
- Icon: `📝`
- Action Type: `Command`
- Action: `notepad.exe`

## Building for Production

```bash
npm run tauri build
```

The compiled app will be in `src-tauri/target/release/bundle/`

## Tips

- **DevTools**: Press F12 to see console logs
- **Command Results**: Check the console to see command outputs
- **Multiple Actions**: Create separate buttons for each action
- **Backup Config**: Copy your config file (see README for location)

## Troubleshooting

**App won't start?**
- Make sure Rust is installed: `rustc --version`
- Make sure Node.js is installed: `node --version`
- Try `npm install` again

**Commands not working?**
- Check the console (F12) for error messages
- Test your command in a regular terminal first
- On macOS, some commands might need full paths (e.g., `/usr/bin/say`)

**Want more buttons?**
- Edit `src/App.tsx` and change `gridSize` to something like `{ rows: 4, cols: 6 }`
