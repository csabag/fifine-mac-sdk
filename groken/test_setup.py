#!/usr/bin/env python3
"""Quick test to verify Groken setup."""

import sys

print("🧪 Testing Groken Setup...\n")

# Test 1: Import dependencies
print("1. Testing imports...")
try:
    import numpy as np
    from ollama import Client
    print("   ✅ numpy and ollama imported")
except ImportError as e:
    print(f"   ❌ Import failed: {e}")
    sys.exit(1)

# Test 2: Connect to Ollama
print("\n2. Testing Ollama connection...")
try:
    client = Client(host="http://localhost:11434")
    print("   ✅ Connected to Ollama")
except Exception as e:
    print(f"   ❌ Connection failed: {e}")
    print("   Make sure Ollama is running: ollama serve")
    sys.exit(1)

# Test 3: Check models
print("\n3. Checking required models...")
try:
    # Try to list models (this will fail if ollama isn't responding)
    import subprocess
    result = subprocess.run(['ollama', 'list'], capture_output=True, text=True)
    
    if 'qwen3:4b' in result.stdout:
        print("   ✅ qwen3:4b found")
    else:
        print("   ❌ qwen3:4b not found. Run: ollama pull qwen3:4b")
        
    if 'all-minilm' in result.stdout:
        print("   ✅ all-minilm found")
    else:
        print("   ❌ all-minilm not found. Run: ollama pull all-minilm")
except Exception as e:
    print(f"   ❌ Model check failed: {e}")
    sys.exit(1)

# Test 4: Test embedding
print("\n4. Testing embedding...")
try:
    response = client.embeddings(model="all-minilm", prompt="test")
    embedding = np.array(response["embedding"])
    print(f"   ✅ Embedding works (dimension: {len(embedding)})")
except Exception as e:
    print(f"   ❌ Embedding failed: {e}")
    sys.exit(1)

# Test 5: Test chat
print("\n5. Testing chat...")
try:
    resp = client.chat(
        model="qwen3:4b",
        messages=[{"role": "user", "content": "Say 'test' and nothing else"}],
        options={"temperature": 0.1},
    )
    print(f"   ✅ Chat works (response: {resp['message']['content'][:50]}...)")
except Exception as e:
    print(f"   ❌ Chat failed: {e}")
    sys.exit(1)

print("\n✅ All tests passed! Ready to run Groken.")
print("\nRun the experiment with:")
print("  ./run.sh")
print("or:")
print("  source venv/bin/activate && python groken.py")
