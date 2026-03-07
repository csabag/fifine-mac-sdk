#!/bin/bash
# Groken experiment runner

echo "🧠 Starting Groken Experiment..."
echo ""

# Check if Ollama is running
if ! pgrep -x "ollama" > /dev/null; then
    echo "❌ Ollama is not running!"
    echo "Please start it with: ollama serve"
    exit 1
fi

# Activate virtual environment
source venv/bin/activate

# Run experiment (unbuffered for real-time progress)
python -u groken.py

echo ""
echo "✅ Experiment complete!"
