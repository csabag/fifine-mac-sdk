#!/bin/bash

echo "╔══════════════════════════════════════════════════════╗"
echo "║  FIFINE USB Packet Capture (tshark)                 ║"
echo "╚══════════════════════════════════════════════════════╝"
echo ""
echo "📋 Instructions:"
echo "   1. Make sure FIFINE Control Deck is NOT running"
echo "   2. Press Enter to start capture"
echo "   3. In ANOTHER terminal, launch FIFINE app:"
echo "      open -a 'fifine Control Deck'"
echo "   4. Wait 15 seconds, press buttons"
echo "   5. Come back here and press Ctrl+C"
echo ""
read -p "Press Enter to start capture..."

# Kill existing FIFINE app
killall "fifine Control Deck" 2>/dev/null
sleep 1

CAPTURE_FILE="fifine-usb-capture-$(date +%Y%m%d-%H%M%S).pcapng"

echo ""
echo "🔍 Starting USB capture..."
echo "   Output: $CAPTURE_FILE"
echo ""
echo "⚠️  Now launch the FIFINE app in another terminal!"
echo "   Then wait 15 seconds and press Ctrl+C here"
echo ""

# Capture USB traffic for the FIFINE device
sudo tshark -i USB -f "usb.idVendor == 0x3142" -w "$CAPTURE_FILE" 2>&1

echo ""
echo "✅ Capture saved to: $CAPTURE_FILE"
echo ""
echo "📊 Analyzing capture..."
echo ""

# Read and display the capture
sudo tshark -r "$CAPTURE_FILE" -V -Y "usb.src == \"host\"" 2>/dev/null | grep -A 5 "Leftover Capture Data" | head -50

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "Full capture is in: $CAPTURE_FILE"
echo ""
echo "To analyze manually:"
echo "  sudo tshark -r $CAPTURE_FILE -V"
echo ""
echo "Or open in Wireshark GUI:"
echo "  sudo wireshark $CAPTURE_FILE"
echo ""
