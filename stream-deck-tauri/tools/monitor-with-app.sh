#!/bin/bash

echo "╔══════════════════════════════════════════════════════╗"
echo "║  FIFINE Monitor - Capture with App Running          ║"
echo "╚══════════════════════════════════════════════════════╝"
echo ""
echo "📋 Instructions:"
echo "   1. Start the FIFINE Control Deck app first"
echo "   2. Wait for it to fully load"
echo "   3. Press Enter here to start monitoring"
echo "   4. Press buttons while both are running"
echo ""
read -p "Press Enter when FIFINE app is running... "

echo ""
echo "🔌 Starting monitor on Usage 0x0002 (different endpoint)..."
echo "   (The FIFINE app is using Usage 0x0001)"
echo ""

SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
cd "$SCRIPT_DIR/init-tester"
cargo run --release --bin monitor-usage2 2>&1
