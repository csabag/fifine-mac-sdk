#!/usr/bin/env python3
# Meta-grokken: Steps themselves are compressed tokens
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *

# Meta-compressed steps - minimal token form (7-step version)
META_STEPS_7 = [
    {
        "tokens": "restate, problem, clear, inputs, outputs, purpose",
        "verify": "explain: what-function-does, input-types, output-type"
    },
    {
        "tokens": "edge-cases, empty, single, special, boundary, invalid",
        "verify": "list: minimum-3-edge-cases, handling-strategy-each"
    },
    {
        "tokens": "algorithm, approach, justify, why-chosen, alternatives",
        "verify": "choose: algorithm-name, time-complexity, space-complexity, justification"
    },
    {
        "tokens": "pseudocode, detailed, step-by-step, logic, structure",
        "verify": "write: line-by-line, explicit-steps, handle-all-edges"
    },
    {
        "tokens": "translate, pseudocode, python, first-draft, working-code",
        "verify": "code: follows-pseudocode, syntactically-valid, handles-edges"
    },
    {
        "tokens": "review, bugs, edge-cases, correctness, improvements",
        "verify": "check: edge-case-handling, potential-bugs, correctness"
    },
    {
        "tokens": "final, clean, python, function-only, production-ready",
        "verify": "code: clean-implementation, exact-signature, code-only, no-explanation"
    },
]

# Keep 4-step version for comparison
META_STEPS_4 = [
    {
        "tokens": "understand, problem, inputs, outputs, constraints, edge-cases",
        "verify": "state: function-purpose, input-types, output-type, constraints, edge-cases"
    },
    {
        "tokens": "algorithm, approach, justify, complexity, edge-handling",
        "verify": "choose: algorithm-type, time-complexity, space-complexity, edge-case-strategy"
    },
    {
        "tokens": "pseudocode, step-by-step, logic, conditions, loops, edge-cases",
        "verify": "write: line-by-line, conditionals, loops, all-edges-covered"
    },
    {
        "tokens": "implement, python, function, clean, complete, test-ready",
        "verify": "code: valid-python, exact-signature, handle-edges, no-explanation, code-only"
    },
]

# Default to 7 steps
META_STEPS = META_STEPS_7

def meta_prompt(task_desc: str, step_tokens: str, verify_tokens: str, prev_tokens: str = None) -> str:
    """Build prompt with full task + grokkenized step guidance."""
    parts = []
    
    # Full task description in natural language
    parts.append(f"PROBLEM:\n{task_desc}")
    
    # Previous step's compressed output (if any)
    if prev_tokens:
        parts.append(f"\nPREVIOUS STEP OUTPUT: [{prev_tokens}]")
    
    # Current step action in grokkenized form
    parts.append(f"\nYOUR TASK: {step_tokens}")
    parts.append(f"REQUIREMENTS: {verify_tokens}")
    parts.append("\nBe concise. Provide your response directly.")
    
    return "\n".join(parts)

def run_meta_grokken_task(task: dict, task_idx: int, total_tasks: int):
    """Run meta-grokken with compressed step definitions."""
    import time
    task_start = time.time()
    
    print(f"\n{'='*60}")
    print(f"TASK {task_idx}/{total_tasks}: {task['name']} ({len(META_STEPS)} meta-steps)")
    print(f"{'='*60}")
    
    print("\n[META-GROKKEN]")
    steps = []
    grokken_tokens_list = []
    
    for i, step_def in enumerate(META_STEPS):
        print(f"  [DEBUG] Step {i+1}/{len(META_STEPS)} starting...")
        
        # Build minimal prompt
        prev_tokens = grokken_tokens_list[-1] if grokken_tokens_list else None
        prompt = meta_prompt(
            task["description"], 
            step_def["tokens"], 
            step_def["verify"],
            prev_tokens
        )
        
        print(f"  [DEBUG] Prompt built ({len(prompt)} chars)")
        print(f"  [DEBUG] Prompt preview: {prompt[:200]}...")
        
        # Run inference
        messages = [
            {"role": "system", "content": "Solve programming problems. Be concise."},
            {"role": "user", "content": prompt},
        ]
        
        print(f"  [DEBUG] Calling LLM (system:{len(messages[0]['content'])}c + user:{len(messages[1]['content'])}c)...")
        import sys
        sys.stdout.flush()
        raw = chat(messages)
        print(f"  [DEBUG] LLM returned ({len(raw)} chars)")
        
        print(f"  [DEBUG] Splitting thinking...")
        thinking, answer = split_thinking(raw)
        print(f"  [DEBUG] Split complete - thinking:{len(thinking.split())}w answer:{len(answer.split())}w")
        
        steps.append({"thinking": thinking, "answer": answer})
        print(f"  [meta {i+1}/{len(META_STEPS)}] focus: {step_def['tokens'][:40]}...")
        print(f"    → {len(answer.split())}w")
        
        # Compress for next step
        if i < len(META_STEPS) - 1:
            print(f"  [DEBUG] Compressing for next step...")
            tokens, sim = grokkenize(answer)
            print(f"  [DEBUG] Compression complete")
            grokken_tokens_list.append(tokens)
            ratio = len(answer.split()) / max(len(tokens.split(",")), 1)
            print(f"    compress: sim={sim:.3f} {ratio:.1f}x → [{tokens}]")
    
    # ── TESTS ────────────────────────────────────────
    print("\n[TESTS]")
    code = extract_code(steps[-1]["answer"])
    test_res = run_tests(code, task)
    passed = sum(1 for v in test_res.values() if v == "PASS")
    print(f"  meta-grokken: {passed}/{len(test_res)} passed")
    
    for expr, result in test_res.items():
        if result != "PASS":
            print(f"    ❌ {expr}: {result}")
    
    task_elapsed = time.time() - task_start
    print(f"\n  ✅ Task {task_idx}/{total_tasks} in {task_elapsed/60:.1f}m")
    
    return {
        "steps": steps,
        "grokken_tokens": grokken_tokens_list,
        "test_results": {"meta_grokken": {"code": code, "tests": test_res}},
    }

if __name__ == "__main__":
    import time
    all_results = {}
    start_time = time.time()
    
    # Use hard tasks - genuinely challenging problems
    tasks_to_run = HARD_TASKS[0:3]
    total_tasks = len(tasks_to_run)
    
    print(f"🧠 META-GROKKEN HARD: {total_tasks} complex tasks (7 steps each)")
    print(f"   Steps defined as compressed tokens")
    print(f"   Model: {CHAT_MODEL}\n")
    
    for task_idx, task in enumerate(tasks_to_run, 1):
        result = run_meta_grokken_task(task, task_idx, total_tasks)
        all_results[task["name"]] = result
        
        total_elapsed = time.time() - start_time
        avg_task_time = total_elapsed / task_idx
        remaining_tasks = total_tasks - task_idx
        eta_seconds = remaining_tasks * avg_task_time
        
        if remaining_tasks > 0:
            print(f"  ⏱️  ETA: {eta_seconds/60:.1f}m ({remaining_tasks} left)")
    
    print(f"\n{'='*60}\nSUMMARY\n{'='*60}")
    for task_name, res in all_results.items():
        tr = res["test_results"]["meta_grokken"]["tests"]
        passed = sum(1 for v in tr.values() if v == "PASS")
        print(f"{task_name}: {passed}/{len(tr)} passed")
    
    total_time = time.time() - start_time
    print(f"\nTotal: {total_time/60:.1f}m")
