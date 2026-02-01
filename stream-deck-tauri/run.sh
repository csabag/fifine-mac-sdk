#!/bin/bash
# Quick launcher for Stream Deck development mode

cd "$(dirname "$0")"
echo "🎮 Starting Virtual Stream Deck..."
echo ""
npm run tauri dev
