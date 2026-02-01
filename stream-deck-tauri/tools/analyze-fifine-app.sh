#!/bin/bash
# Extract protocol information from Fifine Control Deck app

APP_PATH="/Applications/fifine Control Deck.app"
OUTPUT_DIR="./fifine-analysis"

echo "🔍 Analyzing Fifine Control Deck App"
echo "====================================="
echo ""

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Find the main executable
MAIN_EXEC="$APP_PATH/Contents/MacOS/fifine Control Deck"

if [ ! -f "$MAIN_EXEC" ]; then
    echo "❌ Cannot find Fifine app at: $APP_PATH"
    exit 1
fi

echo "✅ Found app at: $APP_PATH"
echo ""

# 1. Extract ALL strings from main executable
echo "📝 Extracting strings from main executable..."
strings "$MAIN_EXEC" > "$OUTPUT_DIR/all-strings.txt"
echo "   Saved to: $OUTPUT_DIR/all-strings.txt ($(wc -l < "$OUTPUT_DIR/all-strings.txt") lines)"

# 2. Filter for HID/USB related strings
echo ""
echo "🔍 Searching for HID/USB/Protocol strings..."
grep -i "hid\|usb\|device\|vendor\|product" "$OUTPUT_DIR/all-strings.txt" > "$OUTPUT_DIR/hid-strings.txt"
echo "   Found $(wc -l < "$OUTPUT_DIR/hid-strings.txt") HID-related strings"

# 3. Look for hex patterns (commands)
echo ""
echo "🔍 Searching for hex command patterns..."
grep -E "0x[0-9a-fA-F]{2}" "$OUTPUT_DIR/all-strings.txt" | head -100 > "$OUTPUT_DIR/hex-patterns.txt"
echo "   Saved to: $OUTPUT_DIR/hex-patterns.txt"

# 4. Look for button/key related strings
echo ""
echo "🔍 Searching for button/key strings..."
grep -i "button\|key\|press\|click" "$OUTPUT_DIR/all-strings.txt" > "$OUTPUT_DIR/button-strings.txt"
echo "   Found $(wc -l < "$OUTPUT_DIR/button-strings.txt") button-related strings"

# 5. Look for image/display related strings
echo ""
echo "🔍 Searching for image/display strings..."
grep -i "image\|icon\|display\|lcd\|screen\|jpeg\|png" "$OUTPUT_DIR/all-strings.txt" > "$OUTPUT_DIR/image-strings.txt"
echo "   Found $(wc -l < "$OUTPUT_DIR/image-strings.txt") image-related strings"

# 6. Look for protocol/communication strings
echo ""
echo "🔍 Searching for protocol strings..."
grep -iE "write\|read\|send\|receive\|packet\|data\|command\|report" "$OUTPUT_DIR/all-strings.txt" > "$OUTPUT_DIR/protocol-strings.txt"
echo "   Found $(wc -l < "$OUTPUT_DIR/protocol-strings.txt") protocol-related strings"

# 7. Look for specific known values
echo ""
echo "🔍 Searching for known protocol values..."
{
    echo "=== ACK/OK patterns ==="
    grep -i "ack\|0x41\|0x43\|0x4b\|0x4f" "$OUTPUT_DIR/all-strings.txt" | head -20
    echo ""
    echo "=== Vendor/Product IDs ==="
    grep -iE "3142\|0x3142\|0007\|0x0007\|vendor.*id\|product.*id" "$OUTPUT_DIR/all-strings.txt" | head -20
} > "$OUTPUT_DIR/known-values.txt"
echo "   Saved to: $OUTPUT_DIR/known-values.txt"

# 8. Check for frameworks/libraries (might reveal HID library used)
echo ""
echo "🔍 Checking linked libraries..."
otool -L "$MAIN_EXEC" > "$OUTPUT_DIR/linked-libraries.txt"
echo "   Saved to: $OUTPUT_DIR/linked-libraries.txt"
grep -i "hid\|usb\|io" "$OUTPUT_DIR/linked-libraries.txt"

# 9. Look in Resources for JS/config files
echo ""
echo "🔍 Searching Resources directory..."
if [ -d "$APP_PATH/Contents/Resources" ]; then
    find "$APP_PATH/Contents/Resources" -type f \( -name "*.js" -o -name "*.json" -o -name "*.conf" -o -name "*.plist" \) > "$OUTPUT_DIR/resource-files.txt"
    echo "   Found $(wc -l < "$OUTPUT_DIR/resource-files.txt") resource files"
    
    # List them
    cat "$OUTPUT_DIR/resource-files.txt"
fi

# 10. Check for Qt plugins (might have HID plugin)
echo ""
echo "🔍 Looking for Qt plugins..."
find "$APP_PATH/Contents" -name "*hid*" -o -name "*usb*" > "$OUTPUT_DIR/plugin-files.txt"
if [ -s "$OUTPUT_DIR/plugin-files.txt" ]; then
    echo "   Found plugins:"
    cat "$OUTPUT_DIR/plugin-files.txt"
fi

# 11. Dump interesting strings patterns
echo ""
echo "🔍 Looking for interesting patterns..."
{
    echo "=== Function names that might be HID-related ==="
    grep -E "^_?[A-Za-z_][A-Za-z0-9_]*HID|^_?[A-Za-z_][A-Za-z0-9_]*USB|^_?[A-Za-z_][A-Za-z0-9_]*Device" "$OUTPUT_DIR/all-strings.txt" | head -50
    echo ""
    echo "=== Possible command buffers (sequences of hex) ==="
    grep -E "([0-9a-fA-F]{2}[, ]){4,}" "$OUTPUT_DIR/all-strings.txt" | head -20
} > "$OUTPUT_DIR/interesting-patterns.txt"
echo "   Saved to: $OUTPUT_DIR/interesting-patterns.txt"

echo ""
echo "✅ Analysis complete!"
echo ""
echo "📁 Results saved to: $OUTPUT_DIR/"
echo ""
echo "🔍 Quick review:"
echo "   cat $OUTPUT_DIR/hid-strings.txt"
echo "   cat $OUTPUT_DIR/hex-patterns.txt"
echo "   cat $OUTPUT_DIR/known-values.txt"
echo "   cat $OUTPUT_DIR/interesting-patterns.txt"
echo ""
echo "📊 Summary:"
wc -l "$OUTPUT_DIR"/*.txt
