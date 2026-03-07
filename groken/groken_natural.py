#!/usr/bin/env python3
# Natural language decomposition (no grokkenization)
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *

# Natural language steps - more granular but still verbose
NATURAL_STEPS = [
    "Step 1: Write a helper function that parses a time string in HH:MM format (like '09:30') and extracts the hour and minute as separate integer values. Use string splitting on the colon character.",
    "Step 2: Write code that converts a time in hours and minutes into total minutes from midnight. For example, 09:30 would be 9*60 + 30 = 570 minutes. Do this for both entry and exit times.",
    "Step 3: Calculate the parking duration by subtracting entry minutes from exit minutes. Then convert the result back to hours. Apply ceiling logic to round UP to the nearest whole hour - so 2.5 hours becomes 3 hours.",
    "Step 4: Create a dictionary or mapping structure that stores the base rate for each vehicle type: cars are $2 per hour, motorcycles are $1 per hour, and trucks are $3 per hour.",
    "Step 5: Write logic to determine if the parking qualifies for the night discount. The night window includes times before 8:00 AM or after 6:00 PM (18:00). Check if the exit time falls in this range.",
    "Step 6: Calculate the base parking fee by multiplying the number of hours parked by the vehicle's base rate. This gives you the cost before any discounts are applied.",
    "Step 7: Apply the discount rules. First, if the vehicle is a motorcycle, the first hour should be free (subtract one hour's cost if duration is at least 1 hour). Second, if night discount applies, reduce the fee by 50%. Consider cases where both discounts might apply.",
    "Step 8: Write the complete calculate_parking_fee function that takes entry_time, exit_time, and vehicle_type as string parameters and returns the final parking fee as a float. Integrate all the logic from the previous steps.",
]

def run_natural_task():
    """Execute task with natural language steps."""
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
            ('calculate_parking_fee("09:00", "10:30", "motorcycle")', 0.0),
            ('calculate_parking_fee("19:00", "21:00", "car")', 2.0),
        ]
    }
    
    print(f"🧠 NATURAL LANGUAGE DECOMPOSITION")
    print(f"   Plain English steps → gemma3n:e2b\n")
    
    print("="*60)
    print(f"TASK: {task['name']}")
    print("="*60)
    
    outputs = []
    
    for i, step_instruction in enumerate(NATURAL_STEPS):
        print(f"\n[Step {i+1}/{len(NATURAL_STEPS)}]")
        print(f"  {step_instruction[:70]}...")
        
        # Build prompt
        if i == 0:
            prompt = f"TASK: {task['description']}\n\n{step_instruction}"
        else:
            prompt = f"TASK: {task['description']}\n\nPREVIOUS OUTPUT:\n{outputs[-1]}\n\n{step_instruction}"
        
        messages = [
            {"role": "system", "content": "You are a helpful Python coding assistant."},
            {"role": "user", "content": prompt}
        ]
        
        raw = chat(messages, temperature=0.2)
        thinking, answer = split_thinking(raw)
        
        outputs.append(answer if answer else raw)
        print(f"  Output: {len((answer if answer else raw).split())}w")
    
    # Test
    print("\n" + "="*60)
    print("TESTING")
    print("="*60)
    
    code = extract_code(outputs[-1])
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
    success = run_natural_task()
    sys.exit(0 if success else 1)
