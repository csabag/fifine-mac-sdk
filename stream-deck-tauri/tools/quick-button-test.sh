#!/bin/bash
echo "📱 Starting Fifine app..."
echo "   Please start the Fifine Control Deck app now"
echo "   Press ENTER when it's running and initialized"
read

echo ""
echo "🔍 Attempting to read from interface 1 (while Fifine uses interface 0)..."
cd hid-logger
cargo run --release -- --interface 1
