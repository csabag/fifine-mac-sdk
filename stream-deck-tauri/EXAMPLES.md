# 🎯 Example Button Configurations

Here are some useful button configurations to get you started!

## Web & Social

### GitHub
- Label: `GitHub`
- Icon: `🐙`
- Color: `#333333`
- Action Type: `URL`
- Action: `https://github.com`

### Gmail
- Label: `Gmail`
- Icon: `📧`
- Color: `#ea4335`
- Action Type: `URL`
- Action: `https://mail.google.com`

### Calendar
- Label: `Calendar`
- Icon: `📅`
- Color: `#4285f4`
- Action Type: `URL`
- Action: `https://calendar.google.com`

## Media Controls (macOS)

### Play/Pause
- Label: `Play/Pause`
- Icon: `⏯️`
- Color: `#1db954`
- Action Type: `Command`
- Action: `osascript -e 'tell application "Music" to playpause'`

### Volume Up
- Label: `Vol +`
- Icon: `🔊`
- Color: `#3b82f6`
- Action Type: `Command`
- Action: `osascript -e "set volume output volume ((output volume of (get volume settings)) + 10)"`

### Volume Down
- Label: `Vol -`
- Icon: `🔉`
- Color: `#3b82f6`
- Action Type: `Command`
- Action: `osascript -e "set volume output volume ((output volume of (get volume settings)) - 10)"`

### Mute
- Label: `Mute`
- Icon: `🔇`
- Color: `#ef4444`
- Action Type: `Command`
- Action: `osascript -e "set volume output muted true"`

## Productivity

### Screenshot (macOS)
- Label: `Screenshot`
- Icon: `📸`
- Color: `#8b5cf6`
- Action Type: `Command`
- Action: `screencapture -i ~/Desktop/screenshot-$(date +%Y%m%d-%H%M%S).png`

### Open Terminal (macOS)
- Label: `Terminal`
- Icon: `💻`
- Color: `#000000`
- Action Type: `Command`
- Action: `open -a Terminal`

### Open VS Code
- Label: `VS Code`
- Icon: `📝`
- Color: `#007acc`
- Action Type: `Command`
- Action: `code`

### Lock Screen (macOS)
- Label: `Lock`
- Icon: `🔒`
- Color: `#dc2626`
- Action Type: `Command`
- Action: `pmset displaysleepnow`

## System (macOS)

### Empty Trash
- Label: `Empty Trash`
- Icon: `🗑️`
- Color: `#f59e0b`
- Action Type: `Command`
- Action: `osascript -e 'tell application "Finder" to empty trash'`

### Show Hidden Files
- Label: `Show Hidden`
- Icon: `👁️`
- Color: `#6366f1`
- Action Type: `Command`
- Action: `defaults write com.apple.finder AppleShowAllFiles TRUE && killall Finder`

### Hide Hidden Files
- Label: `Hide Hidden`
- Icon: `🙈`
- Color: `#6366f1`
- Action Type: `Command`
- Action: `defaults write com.apple.finder AppleShowAllFiles FALSE && killall Finder`

### System Info
- Label: `System`
- Icon: `ℹ️`
- Color: `#10b981`
- Action Type: `Command`
- Action: `system_profiler SPSoftwareDataType SPHardwareDataType | head -20`

## Development

### Git Status
- Label: `Git Status`
- Icon: `📊`
- Color: `#f97316`
- Action Type: `Command`
- Action: `cd ~/Projects && git status` *(adjust path)*

### Kill Port 3000
- Label: `Kill :3000`
- Icon: `🔪`
- Color: `#dc2626`
- Action Type: `Command`
- Action: `lsof -ti:3000 | xargs kill -9`

### Docker PS
- Label: `Docker PS`
- Icon: `🐳`
- Color: `#0db7ed`
- Action Type: `Command`
- Action: `docker ps`

## Fun Stuff

### Say Hello (macOS)
- Label: `Say Hi`
- Icon: `👋`
- Color: `#ec4899`
- Action Type: `Command`
- Action: `say "Hello! How can I help you today?"`

### Random Joke (requires curl)
- Label: `Joke`
- Icon: `😂`
- Color: `#fbbf24`
- Action Type: `Command`
- Action: `curl -s https://icanhazdadjoke.com/`

### Fortune (if installed)
- Label: `Fortune`
- Icon: `🔮`
- Color: `#a855f7`
- Action Type: `Command`
- Action: `fortune`

## Linux Examples

### Screenshot (Linux/GNOME)
- Label: `Screenshot`
- Icon: `📸`
- Color: `#8b5cf6`
- Action Type: `Command`
- Action: `gnome-screenshot -i`

### Notification (Linux)
- Label: `Notify`
- Icon: `🔔`
- Color: `#10b981`
- Action Type: `Command`
- Action: `notify-send "Hello" "Button pressed!"`

## Windows Examples

### Notepad
- Label: `Notepad`
- Icon: `📝`
- Color: `#3b82f6`
- Action Type: `Command`
- Action: `notepad.exe`

### Calculator
- Label: `Calc`
- Icon: `🔢`
- Color: `#059669`
- Action Type: `Command`
- Action: `calc.exe`

### Lock Screen (Windows)
- Label: `Lock`
- Icon: `🔒`
- Color: `#dc2626`
- Action Type: `Command`
- Action: `rundll32.exe user32.dll,LockWorkStation`

## Tips

1. **Use full paths** if commands aren't found (e.g., `/usr/local/bin/code`)
2. **Chain commands** with `&&` (e.g., `cd ~/Projects && git pull`)
3. **Background processes** with `&` at the end (e.g., `spotify &`)
4. **Check console** (F12) to see command output and errors
5. **Test commands** in a terminal first before adding to buttons
