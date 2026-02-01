#!/bin/bash
# Quick search for protocol information in Fifine app

APP_EXEC="/Applications/fifine Control Deck.app/Contents/MacOS/fifine Control Deck"

echo "🔍 Quick Protocol Search"
echo "======================="
echo ""

if [ ! -f "$APP_EXEC" ]; then
    echo "❌ Fifine app not found"
    exit 1
fi

echo "📍 Searching for HID/USB symbols..."
nm "$APP_EXEC" 2>/dev/null | grep -i "hid\|usb" | head -20
echo ""

echo "📍 Searching for IOKit symbols..."
nm "$APP_EXEC" 2>/dev/null | grep -i "iokit\|iohid" | head -20
echo ""

echo "📍 Looking for hex command patterns in strings..."
strings "$APP_EXEC" | grep -E "^\x00\x01\x02|^\x41\x43\x4b|^\x02\x01|^\x03\x08" | head -10
echo ""

echo "📍 Looking for button/key methods..."
strings "$APP_EXEC" | grep -iE "button|setkey|getkey|press|click" | grep -v "^_" | head -20
echo ""

echo "📍 Looking for write/read methods..."
strings "$APP_EXEC" | grep -iE "hidwrite|hidread|senddata|receivedata|write.*data|read.*data" | head -20
echo ""

echo "📍 Searching for our known values..."
echo "VID 0x3142:"
strings "$APP_EXEC" | grep -i "3142"
echo ""
echo "PID 0x0007:"
strings "$APP_EXEC" | grep -i "0007" | head -5
echo ""
echo "ACK handshake:"
strings "$APP_EXEC" | grep -i "ack" | head -10
echo ""

echo "✅ Done! For full analysis run: ./analyze-fifine-app.sh"
