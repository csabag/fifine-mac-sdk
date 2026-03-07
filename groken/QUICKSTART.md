# Groken - Quick Start Guide

## What is this?

**Groken** tests whether you can compress multi-step reasoning into ~10 semantic tokens while maintaining problem-solving performance.

## Setup Complete ✅

Everything is ready to run!

## Quick Test

```bash
cd /Users/csabag/clawd/groken
source venv/bin/activate
python test_setup.py
```

Expected output:
```
✅ All tests passed! Ready to run Groken.
```

## Run Full Experiment

### Option 1: Using the run script
```bash
./run.sh
```

### Option 2: Manual
```bash
source venv/bin/activate
python groken.py
```

## What to Expect

The experiment will:

1. **Test 3 coding problems:**
   - anagram_groups
   - run_length_encode
   - merge_sorted_lists

2. **For each problem:**
   - Run control chain (7 steps, full reasoning)
   - Compress each step into 10 tokens
   - Run 2 grokken chains (using compressed tokens)
   - Compare results

3. **Output includes:**
   - Step-by-step progress
   - Compression ratios (e.g., "15.3x compression")
   - Semantic drift scores (🟢🟡🔴)
   - Test results (pass/fail)
   - Summary statistics

## Runtime

- **Per task:** ~2-5 minutes (depending on model speed)
- **Total:** ~6-15 minutes for all 3 tasks

The script is verbose, so you'll see everything happening in real-time.

## Understanding Output

### Compression Example:
```
step 1: sim=0.872  15.3x compression
  → [anagram,family,sorted,letters,group,match,key,value,dict,words]
```
- `sim=0.872` = 87.2% semantic similarity to original
- `15.3x` = original was 153 words, compressed to 10 tokens

### Drift Scores:
```
step 3: think=0.087🟢  answer=0.112🟢  latent=-0.025
```
- `think=0.087🟢` = minimal drift in reasoning
- `answer=0.112🟢` = minimal drift in output
- `latent=-0.025` = negative means output drifted more than thinking (interesting!)

### Test Results:
```
control: 4/4 passed
grokken_A: 4/4 passed  | avg drift: think=0.087  answer=0.112  latent=-0.025
grokken_B: 3/4 passed  | avg drift: think=0.095  answer=0.128  latent=-0.033
```

## Configuration

Edit `groken.py` to experiment:

```python
CHAT_MODEL = "qwen3:4b"              # Try: qwen3:14b, llama3, mistral
EMBED_MODEL = "all-minilm"           # Embedding model
SIMILARITY_THRESHOLD = 0.85          # Try: 0.75, 0.90, 0.95
GROKKEN_TOKEN_COUNT = 10             # Try: 5, 15, 20
```

## Troubleshooting

### "Connection failed"
Make sure Ollama is running:
```bash
ollama serve
```

### "Model not found"
Pull the required models:
```bash
ollama pull qwen3:4b
ollama pull all-minilm
```

### "Import error"
Activate the virtual environment:
```bash
source venv/bin/activate
```

## Next Steps

1. **Run the baseline:**
   ```bash
   ./run.sh
   ```

2. **Try different configs:**
   - More tokens (GROKKEN_TOKEN_COUNT = 20)
   - Higher similarity (SIMILARITY_THRESHOLD = 0.95)
   - Different model (CHAT_MODEL = "qwen3:14b")

3. **Add your own tasks:**
   Edit the `TASKS` array in `groken.py`

4. **Analyze results:**
   - Do grokken chains pass the same tests?
   - What's the drift pattern?
   - Does compression ratio correlate with test success?

## Key Questions to Explore

1. **Quality vs Compression:** Does 10 tokens preserve enough meaning?
2. **Consistency:** Do grokken-A and grokken-B perform similarly?
3. **Drift Patterns:** Is latent drift (think - answer) predictive?
4. **Task Dependency:** Which problems compress better?

## Files

- `groken.py` - Main experiment
- `README.md` - Full documentation
- `test_setup.py` - Setup verification
- `run.sh` - Convenience runner
- `requirements.txt` - Python dependencies
- `venv/` - Virtual environment (gitignored)

## Have Fun!

This is research code. Break it, modify it, extend it.

The core idea: Can we represent complex reasoning as a small set of semantic tokens?

Let's find out! 🧠✨
