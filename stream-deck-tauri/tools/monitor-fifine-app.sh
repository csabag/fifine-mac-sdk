#!/bin/bash
# Monitor what the Fifine app is sending/receiving

echo "🔍 Fifine App USB Monitor"
echo "=========================="
echo ""
echo "This script will monitor the Fifine app's USB communication"
echo ""
echo "Instructions:"
echo "1. Start this script"
echo "2. Launch the Fifine app"
echo "3. Interact with the stream deck"
echo "4. Press Ctrl+C to stop"
echo ""
echo "Starting in 3 seconds..."
sleep 3

# Find the Fifine app process
FIFINE_APP="Fifine"  # Adjust this to the actual app name

echo "Looking for Fifine app process..."
echo ""

# Option 1: Use fs_usage to monitor file/device operations
echo "📊 Monitoring file/device operations (requires sudo):"
echo "sudo fs_usage -w -f filesys | grep -i fifine"
echo ""

# Option 2: Use dtruss to monitor system calls
echo "📊 To monitor system calls (requires sudo):"
echo "sudo dtruss -p \$(pgrep -i fifine) 2>&1 | grep -E '(read|write|ioctl)'"
echo ""

# Option 3: Monitor IOKit communications
echo "📊 To monitor IOKit/USB traffic:"
echo "sudo dtrace -n 'io:::start { printf(\"%s %s\", execname, probefunc); }' | grep -i fifine"
echo ""

echo "Choose a method above or press Ctrl+C to exit"
read -p "Press Enter to start fs_usage monitoring..."

sudo fs_usage -w -f filesys | grep -i -E "(fifine|0x3142|hidraw|IOHIDDevice)"
