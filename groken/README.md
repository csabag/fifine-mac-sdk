# Groken: Semantic Token Compression Experiment

**Groken** = **Grok** (deep understanding) + **Token** compression

## 🎉 Key Finding: Agent-Driven Decomposition Works!

**✅ VALIDATED:** Smart agent (Claude) decomposing tasks + small model (gemma3n:e2b) executing = **3/3 tests passed in 13.1s**

The winning formula isn't pre-written step templates—it's **real-time intelligent decomposition** paired with grokken token compression.

**See [AGENT_DECOMPOSITION.md](AGENT_DECOMPOSITION.md) for full details and reproduction steps.**

---

## Overview

This experiment tests whether compressed semantic representations can replace full chain-of-thought reasoning while maintaining problem-solving performance.

## The Hypothesis

Can we compress multi-step reasoning into ~10 semantic tokens per step without losing solution quality?

## How It Works

### 1. Control Chain (Baseline)
Runs a 7-step chain-of-thought process:
1. Restate the problem
2. List inputs/outputs/edge cases
3. Choose algorithm + justification
4. Write pseudocode
5. Translate to Python (draft)
6. Review for bugs
7. Write final implementation

### 2. Grokkenization
For each control step, compress the output into exactly 10 semantic tokens:
- Use LLM to extract keywords
- Refine using embedding similarity (target: 0.85 cosine similarity)
- Iterative refinement if below threshold

### 3. Grokken Chains (A & B)
Run the same 7 steps, but replace step N-1's full text with its compressed tokens.
- Step 1: Same as control (no prior context)
- Steps 2-7: Receive compressed tokens from previous step

### 4. Measurement

**Semantic Drift:**
- `d_think` = drift in thinking (internal reasoning)
- `d_answer` = drift in answer (final output)
- `latent` = d_think - d_answer (hidden knowledge loss)

**Drift Labels:**
- 🟢 < 0.10 (minimal drift)
- 🟡 0.10-0.25 (moderate drift)
- 🔴 > 0.25 (high drift)

**Test Results:**
- Run unit tests on final code from each chain
- Compare pass rates: control vs grokken

## Requirements

### Models (Ollama)
```bash
# Chat model (4B parameter Qwen3)
ollama pull qwen3:4b

# Embedding model (all-minilm, 384 dimensions)
ollama pull all-minilm
```

### Python Dependencies
```bash
pip install -r requirements.txt
```

## Usage

```bash
# Make sure Ollama is running
ollama serve

# Run experiment
python groken.py
```

## Tasks

The experiment tests 3 coding problems:

1. **anagram_groups** - Group words by anagram family
2. **run_length_encode** - Compress consecutive characters
3. **merge_sorted_lists** - Merge two sorted lists in O(n+m)

Each task has 4-5 test cases to validate correctness.

## Output

For each task, you'll see:

```
TASK: anagram_groups
==========================================

[CONTROL]
  step 1-7: thinking/answer word counts

[GROKKENIZE]
  step 1: sim=0.872  15.3x compression
    → [anagram,family,sorted,letters,group,match,key,value,dict,words]
  ...

[GROKKEN-A]
  step 1-7: thinking/answer word counts

[DRIFT — A vs control]
  step 1: think=0.023🟢  answer=0.045🟢  latent=-0.022
  ...

[TESTS]
  control: 4/4 passed
  grokken_A: 4/4 passed  | avg drift: think=0.087  answer=0.112  latent=-0.025
  grokken_B: 3/4 passed  | avg drift: think=0.095  answer=0.128  latent=-0.033
```

## Interesting Questions

1. **Does compression preserve solution quality?**
   - Do grokken chains pass the same tests as control?

2. **What's the semantic drift pattern?**
   - Is latent drift (think - answer) positive or negative?
   - Positive = lost reasoning didn't affect output
   - Negative = output drifted more than reasoning (weird!)

3. **Compression efficiency vs accuracy tradeoff?**
   - 10 tokens achieving 0.85 similarity = ~15x compression
   - Does increasing token count or similarity threshold help?

4. **Consistency across runs?**
   - Grokken-A vs Grokken-B from same tokens
   - How much variance in performance?

## Configuration

Edit constants in `groken.py`:

```python
CHAT_MODEL = "qwen3:4b"              # LLM for reasoning
EMBED_MODEL = "all-minilm"           # Embedding model
SIMILARITY_THRESHOLD = 0.85          # Target similarity
GROKKEN_TOKEN_COUNT = 10             # Tokens per compressed step
```

## Experiments to Try

1. **Vary token count:** 5, 10, 20 tokens
2. **Vary similarity threshold:** 0.75, 0.85, 0.95
3. **Different models:** qwen3:14b, llama3, mistral
4. **Different tasks:** More complex coding problems
5. **Longer chains:** 10-step reasoning process
6. **Mixed compression:** Only compress some steps

## Technical Details

### Why "Grokken"?

- **Grok** (Robert Heinlein): to understand intuitively/empathetically
- **Token**: fundamental unit of LLM processing
- **Grokken**: compress understanding into minimal tokens

### Embedding Refinement Loop

```python
1. LLM generates initial keywords
2. Compute cosine similarity to original
3. If < threshold:
   - Feed similarity score + keywords back to LLM
   - Ask for better keywords
   - Repeat (max 3 attempts)
4. Return best keywords + final similarity
```

### Why Two Grokken Runs?

Measuring consistency. With same compressed tokens:
- Do we get similar reasoning paths? (variance test)
- Do we get same final code? (determinism test)

## Known Limitations

- **Model-dependent:** Results vary by LLM capability
- **Task-dependent:** Works better for some problem types
- **Embedding quality:** all-minilm may not capture all semantics
- **Temperature sensitivity:** Low temp = more deterministic
- **Chain length:** Drift may compound over many steps

## Future Directions

1. **Hierarchical compression:** Compress multiple steps together
2. **Learned compression:** Train model to optimize semantic tokens
3. **Hybrid approach:** Compress some steps, keep others full
4. **Cross-model:** Compress with one model, reason with another
5. **Attention analysis:** Which tokens matter most?

## License

Experimental research code. Use freely.

---

**Status:** Initial implementation  
**Author:** Csaba Garay  
**Date:** 2026-03-06
