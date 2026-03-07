#!/usr/bin/env python3
# Grokken with validated steps - each step has completion criteria
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *

# Validated steps - each has a task and verification criteria
VALIDATED_STEPS = [
    {
        "task": "Restate the problem in your own words.",
        "verify": "Your answer must clearly state: (1) what the function does, (2) input types, (3) output type, (4) key constraints.",
        "compress_hint": "problem-statement, inputs, outputs, constraints"
    },
    {
        "task": "List all edge cases you must handle.",
        "verify": "Your answer must list at least 3 edge cases (empty input, single element, special values, etc.) and explain how to handle each.",
        "compress_hint": "edge-cases, empty, single, special, handling"
    },
    {
        "task": "Write step-by-step pseudocode for the solution.",
        "verify": "Your pseudocode must: (1) be line-by-line explicit, (2) handle all edge cases from step 2, (3) show loop/conditional logic clearly.",
        "compress_hint": "algorithm, loops, conditionals, edge-handling"
    },
    {
        "task": "Implement the Python function. Follow your pseudocode exactly.",
        "verify": "Your code must: (1) be valid Python, (2) match the pseudocode structure, (3) include the exact function signature requested, (4) handle edge cases. Output ONLY the function code in a ```python block, no explanation.",
        "compress_hint": "implementation, function, edge-cases, final-code"
    },
]

def build_validated_prompt(task_desc: str, step: dict, grokken_tokens: str = None) -> str:
    """Build a prompt with task + verification criteria + optional grokken context."""
    prompt_parts = []
    
    if grokken_tokens:
        prompt_parts.append(f"Context from previous step: [{grokken_tokens}]")
    
    prompt_parts.append(f"TASK: {step['task']}")
    prompt_parts.append(f"\nVERIFICATION CRITERIA:\n{step['verify']}")
    prompt_parts.append(f"\nProblem: {task_desc}")
    
    return "\n\n".join(prompt_parts)

def run_validated_grokken_task(task: dict, task_idx: int, total_tasks: int):
    """Run grokken with validated steps."""
    import time
    task_start = time.time()
    
    print(f"\n{'='*60}")
    print(f"TASK {task_idx}/{total_tasks}: {task['name']} ({len(VALIDATED_STEPS)} steps)")
    print(f"{'='*60}")
    
    print("\n[VALIDATED GROKKEN]")
    steps = []
    grokken_tokens_list = []
    
    for i, step_def in enumerate(VALIDATED_STEPS):
        # Build prompt
        prev_tokens = grokken_tokens_list[-1] if grokken_tokens_list else None
        prompt = build_validated_prompt(task["description"], step_def, prev_tokens)
        
        # Run inference
        messages = [
            {"role": "system", "content": "You are solving a programming problem step-by-step. Follow the verification criteria carefully."},
            {"role": "user", "content": prompt},
        ]
        
        raw = chat(messages)
        thinking, answer = split_thinking(raw)
        
        steps.append({"thinking": thinking, "answer": answer})
        print(f"  [step {i+1}/{len(VALIDATED_STEPS)}] {step_def['task'][:50]}...")
        print(f"    → {len(answer.split())} words")
        
        # Compress for next step (skip last step)
        if i < len(VALIDATED_STEPS) - 1:
            # Use hint + actual content for better compression
            compress_input = f"{step_def['compress_hint']}: {answer}"
            tokens, sim = grokkenize(compress_input)
            grokken_tokens_list.append(tokens)
            ratio = len(answer.split()) / max(len(tokens.split(",")), 1)
            print(f"    compress: sim={sim:.3f}  {ratio:.1f}x → [{tokens}]")
    
    # ── TESTS ────────────────────────────────────────
    print("\n[TESTS]")
    code = extract_code(steps[-1]["answer"])
    test_res = run_tests(code, task)
    passed = sum(1 for v in test_res.values() if v == "PASS")
    print(f"  validated-grokken: {passed}/{len(test_res)} passed")
    
    for expr, result in test_res.items():
        if result != "PASS":
            print(f"    ❌ {expr}: {result}")
    
    task_elapsed = time.time() - task_start
    print(f"\n  ✅ Task {task_idx}/{total_tasks} complete in {task_elapsed/60:.1f}m")
    
    return {
        "steps": steps,
        "grokken_tokens": grokken_tokens_list,
        "test_results": {"validated_grokken": {"code": code, "tests": test_res}},
    }

if __name__ == "__main__":
    import time
    all_results = {}
    start_time = time.time()
    
    # Run 4 medium tasks sequentially
    tasks_to_run = MEDIUM_TASKS[0:4]
    total_tasks = len(tasks_to_run)
    
    print(f"🧠 VALIDATED GROKKEN: {total_tasks} tasks, {len(VALIDATED_STEPS)} steps each")
    print(f"   Model: {CHAT_MODEL}")
    print(f"   Compression: {COMPRESS_MODEL}")
    print(f"   Each step has verification criteria!\n")
    
    for task_idx, task in enumerate(tasks_to_run, 1):
        result = run_validated_grokken_task(task, task_idx, total_tasks)
        all_results[task["name"]] = result
        
        # ETA
        total_elapsed = time.time() - start_time
        avg_task_time = total_elapsed / task_idx
        remaining_tasks = total_tasks - task_idx
        eta_seconds = remaining_tasks * avg_task_time
        
        if remaining_tasks > 0:
            print(f"  ⏱️  ETA: {eta_seconds/60:.1f}m ({remaining_tasks} tasks remaining)")
    
    # Summary
    print(f"\n{'='*60}\nSUMMARY\n{'='*60}")
    for task_name, res in all_results.items():
        tr = res["test_results"]["validated_grokken"]["tests"]
        passed = sum(1 for v in tr.values() if v == "PASS")
        print(f"{task_name}: {passed}/{len(tr)} passed")
    
    total_time = time.time() - start_time
    print(f"\nTotal time: {total_time/60:.1f}m")
