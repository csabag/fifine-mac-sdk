#!/bin/bash
# Live trace of Fifine app HID operations

echo "🔍 Live Fifine App HID Tracer"
echo "============================="
echo ""

# Check if Fifine app is running
if ! pgrep -i "fifine" > /dev/null; then
    echo "⚠️  Fifine app is not running!"
    echo ""
    echo "Please:"
    echo "  1. Start the Fifine Control Deck app"
    echo "  2. Run this script again"
    echo ""
    exit 1
fi

PID=$(pgrep -i "fifine" | head -1)
echo "✅ Found Fifine app (PID: $PID)"
echo ""

# Check for sudo
if [ "$EUID" -ne 0 ]; then
    echo "⚠️  This script needs sudo to trace system calls"
    echo "   Re-running with sudo..."
    echo ""
    exec sudo "$0" "$@"
fi

echo "📡 Starting live trace..."
echo "   Press buttons on your Fifine device!"
echo "   Press Ctrl+C to stop"
echo ""
echo "────────────────────────────────────────"
echo ""

# Create log file
LOG_FILE="fifine-trace-$(date +%Y%m%d-%H%M%S).log"

# Trace with dtruss, filter for HID-related calls
dtruss -p $PID 2>&1 | while IFS= read -r line; do
    # Show all writes and reads
    if echo "$line" | grep -qE "write\(|read\(|ioctl\("; then
        echo "$line"
        echo "$line" >> "$LOG_FILE"
    fi
    
    # Highlight HID-specific operations
    if echo "$line" | grep -qiE "hid|usb|device"; then
        echo "🎯 HID: $line"
        echo "🎯 HID: $line" >> "$LOG_FILE"
    fi
done

echo ""
echo "✅ Trace saved to: $LOG_FILE"
