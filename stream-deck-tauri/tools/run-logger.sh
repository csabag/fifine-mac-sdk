#!/bin/bash
# Quick script to close apps and run HID logger

echo "🔍 Fifine HID Logger - Quick Start"
echo "=================================="
echo ""

# Check if Fifine app is running
if pgrep -i "fifine" > /dev/null; then
    echo "⚠️  Fifine app is currently running"
    read -p "Kill it? (y/n) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        killall -9 Fifine 2>/dev/null
        killall -9 fifine 2>/dev/null
        echo "✅ Killed Fifine app"
        sleep 1
    else
        echo "❌ Cannot proceed while Fifine app is running"
        exit 1
    fi
fi

# Check if any Tauri app is running (our stream deck app)
if pgrep -i "tauri" > /dev/null; then
    echo "⚠️  Tauri app is currently running"
    read -p "Kill it? (y/n) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        killall -9 tauri-app 2>/dev/null
        echo "✅ Killed Tauri app"
        sleep 1
    fi
fi

echo ""
echo "🚀 Starting HID Logger..."
echo "   Press buttons on your Fifine device to capture data"
echo "   Press Ctrl+C to stop"
echo ""
sleep 2

# Navigate to the right directory
cd "$(dirname "$0")/hid-logger"

# Run the logger
cargo run --release
