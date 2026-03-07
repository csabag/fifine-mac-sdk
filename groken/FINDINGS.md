# Key Findings - Groken Experiment

**Date:** 2026-03-07  
**Status:** Validated ✅

## TL;DR

**Generic decomposition fails. Intelligent decomposition wins.**

- ❌ Pre-written step templates: 0-1/3 tests passed
- ✅ Agent-driven decomposition: **3/3 tests passed in 13.1s**

## The Discovery

We tested three decomposition approaches on the same parking fee calculator task:

| Approach | Method | Tests | Time | Result |
|----------|--------|-------|------|--------|
| **Natural Language** | Pre-written verbose steps | 1/3 | 224s | ❌ Too slow, syntax errors |
| **Grokkenized (generic)** | Pre-written grokken tokens | 0/3 | 145s | ❌ Wrong logic |
| **Baseline** | No decomposition | 1/3 | 12s | ❌ Missing complex logic |
| **Agent-driven** | Claude decomposes + grokken | **3/3** | **13.1s** | ✅ **SUCCESS** |

## What Works

### The Winning Pattern
```
┌─────────────────────────────────────────┐
│  Smart Agent (Claude)                   │
│  • Analyzes task                        │
│  • Creates optimal decomposition        │
│  • Generates grokken tokens             │
└──────────────┬──────────────────────────┘
               │ Compressed guidance
               ↓
┌─────────────────────────────────────────┐
│  Small Model (gemma3n:e2b)              │
│  • Executes step-by-step                │
│  • Follows compressed instructions      │
│  • Produces working code                │
└──────────────┬──────────────────────────┘
               │
               ↓
        ✅ Working Solution
```

### Why It Works

1. **Task-specific optimization**
   - Each task gets custom decomposition
   - Steps tailored to specific requirements
   - No generic template overhead

2. **Separation of concerns**
   - Thinking = Smart agent
   - Execution = Fast model
   - Communication = Grokken tokens

3. **Compression efficiency**
   - 28-54x compression ratio
   - Maintains semantic content
   - Guides without overwhelming

4. **Speed + accuracy**
   - Fast execution (small model)
   - High quality (smart decomposition)
   - Cost effective (local inference)

## What Doesn't Work

### ❌ Pre-written Templates
- **Problem:** Generic steps don't adapt to task specifics
- **Example:** "Handle time logic" is too vague
- **Result:** Model gets confused, makes errors

### ❌ Verbose Natural Language
- **Problem:** Too much text, model gets lost
- **Example:** Long paragraph explanations
- **Result:** Slow execution, syntax errors

### ❌ No Decomposition
- **Problem:** Complex logic overwhelms small model
- **Example:** All rules in one prompt
- **Result:** Missing edge cases, wrong logic

## Implications

### 1. Agent Orchestration Pattern
This validates a new LLM architecture:
- **Orchestrator:** Smart, expensive (Claude, GPT-4)
- **Executor:** Fast, cheap (gemma3n, small local models)
- **Protocol:** Compressed semantic tokens

### 2. Cost Optimization
- Use smart model sparingly (decomposition only)
- Use small model heavily (execution)
- Potential 10-100x cost reduction

### 3. Speed Optimization
- Small models run fast locally
- Decomposition overhead is one-time
- Overall faster than single large model run

### 4. Quality Improvement
- Smart decomposition catches edge cases
- Small model executes cleanly
- Better than either model alone

## Task Dependency

**Important:** Results vary by task type.

**Good for agent-driven decomposition:**
- Sequential construction tasks
- Clear step-by-step logic
- Well-defined subtasks

**Harder for decomposition:**
- Highly interdependent logic
- Requires holistic understanding
- Ambiguous requirements

**Recommendation:** Test on your specific task type.

## How to Reproduce

### Interactive Method (Recommended)

1. **Give Claude a task**
2. **Ask Claude to:**
   - Analyze the task
   - Create optimal decomposition (6-10 steps)
   - Generate grokken tokens for each step
3. **Execute with small model:**
   ```python
   for step in decomposition:
       response = ollama.chat(
           model='gemma3n:e2b',
           messages=[...previous_output, step_instruction, grokken_tokens]
       )
   ```
4. **Test the result**

See [AGENT_DECOMPOSITION.md](AGENT_DECOMPOSITION.md) for detailed step-by-step instructions.

### Demo Script

```bash
cd groken
source venv/bin/activate
python groken_agent_demo.py
```

This shows the pattern with the parking fee example.

## Future Work

### Immediate Next Steps

1. **Benchmark suite** - Test across 10-20 different tasks
2. **Model comparison** - Try different small executors
3. **Automation** - Script the Claude decomposition step
4. **Pattern library** - Build reusable decomposition templates

### Research Questions

1. **Optimal step count?** - 5 vs 10 vs 15 steps
2. **Token count trade-off?** - More tokens = less drift?
3. **Best executor model?** - Which small model works best?
4. **Cross-domain?** - Does this work for non-coding tasks?

### Potential Applications

1. **Cost-effective coding assistants**
   - Claude plans, local model executes
   - Reduces API costs

2. **Fast local execution**
   - Deploy small models locally
   - Remote orchestrator only

3. **Educational tools**
   - Show decomposition process
   - Teach problem-solving

4. **Agent frameworks**
   - Hierarchical agent systems
   - Smart planner + fast workers

## Files

- **[AGENT_DECOMPOSITION.md](AGENT_DECOMPOSITION.md)** - Full methodology and reproduction steps
- **[groken_agent_demo.py](groken_agent_demo.py)** - Working demo script
- **[README.md](README.md)** - Original groken experiment overview
- **[FINDINGS.md](FINDINGS.md)** - This file

## Credits

**Experiment:** Csaba Garay  
**Date:** 2026-03-06 to 2026-03-07  
**Models:**
- Orchestrator: Claude Sonnet 4
- Executor: gemma3n:e2b (Ollama)
- Embeddings: all-minilm (Ollama)

## Conclusion

**The core hypothesis is validated with a caveat:**

> Can we compress multi-step reasoning into semantic tokens while maintaining problem-solving performance?

**Answer:** Yes, **when paired with intelligent task-specific decomposition**.

Grokkenization alone isn't enough. The magic happens when:
1. A smart agent analyzes the task
2. Creates optimal decomposition
3. Compresses into grokken tokens
4. A small model executes step-by-step

This isn't just compression—it's **intelligent orchestration**.

---

**Next:** Read [AGENT_DECOMPOSITION.md](AGENT_DECOMPOSITION.md) for full details and how to apply this to your own tasks.
