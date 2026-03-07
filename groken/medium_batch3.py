#!/usr/bin/env python3
# Medium Batch 1: Tasks 0-1
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *

if __name__ == "__main__":
    import time
    all_results = {}
    start_time = time.time()
    
    batch_tasks = MEDIUM_TASKS[4:6]
    all_task_list = [(t, MEDIUM_STEPS) for t in batch_tasks]
    total_tasks = len(all_task_list)
    
    print(f"🧠 MEDIUM BATCH 3: Running tasks 5-6 ({total_tasks} tasks, 4 steps each)\n")
    
    for task_idx, (task, step_list) in enumerate(all_task_list, 1):
        result = process_task(task, step_list, task_idx, total_tasks)
        all_results[task["name"]] = result
        
        total_elapsed = time.time() - start_time
        avg_task_time = total_elapsed / task_idx
        remaining_tasks = total_tasks - task_idx
        eta_seconds = remaining_tasks * avg_task_time
        
        if remaining_tasks > 0:
            print(f"  ⏱️  ETA: {eta_seconds/60:.1f}m ({remaining_tasks} tasks remaining)")
    
    print(f"\n{'='*60}\nMEDIUM BATCH 3 SUMMARY\n{'='*60}")
    for task_name, res in all_results.items():
        print(f"\n{task_name}:")
        for chain in ["control", "grokken_A", "grokken_B"]:
            tr = res["test_results"][chain]["tests"]
            passed = sum(1 for v in tr.values() if v == "PASS")
            print(f"  {chain}: {passed}/{len(tr)} tests passed", end="")
            
            if chain != "control":
                key = "drifts_A" if chain == "grokken_A" else "drifts_B"
                if res[key]:
                    avg_think = np.mean([d["d_think"] for d in res[key] if d["d_think"] is not None])
                    avg_answer = np.mean([d["d_answer"] for d in res[key]])
                    avg_latent = np.mean([d["latent"] for d in res[key] if d["latent"] is not None])
                    print(f"  | avg drift: think={avg_think:.3f}  answer={avg_answer:.3f}  latent={avg_latent:+.3f}", end="")
            print()
