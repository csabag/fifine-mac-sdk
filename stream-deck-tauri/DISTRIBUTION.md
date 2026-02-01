# 📦 Distribution Guide

## ✅ What Was Built

Your `npm run tauri build` command created **2 distributable formats**:

### 1. **macOS Application Bundle** (.app)
```
src-tauri/target/release/bundle/macos/tauri-app.app
```
- Size: ~8.1 MB (executable)
- This is a standard macOS application
- Can be dragged to Applications folder
- Best for: Personal use, testing, or distributing via zip

### 2. **Disk Image** (.dmg)
```
src-tauri/target/release/bundle/dmg/tauri-app_0.1.0_aarch64.dmg
```
- Size: ~2.9 MB (compressed)
- Professional installer format
- **Best for distribution!** 📤
- Users double-click to mount, drag to Applications

---

## 🚀 Distribution Methods

### Option 1: DMG File (Recommended)

The `.dmg` file is the standard way to distribute macOS apps.

**To share:**
1. Upload `tauri-app_0.1.0_aarch64.dmg` to:
   - Cloud storage (Dropbox, Google Drive, iCloud)
   - Your website
   - GitHub Releases
   - File sharing service

2. Users download and:
   - Double-click the DMG
   - Drag the app to Applications folder
   - Eject the DMG
   - Launch from Applications

**Pros:**
- ✅ Professional appearance
- ✅ Smaller file size (compressed)
- ✅ Standard macOS distribution method
- ✅ Easy for users to install

### Option 2: Zip the .app Bundle

**Create a zip:**
```bash
cd src-tauri/target/release/bundle/macos
zip -r tauri-app.zip tauri-app.app
```

**To share:**
- Upload `tauri-app.zip`
- Users unzip and drag to Applications

**Pros:**
- ✅ Simpler file format
- ✅ Can be useful for automated deployments

### Option 3: Direct .app Distribution

You can also share the `.app` folder directly (compress it first).

---

## 🔒 Code Signing & Notarization (Optional but Recommended)

**Without signing, users will see:**
> "tauri-app.app" cannot be opened because it is from an unidentified developer

**Users can still run it by:**
1. Right-click the app → Open
2. Click "Open" in the security dialog
3. Or: System Settings → Privacy & Security → Open Anyway

### To Properly Sign & Notarize (for public distribution):

You'll need:
- Apple Developer account ($99/year)
- Developer ID certificate
- Notarization via Apple

**Update `src-tauri/tauri.conf.json`:**
```json
{
  "bundle": {
    "macOS": {
      "signingIdentity": "Developer ID Application: Your Name (TEAMID)",
      "entitlements": null,
      "providerShortName": "YourTeamID"
    }
  }
}
```

Then build with signing:
```bash
npm run tauri build
```

**Notarize after building:**
```bash
xcrun notarytool submit \
  src-tauri/target/release/bundle/dmg/tauri-app_0.1.0_aarch64.dmg \
  --apple-id "your@email.com" \
  --password "app-specific-password" \
  --team-id "TEAMID" \
  --wait
```

---

## 🏷️ Customizing Your App

### Change App Name

Edit `src-tauri/tauri.conf.json`:
```json
{
  "productName": "Stream Deck",
  "identifier": "com.yourname.streamdeck"
}
```

### Change App Icon

Replace the icon files in:
```
src-tauri/icons/
```

Use an icon generator or create:
- `icon.icns` (macOS)
- `icon.ico` (Windows)
- `icon.png` (Linux, various sizes)

### Change Version

Edit `src-tauri/Cargo.toml`:
```toml
[package]
version = "1.0.0"
```

Then rebuild:
```bash
npm run tauri build
```

---

## 📋 Quick Distribution Checklist

- [ ] Build the app: `npm run tauri build`
- [ ] Test the .dmg file on a clean Mac
- [ ] Update version number if needed
- [ ] (Optional) Code sign & notarize
- [ ] Upload the DMG to distribution platform
- [ ] Share the download link
- [ ] Provide installation instructions

---

## 🌐 Publishing Options

### GitHub Releases
1. Create a new release on GitHub
2. Upload the `.dmg` as a release asset
3. Users can download directly from GitHub

### Homebrew Cask
Create a cask formula to let users install via:
```bash
brew install --cask stream-deck
```

### Mac App Store
Requires:
- Apple Developer Program membership
- More complex app configuration
- App Store review process

### Self-Hosted
Upload to your own server and provide a download link.

---

## 📝 Sample Installation Instructions (for users)

```markdown
# Installation

## macOS

1. Download `tauri-app_0.1.0_aarch64.dmg`
2. Double-click the downloaded file to open it
3. Drag "tauri-app" to your Applications folder
4. Eject the disk image
5. Open "tauri-app" from Applications

**First Launch Security:**
If you see a security warning, right-click the app and select "Open",
then click "Open" in the dialog that appears.

## Requirements
- macOS 10.15 (Catalina) or later
- Apple Silicon (M1/M2/M3) or Intel Mac
```

---

## 🎯 Your Built Files

**Current location:**
```
stream-deck-tauri/src-tauri/target/release/bundle/
├── macos/
│   └── tauri-app.app          ← macOS application
└── dmg/
    └── tauri-app_0.1.0_aarch64.dmg  ← Distribute this! 🚀
```

**To test locally:**
```bash
# Open the app directly
open src-tauri/target/release/bundle/macos/tauri-app.app

# Or mount the DMG
open src-tauri/target/release/bundle/dmg/tauri-app_0.1.0_aarch64.dmg
```

---

## 🔧 Rebuild for Distribution

Whenever you make changes:

```bash
# 1. Make your changes to the code
# 2. Rebuild
npm run tauri build

# 3. The new DMG will be created in the same location
```

---

## 🎉 Next Steps

1. **Test the DMG** on a fresh Mac (if available)
2. **Upload to your preferred platform** (GitHub, website, etc.)
3. **Share with users!**

The `.dmg` file at `src-tauri/target/release/bundle/dmg/tauri-app_0.1.0_aarch64.dmg`
is ready to distribute right now! 🚀
