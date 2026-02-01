#!/bin/bash
# Show the distributable DMG in Finder

DMG_PATH="src-tauri/target/release/bundle/dmg/tauri-app_0.1.0_aarch64.dmg"

if [ -f "$DMG_PATH" ]; then
    echo "📂 Opening folder containing DMG..."
    open -R "$DMG_PATH"
else
    echo "❌ DMG not found. Run 'npm run tauri build' first."
    exit 1
fi
