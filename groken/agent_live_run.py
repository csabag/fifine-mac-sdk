#!/usr/bin/env python3
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *
import time

task = {
    "name": "parking_fee_calculator",
    "description": """Implement calculate_parking_fee(entry_time: str, exit_time: str, vehicle_type: str) -> float.
Rules:
- Base rate: $2/hour for cars, $1/hour for motorcycles, $3/hour for trucks
- First hour free for motorcycles only
- After 6pm or before 8am: 50% discount on all rates
- Round up to nearest hour (2h 10min = 3 hours)
- Times in 24h format "HH:MM", assume same day""",
    "test_cases": [
        ('calculate_parking_fee("09:00", "11:30", "car")', 6.0),
        ('calculate_parking_fee("09:00", "10:30", "motorcycle")', 0.0),
        ('calculate_parking_fee("19:00", "21:00", "car")', 2.0),
    ]
}

steps = [
    {"inst": "Write parse_time(s) that splits 'HH:MM' on ':' and returns (int(hour), int(minute))", "grok": "parse, split-colon, string-to-int, tuple, HH:MM"},
    {"inst": "Convert both times to minutes from midnight using hour*60 + minute", "grok": "minutes-from-midnight, hour*60+minute, entry-exit, conversion"},
    {"inst": "Calculate (exit_min - entry_min), convert to hours, use math.ceil for round-up", "grok": "duration, subtract, divide-60, math.ceil, round-up"},
    {"inst": "Create dict: {'car': 2.0, 'motorcycle': 1.0, 'truck': 3.0}", "grok": "rate-dict, car-2, motorcycle-1, truck-3, lookup"},
    {"inst": "Check if exit_hour >= 18 OR exit_hour < 8, store boolean is_night", "grok": "night-flag, exit-hour, OR-logic, 18-or-8, boolean"},
    {"inst": "fee = duration_hours * rate[vehicle_type]", "grok": "base-fee, multiply, hours*rate, before-discounts"},
    {"inst": "If motorcycle AND hours>=1: fee -= rate. Then if is_night: fee *= 0.5", "grok": "discounts, motorcycle-subtract, night-half, order-matters, conditional"},
    {"inst": "Combine all into calculate_parking_fee, return round(fee, 2)", "grok": "integrate, complete, return-float, round-2-decimals"},
]

print("🤖 AGENT-DRIVEN DECOMPOSITION (LIVE)")
print("="*60)
outputs = []
start = time.time()

for i, step in enumerate(steps):
    print(f"\n[Step {i+1}/8]")
    print(f"  Grokken: [{step['grok']}]")
    
    if i == 0:
        prompt = f"TASK: {task['description']}\n\nSTEP: {step['inst']}\nGROKKEN: {step['grok']}\n\nWrite code:"
    else:
        prompt = f"TASK: {task['description']}\n\nPREVIOUS:\n{outputs[-1]}\n\nNEXT: {step['inst']}\nGROKKEN: {step['grok']}\n\nContinue:"
    
    msgs = [
        {"role": "system", "content": "You are a Python coding assistant. Write clean, precise code."},
        {"role": "user", "content": prompt}
    ]
    
    raw = chat(msgs, temperature=0.2)
    _, answer = split_thinking(raw)
    output = answer if answer else raw
    outputs.append(output)
    print(f"  Output: {len(output.split())}w")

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

elapsed = time.time() - start
print(f"\nCompleted in {elapsed:.1f}s")
sys.exit(0 if passed == 3 else 1)
