#!/usr/bin/env python3
# Manual task decomposition by Claude, execution by small model
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *

# More granular decomposition (7 steps)
PARKING_STEPS = [
    {
        "instruction": "Parse time strings. Write a helper function that takes a time string like '09:30' and returns hour and minute as separate integers.",
        "grokken": "parse-time, HH:MM, split-string, hour-minute, helper-function"
    },
    {
        "instruction": "Convert times to total minutes. Write code to convert both entry and exit times to total minutes from midnight (e.g., 09:30 = 570 minutes).",
        "grokken": "time-to-minutes, minutes-from-midnight, conversion, total-time"
    },
    {
        "instruction": "Calculate duration and round up. Subtract entry minutes from exit minutes, convert to hours, and apply ceiling/round-up logic for fractional hours.",
        "grokken": "duration, subtract-times, round-up, ceiling-division, hours"
    },
    {
        "instruction": "Define vehicle rates. Create a lookup structure for: car=2, motorcycle=1, truck=3 (dollars per hour).",
        "grokken": "vehicle-rates, price-lookup, base-cost, rate-map"
    },
    {
        "instruction": "Determine if night discount applies. Check if the parking session qualifies for night pricing (exit hour is in night window). Consider what hours count as 'night'.",
        "grokken": "night-check, time-window, discount-eligibility, hour-range"
    },
    {
        "instruction": "Calculate base fee. Multiply duration (hours) by vehicle rate to get initial cost before discounts.",
        "grokken": "base-fee, multiply, hours-times-rate, initial-cost"
    },
    {
        "instruction": "Apply discounts. For motorcycles, subtract first hour if applicable. For night parking, apply 50% discount. Handle cases where both might apply.",
        "grokken": "apply-discounts, motorcycle-free, night-discount, final-price"
    },
    {
        "instruction": "Write complete function. Combine all steps into calculate_parking_fee(entry_time, exit_time, vehicle_type) that returns the final fee.",
        "grokken": "integrate-all, complete-function, return-float, parking-fee"
    },
]

# Simpler example for testing
TIP_CALCULATOR_STEPS = [
    {
        "instruction": "Write a Python dictionary mapping each service level to its percentage: poor->0.10, good->0.15, excellent->0.20",
        "grokken": "service-map, poor-10%, good-15%, excellent-20%, dictionary"
    },
    {
        "instruction": "Write the formula: tip = bill × service_percentage",
        "grokken": "multiply, bill, percentage, calculate-tip"
    },
    {
        "instruction": "Show how to round the tip to 2 decimal places using round(tip, 2)",
        "grokken": "round, two-decimals, round-function, result"
    },
    {
        "instruction": "Write the complete Python function with signature: calculate_tip(bill: float, service: str) -> float. Include all logic from previous steps. Code only, no explanation.",
        "grokken": "function, implement, signature, complete-code"
    },
]

def run_manual_task():
    """Execute manually decomposed task."""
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
    
    print(f"🧠 MANUAL GROKKEN TEST")
    print(f"   Claude decomposes → gemma3n:e2b executes\n")
    
    print("="*60)
    print(f"TASK: {task['name']}")
    print("="*60)
    
    steps = []
    grokken_outputs = []
    
    for i, step_def in enumerate(PARKING_STEPS):
        print(f"\n[Step {i+1}/{len(TIP_CALCULATOR_STEPS)}]")
        print(f"  Grokken: [{step_def['grokken']}]")
        
        # Build prompt
        if i == 0:
            prompt = f"TASK: {task['description']}\n\nSTEP: {step_def['instruction']}"
        else:
            prompt = f"TASK: {task['description']}\n\nPREVIOUS OUTPUT: {grokken_outputs[-1]}\n\nNEXT STEP: {step_def['instruction']}"
        
        # Execute with model
        messages = [
            {"role": "system", "content": "You are a helpful coding assistant. Be concise and follow instructions precisely."},
            {"role": "user", "content": prompt}
        ]
        
        raw = chat(messages, temperature=0.2)
        thinking, answer = split_thinking(raw)
        
        # For execution, we only care about the answer (thinking is just overhead)
        steps.append({"thinking": thinking, "answer": answer})
        grokken_outputs.append(answer if answer else raw)  # Fallback to raw if split failed
        
        print(f"  Output: {len(answer.split())}w")
        print(f"  Preview: {answer[:100]}...")
    
    # Test
    print("\n" + "="*60)
    print("TESTING")
    print("="*60)
    
    code = extract_code(steps[-1]["answer"])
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
    success = run_manual_task()
    sys.exit(0 if success else 1)
