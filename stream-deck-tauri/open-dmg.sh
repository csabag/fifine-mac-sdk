#!/bin/bash
# Quick script to open the distributable DMG

DMG_PATH="src-tauri/target/release/bundle/dmg/tauri-app_0.1.0_aarch64.dmg"

if [ -f "$DMG_PATH" ]; then
    echo "📦 Opening DMG file..."
    open "$DMG_PATH"
else
    echo "❌ DMG not found. Run 'npm run tauri build' first."
    exit 1
fi
