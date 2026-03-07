#!/usr/bin/env python3
# Genuinely novel problems - not standard algorithm tasks
import sys
sys.path.insert(0, '/Users/csabag/clawd/groken')
from groken import *
from groken_meta import run_meta_grokken_task

# Simple novel task to test streaming
NOVEL_TASKS = [
    {
        "name": "tip_calculator",
        "description": """Implement calculate_tip(bill: float, service: str) -> float.
Rules:
- "poor" service: 10% tip
- "good" service: 15% tip  
- "excellent" service: 20% tip
- Round to 2 decimal places
Example: bill=50.00, service="good" -> 7.50""",
        "test_cases": [
            ('calculate_tip(50.0, "good")', 7.50),
            ('calculate_tip(100.0, "excellent")', 20.00),
            ('calculate_tip(25.0, "poor")', 2.50),
        ]
    },
    {
        "name": "badge_access_validator",
        "description": """Implement can_access(badge_level: int, day: str, hour: int, zone: str) -> bool.
Access rules:
- Zone A: Level 1+ anytime
- Zone B: Level 2+ on weekdays 8-18h, Level 3+ anytime
- Zone C: Level 3+ weekdays only, any hour
- Zone D: Level 4+ only, never on Fridays
- Level 5 can access anywhere, anytime
Days: "Monday", "Tuesday", etc.""",
        "test_cases": [
            ('can_access(1, "Monday", 10, "A")', True),
            ('can_access(2, "Monday", 10, "B")', True),
            ('can_access(2, "Monday", 20, "B")', False),  # Outside hours
            ('can_access(3, "Saturday", 10, "C")', False),  # Weekday only
            ('can_access(5, "Friday", 23, "D")', True),  # Level 5 override
        ]
    },
    {
        "name": "recipe_scaler",
        "description": """Implement scale_recipe(ingredients: dict, servings_from: int, servings_to: int) -> dict.
Rules:
- Scale all quantities proportionally
- Round to 2 decimals
- Eggs: must be whole numbers (round up)
- Salt/pepper: minimum 0.25, maximum 2.0 (clamp after scaling)
- Butter: must be in increments of 0.5 (round to nearest)
Example: {"flour": 2.0, "eggs": 3, "salt": 0.5} from 4 to 6 servings
  -> {"flour": 3.0, "eggs": 5, "salt": 0.75}""",
        "test_cases": [
            ('scale_recipe({"flour": 2.0, "eggs": 3}, 4, 6)', {"flour": 3.0, "eggs": 5}),
            ('scale_recipe({"salt": 1.0}, 4, 2)', {"salt": 0.5}),
            ('scale_recipe({"butter": 1.0}, 4, 3)', {"butter": 1.0}),  # 0.75 -> 1.0 (nearest 0.5)
        ]
    },
]

if __name__ == "__main__":
    import time
    all_results = {}
    start_time = time.time()
    
    tasks_to_run = NOVEL_TASKS
    total_tasks = len(tasks_to_run)
    
    print(f"🧠 NOVEL PROBLEMS: {total_tasks} tasks (7 grokken steps)")
    print(f"   These are NOT standard algorithm problems!")
    print(f"   Testing actual multi-step reasoning\n")
    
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
    total_passed = 0
    total_tests = 0
    for task_name, res in all_results.items():
        tr = res["test_results"]["meta_grokken"]["tests"]
        passed = sum(1 for v in tr.values() if v == "PASS")
        total = len(tr)
        total_passed += passed
        total_tests += total
        print(f"{task_name}: {passed}/{total} passed")
    
    print(f"\nOverall: {total_passed}/{total_tests} ({100*total_passed/total_tests:.0f}%)")
    total_time = time.time() - start_time
    print(f"Total: {total_time/60:.1f}m")
