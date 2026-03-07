#!/usr/bin/env python3
# Fast Grokken - Skip control, use fast compression, only grokken-A
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *

def run_fast_grokken_task(task: dict, step_list: list, task_idx: int, total_tasks: int):
    """Run grokken-only (no control, no drift)."""
    import time
    task_start = time.time()
    
    print(f"\n{'='*60}")
    print(f"TASK {task_idx}/{total_tasks}: {task['name']} ({len(step_list)} steps)")
    print(f"{'='*60}")
    
    # ── INITIAL STEP (no compression for step 1) ───────────
    print("\n[GROKKEN-ONLY]")
    history = []
    steps = []
    grokken_tokens = []
    
    # Step 1: normal (no grokken input)
    step_prompt = step_list[0]
    thinking, answer = llm_step_control(task["description"], step_prompt, [])
    steps.append({"thinking": thinking, "answer": answer})
    print(f"  [grokken] step 1/{len(step_list)} — think:{len(thinking.split())}w answer:{len(answer.split())}w")
    
    # Compress step 1
    tokens, sim = grokkenize(answer)
    grokken_tokens.append(tokens)
    ratio = len(answer.split()) / max(len(tokens.split(",")), 1)
    print(f"    compress: sim={sim:.3f}  {ratio:.1f}x → [{tokens}]")
    
    # Steps 2-N: use grokken
    for i in range(1, len(step_list)):
        step_prompt = (
            f"You have these compressed semantic tokens from the previous step: "
            f"[{grokken_tokens[i-1]}] "
            f"Now continue to: {step_list[i]}"
        )
        trimmed_history = trim_history(history, 1) if history else []
        
        messages = [
            {"role": "system", "content": f"You are solving this programming task: {task['description']}"},
            *trimmed_history,
            {"role": "user", "content": step_prompt},
        ]
        raw = chat(messages)
        thinking, answer = split_thinking(raw)
        
        steps.append({"thinking": thinking, "answer": answer})
        history += [
            {"role": "user", "content": step_prompt},
            {"role": "assistant", "content": answer},
        ]
        print(f"  [grokken] step {i+1}/{len(step_list)} — think:{len(thinking.split())}w answer:{len(answer.split())}w")
        
        # Compress if not last step
        if i < len(step_list) - 1:
            tokens, sim = grokkenize(answer)
            grokken_tokens.append(tokens)
            ratio = len(answer.split()) / max(len(tokens.split(",")), 1)
            print(f"    compress: sim={sim:.3f}  {ratio:.1f}x → [{tokens}]")
    
    # ── TESTS ────────────────────────────────────────
    print("\n[TESTS]")
    code = extract_code(steps[-1]["answer"])
    test_res = run_tests(code, task)
    passed = sum(1 for v in test_res.values() if v == "PASS")
    print(f"  grokken: {passed}/{len(test_res)} passed")
    
    for expr, result in test_res.items():
        if result != "PASS":
            print(f"    ❌ {expr}: {result}")
    
    task_elapsed = time.time() - task_start
    print(f"\n  ✅ Task {task_idx}/{total_tasks} complete in {task_elapsed/60:.1f}m")
    
    return {
        "steps": steps,
        "grokken_tokens": grokken_tokens,
        "test_results": {"grokken": {"code": code, "tests": test_res}},
    }

if __name__ == "__main__":
    import time
    all_results = {}
    start_time = time.time()
    
    # Run 4 medium tasks sequentially
    tasks_to_run = MEDIUM_TASKS[0:4]
    total_tasks = len(tasks_to_run)
    
    print(f"🧠 FAST GROKKEN: {total_tasks} tasks, 4 steps each")
    print(f"   Model: {CHAT_MODEL}")
    print(f"   Compression: {COMPRESS_MODEL}\n")
    
    for task_idx, task in enumerate(tasks_to_run, 1):
        result = run_fast_grokken_task(task, MEDIUM_STEPS, task_idx, total_tasks)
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
        tr = res["test_results"]["grokken"]["tests"]
        passed = sum(1 for v in tr.values() if v == "PASS")
        print(f"{task_name}: {passed}/{len(tr)} passed")
    
    total_time = time.time() - start_time
    print(f"\nTotal time: {total_time/60:.1f}m")
