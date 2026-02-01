#!/bin/bash

echo "╔══════════════════════════════════════════════════════╗"
echo "║  FIFINE Initialization Capture Tool                 ║"
echo "╚══════════════════════════════════════════════════════╝"
echo ""
echo "This will capture the USB HID commands sent by the FIFINE app."
echo ""
echo "📋 Steps:"
echo "   1. Make sure FIFINE Control Deck is NOT running"
echo "   2. This script will launch dtrace"
echo "   3. Then launch the FIFINE app"
echo "   4. Wait 10 seconds"
echo "   5. Press Ctrl+C to stop capture"
echo ""
read -p "Press Enter to start capture..."

echo ""
echo "🔍 Starting dtrace capture..."
echo "   (You'll be prompted for sudo password)"
echo ""

# Kill any existing FIFINE app
killall "fifine Control Deck" 2>/dev/null

# Start dtrace in background, targeting the app we're about to launch
sudo dtrace -s capture-hid-writes.d -c "/Applications/fifine\ Control\ Deck.app/Contents/MacOS/fifine\ Control\ Deck" 2>&1 | tee fifine-init-capture-$(date +%Y%m%d-%H%M%S).log

echo ""
echo "✅ Capture saved to fifine-init-capture-*.log"
echo ""
echo "📊 Look for the FIRST few IOHIDDeviceSetReport calls."
echo "   Those are the initialization commands!"
