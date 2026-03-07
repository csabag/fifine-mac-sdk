#!/usr/bin/env python3
# Baseline: Just give gemma3n the task directly, no decomposition
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *

def run_baseline_task():
    """Execute task without decomposition."""
    import time
    task_start = time.time()
    
    task = {
        "name": "parking_fee_calculator",
        "description": """Implement calculate_parking_fee(entry_time: str, exit_time: str, vehicle_type: str) -> float.
Rules:
- Base rate: $2/hour for cars, $1/hour for motorcycles, $3/hour for trucks
- First hour free for motorcycles only
- After 6pm or before 8am: 50% discount on all rates
- Round up to nearest hour (2h 10min = 3 hours)
- Times in 24h format "HH:MM", assume same day
Example: car parked 09:00 to 11:30 = 3 hours × $2 = $6""",
        "test_cases": [
            ('calculate_parking_fee("09:00", "11:30", "car")', 6.0),
            ('calculate_parking_fee("09:00", "10:30", "motorcycle")', 0.0),  # First hour free
            ('calculate_parking_fee("19:00", "21:00", "car")', 2.0),  # Night discount
        ]
    }
    
    print(f"🧠 BASELINE TEST (NO DECOMPOSITION)")
    print(f"   Raw task → gemma3n:e2b\n")
    
    print("="*60)
    print(f"TASK: {task['name']}")
    print("="*60)
    
    # Single prompt with full task
    prompt = f"""{task['description']}

Write the complete Python function. Include all the logic to handle the rules above.
Provide ONLY the function code, no explanation."""
    
    messages = [
        {"role": "system", "content": "You are a Python coding assistant. Write clean, correct code."},
        {"role": "user", "content": prompt}
    ]
    
    print("\n[Generating solution...]")
    raw = chat(messages, temperature=0.2)
    thinking, answer = split_thinking(raw)
    
    print(f"\nOutput: {len(answer.split())}w")
    
    # Test
    print("\n" + "="*60)
    print("TESTING")
    print("="*60)
    
    code = extract_code(answer if answer else raw)
    test_res = run_tests(code, task)
    passed = sum(1 for v in test_res.values() if v == "PASS")
    
    print(f"Result: {passed}/{len(test_res)} passed")
    for expr, result in test_res.items():
        status = "✅" if result == "PASS" else "❌"
        print(f"  {status} {expr}: {result}")
    
    elapsed = time.time() - task_start
    print(f"\nCompleted in {elapsed:.1f}s")
    
    return passed == len(test_res)

if __name__ == "__main__":
    success = run_baseline_task()
    sys.exit(0 if success else 1)
