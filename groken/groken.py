import os
import re
import numpy as np
from ollama import Client

client = Client(host="http://localhost:11434")

# ── CONFIG ──────────────────────────────────────────────────────────────────────

CHAT_MODEL = "gemma3n:e2b"
COMPRESS_MODEL = "gemma3n:e2b"  # Use same model for compression to avoid memory pressure
EMBED_MODEL = "nomic-embed-text"
SIMILARITY_THRESHOLD = 0.85
GROKKEN_TOKEN_COUNT = 10
MAX_HISTORY_STEPS = 2  # Keep only last N steps in history to prevent context overflow

# Simple 3-step tasks for validation
SIMPLE_STEPS = [
    "Understand the problem and identify inputs/outputs.",
    "Write the core algorithm logic.",
    "Implement the final Python function.",
]

# Medium 4-step tasks
MEDIUM_STEPS = [
    "Understand the problem, inputs, outputs, and key edge cases.",
    "Choose your algorithm approach and justify it.",
    "Write pseudocode for the solution.",
    "Implement the final Python function.",
]

HARD_TASKS = [
    {
        "name": "lru_cache",
        "description": "Implement an LRU (Least Recently Used) cache with get(key) and put(key, value). Capacity is 3. get() returns -1 if not found. When capacity exceeded, evict least recently used.",
        "test_cases": [
            ('c = LRUCache(); c.put(1,"a"); c.put(2,"b"); c.put(3,"c"); c.get(1)', "a"),
            ('c = LRUCache(); c.put(1,"a"); c.put(2,"b"); c.put(3,"c"); c.put(4,"d"); c.get(2)', -1),
            ('c = LRUCache(); c.put(1,"a"); c.get(1); c.put(2,"b"); c.put(3,"c"); c.put(4,"d"); c.get(1)', "a"),
        ]
    },
    {
        "name": "word_ladder_length",
        "description": "Implement word_ladder_length(start: str, end: str, word_list: list[str]) -> int. Find shortest transformation sequence length from start to end, changing one letter at a time, using only words in word_list. Return 0 if impossible.",
        "test_cases": [
            ('word_ladder_length("hit", "cog", ["hot","dot","dog","lot","log","cog"])', 5),
            ('word_ladder_length("hit", "cog", ["hot","dot","dog","lot","log"])', 0),
            ('word_ladder_length("a", "c", ["a","b","c"])', 2),
        ]
    },
    {
        "name": "interval_merge",
        "description": "Implement merge_intervals(intervals: list[tuple]) -> list[tuple] that merges overlapping intervals. Input: [(1,3),(2,6),(8,10),(15,18)]. Output: [(1,6),(8,10),(15,18)]",
        "test_cases": [
            ('merge_intervals([(1,3),(2,6),(8,10),(15,18)])', [(1,6),(8,10),(15,18)]),
            ('merge_intervals([(1,4),(4,5)])', [(1,5)]),
            ('merge_intervals([(1,4),(2,3)])', [(1,4)]),
        ]
    },
    {
        "name": "expression_evaluator",
        "description": "Implement evaluate(expr: str) -> int that evaluates a simple arithmetic expression with +, -, *, / and parentheses. Example: '2*(3+4)' -> 14",
        "test_cases": [
            ('evaluate("2+3*4")', 14),
            ('evaluate("(2+3)*4")', 20),
            ('evaluate("10-2*3")', 4),
            ('evaluate("2*(3+4)")', 14),
        ]
    },
    {
        "name": "topological_sort",
        "description": "Implement topological_sort(n: int, edges: list[tuple]) -> list that returns a valid topological ordering of nodes 0..n-1 given directed edges, or [] if cycle exists.",
        "test_cases": [
            ('topological_sort(4, [(0,1),(0,2),(1,3),(2,3)])', [0,1,2,3]),
            ('topological_sort(2, [(0,1),(1,0)])', []),
            ('topological_sort(3, [(0,1),(1,2)])', [0,1,2]),
        ]
    },
]

MEDIUM_TASKS = [
    {
        "name": "flatten_list",
        "description": "Implement flatten_list(nested: list) -> list that flattens a nested list one level deep.",
        "test_cases": [
            ('flatten_list([[1,2],[3,4]])', [1,2,3,4]),
            ('flatten_list([[1],[2],[3]])', [1,2,3]),
            ('flatten_list([])', []),
            ('flatten_list([[],[1,2]])', [1,2]),
        ]
    },
    {
        "name": "fibonacci",
        "description": "Implement fibonacci(n: int) -> int that returns the nth Fibonacci number (0-indexed).",
        "test_cases": [
            ('fibonacci(0)', 0),
            ('fibonacci(1)', 1),
            ('fibonacci(5)', 5),
            ('fibonacci(10)', 55),
        ]
    },
    {
        "name": "rotate_list",
        "description": "Implement rotate_list(lst: list, k: int) -> list that rotates the list k positions to the right.",
        "test_cases": [
            ('rotate_list([1,2,3,4,5], 2)', [4,5,1,2,3]),
            ('rotate_list([1,2,3], 0)', [1,2,3]),
            ('rotate_list([1,2,3], 4)', [3,1,2]),
            ('rotate_list([], 5)', []),
        ]
    },
    {
        "name": "binary_search",
        "description": "Implement binary_search(arr: list, target: int) -> int that returns the index of target in sorted array, or -1 if not found.",
        "test_cases": [
            ('binary_search([1,2,3,4,5], 3)', 2),
            ('binary_search([1,2,3,4,5], 6)', -1),
            ('binary_search([1], 1)', 0),
            ('binary_search([], 1)', -1),
        ]
    },
    {
        "name": "group_by_length",
        "description": "Implement group_by_length(words: list[str]) -> dict that groups words by their length.",
        "test_cases": [
            ('group_by_length(["a","bb","ccc","dd"])', {1: ["a"], 2: ["bb","dd"], 3: ["ccc"]}),
            ('group_by_length([])', {}),
            ('group_by_length(["hi"])', {2: ["hi"]}),
        ]
    },
    {
        "name": "longest_common_prefix",
        "description": "Implement longest_common_prefix(strs: list[str]) -> str that finds the longest common prefix among strings.",
        "test_cases": [
            ('longest_common_prefix(["flower","flow","flight"])', "fl"),
            ('longest_common_prefix(["dog","racecar","car"])', ""),
            ('longest_common_prefix([""])', ""),
            ('longest_common_prefix(["alone"])', "alone"),
        ]
    },
    {
        "name": "merge_dicts",
        "description": "Implement merge_dicts(d1: dict, d2: dict) -> dict that merges two dicts, with d2 values taking precedence on conflicts.",
        "test_cases": [
            ('merge_dicts({"a":1,"b":2}, {"b":3,"c":4})', {"a":1,"b":3,"c":4}),
            ('merge_dicts({}, {"a":1})', {"a":1}),
            ('merge_dicts({"a":1}, {})', {"a":1}),
        ]
    },
    {
        "name": "valid_parentheses",
        "description": "Implement valid_parentheses(s: str) -> bool that checks if parentheses are balanced (supports ()[]{}).",
        "test_cases": [
            ('valid_parentheses("()")', True),
            ('valid_parentheses("()[]{}")', True),
            ('valid_parentheses("(]")', False),
            ('valid_parentheses("")', True),
        ]
    },
]

SIMPLE_TASKS = [
    {
        "name": "reverse_string",
        "description": "Implement reverse_string(s: str) -> str that reverses a string.",
        "test_cases": [
            ('reverse_string("hello")', "olleh"),
            ('reverse_string("")', ""),
            ('reverse_string("a")', "a"),
        ]
    },
    {
        "name": "is_palindrome",
        "description": "Implement is_palindrome(s: str) -> bool that checks if a string is a palindrome (case-insensitive, ignore spaces).",
        "test_cases": [
            ('is_palindrome("racecar")', True),
            ('is_palindrome("hello")', False),
            ('is_palindrome("A man a plan a canal Panama")', True),
            ('is_palindrome("")', True),
        ]
    },
    {
        "name": "sum_list",
        "description": "Implement sum_list(numbers: list) -> int that returns the sum of all numbers in a list.",
        "test_cases": [
            ('sum_list([1, 2, 3, 4])', 10),
            ('sum_list([])', 0),
            ('sum_list([5])', 5),
            ('sum_list([-1, 1])', 0),
        ]
    },
    {
        "name": "find_max",
        "description": "Implement find_max(numbers: list) -> int that returns the maximum number in a list.",
        "test_cases": [
            ('find_max([1, 5, 3, 9, 2])', 9),
            ('find_max([10])', 10),
            ('find_max([-5, -1, -10])', -1),
        ]
    },
    {
        "name": "count_vowels",
        "description": "Implement count_vowels(s: str) -> int that counts vowels (a,e,i,o,u) in a string (case-insensitive).",
        "test_cases": [
            ('count_vowels("hello")', 2),
            ('count_vowels("AEIOU")', 5),
            ('count_vowels("xyz")', 0),
            ('count_vowels("")', 0),
        ]
    },
    {
        "name": "remove_duplicates",
        "description": "Implement remove_duplicates(lst: list) -> list that removes duplicate elements while preserving order.",
        "test_cases": [
            ('remove_duplicates([1, 2, 2, 3, 1])', [1, 2, 3]),
            ('remove_duplicates([])', []),
            ('remove_duplicates([1, 1, 1])', [1]),
        ]
    },
    {
        "name": "factorial",
        "description": "Implement factorial(n: int) -> int that returns n! (n factorial).",
        "test_cases": [
            ('factorial(5)', 120),
            ('factorial(0)', 1),
            ('factorial(1)', 1),
            ('factorial(3)', 6),
        ]
    },
    {
        "name": "is_even",
        "description": "Implement is_even(n: int) -> bool that returns True if n is even, False otherwise.",
        "test_cases": [
            ('is_even(4)', True),
            ('is_even(7)', False),
            ('is_even(0)', True),
            ('is_even(-2)', True),
        ]
    },
    {
        "name": "capitalize_words",
        "description": "Implement capitalize_words(s: str) -> str that capitalizes the first letter of each word.",
        "test_cases": [
            ('capitalize_words("hello world")', "Hello World"),
            ('capitalize_words("python programming")', "Python Programming"),
            ('capitalize_words("")', ""),
        ]
    },
    {
        "name": "list_intersection",
        "description": "Implement list_intersection(a: list, b: list) -> list that returns elements common to both lists.",
        "test_cases": [
            ('sorted(list_intersection([1,2,3], [2,3,4]))', [2, 3]),
            ('list_intersection([1,2], [3,4])', []),
            ('sorted(list_intersection([5,5,6], [5,7]))', [5]),
        ]
    },
]

TASKS = [
    {
        "name": "anagram_groups",
        "description": "Implement anagram_groups(words: list[str]) -> dict that groups words by anagram family. Key = sorted letters, value = list of matching words.",
        "test_cases": [
            ('anagram_groups(["eat","tea","tan","ate","nat","bat"])', {"aet": ["eat","tea","ate"], "ant": ["tan","nat"], "abt": ["bat"]}),
            ('anagram_groups([])', {}),
            ('anagram_groups(["a"])', {"a": ["a"]}),
            ('anagram_groups(["abc","abc"])', {"abc": ["abc","abc"]}),
        ]
    },
    {
        "name": "run_length_encode",
        "description": "Implement run_length_encode(s: str) -> str. Compress consecutive identical characters. E.g. 'aaabbc' -> '3a2b1c'.",
        "test_cases": [
            ('run_length_encode("aaabbc")', "3a2b1c"),
            ('run_length_encode("")', ""),
            ('run_length_encode("a")', "1a"),
            ('run_length_encode("abcd")', "1a1b1c1d"),
            ('run_length_encode("aaaa")', "4a"),
        ]
    },
    {
        "name": "merge_sorted_lists",
        "description": "Implement merge_sorted_lists(a: list, b: list) -> list that merges two sorted lists in O(n+m) without using sort().",
        "test_cases": [
            ('merge_sorted_lists([1,3,5],[2,4,6])', [1,2,3,4,5,6]),
            ('merge_sorted_lists([],[1,2,3])', [1,2,3]),
            ('merge_sorted_lists([1,2,3],[])', [1,2,3]),
            ('merge_sorted_lists([1,1,2],[1,3])', [1,1,1,2,3]),
            ('merge_sorted_lists([5],[1,2,3,4])', [1,2,3,4,5]),
        ]
    },
]

STEPS = [
    "Restate the problem clearly in your own words. What exactly needs to be built?",
    "List all inputs, outputs, constraints, and edge cases you must handle.",
    "Choose your algorithm and high-level approach. Justify why.",
    "Write detailed pseudocode for the core logic.",
    "Translate pseudocode into working Python code (first draft).",
    "Review your code for edge cases and bugs. Fix any issues found.",
    "Write the final clean Python implementation only. No explanation, just the function.",
]

# ── THINKING EXTRACTION ──────────────────────────────────────────────────────────

def split_thinking(raw: str) -> tuple[str, str]:
    """Split Qwen3 output into (thinking, answer) parts."""
    think_match = re.search(r"<think>(.*?)</think>", raw, re.DOTALL)
    thinking = think_match.group(1).strip() if think_match else ""
    answer = re.sub(r"<think>.*?</think>", "", raw, flags=re.DOTALL).strip()
    return thinking, answer

# ── EMBEDDING UTILS ──────────────────────────────────────────────────────────────

def embed(text: str) -> np.ndarray:
    if not text.strip():
        return np.zeros(768)  # nomic-embed-text dimension
    response = client.embeddings(model=EMBED_MODEL, prompt=text)
    return np.array(response["embedding"])

def cosine_sim(a: np.ndarray, b: np.ndarray) -> float:
    norm = np.linalg.norm(a) * np.linalg.norm(b)
    if norm == 0:
        return 0.0
    return float(np.dot(a, b) / norm)

def drift(text_a: str, text_b: str) -> float:
    return 1.0 - cosine_sim(embed(text_a), embed(text_b))

def drift_label(d: float) -> str:
    if d < 0.10:
        return "🟢"
    if d < 0.25:
        return "🟡"
    return "🔴"

# ── LLM CALLS ────────────────────────────────────────────────────────────────────

def trim_history(history: list[dict], max_steps: int) -> list[dict]:
    """Keep only the last max_steps user+assistant pairs to prevent context overflow."""
    if len(history) <= max_steps * 2:
        return history
    return history[-(max_steps * 2):]

def estimate_tokens(messages: list[dict]) -> int:
    """Rough token estimate (4 chars ≈ 1 token)."""
    total_chars = sum(len(m.get("content", "")) for m in messages)
    return total_chars // 4

def chat(messages: list[dict], temperature: float = 0.2) -> str:
    """Raw chat call using generate API, returns full response including <think> tags."""
    est_tokens = estimate_tokens(messages)
    if est_tokens > 6000:
        print(f"    ⚠️ High context: ~{est_tokens} tokens")
    
    # Convert messages to single prompt (workaround for chat API bug)
    prompt_parts = []
    for msg in messages:
        role = msg.get('role', '')
        content = msg.get('content', '')
        if role == 'system':
            prompt_parts.append(f"System: {content}")
        elif role == 'user':
            prompt_parts.append(f"User: {content}")
        elif role == 'assistant':
            prompt_parts.append(f"Assistant: {content}")
    
    prompt = "\n\n".join(prompt_parts) + "\n\nAssistant:"
    
    import sys
    print(f"\n    [STREAMING...]", end="", flush=True)
    
    try:
        full_response = ""
        
        chunk_count = 0
        
        for chunk in client.generate(
            model=CHAT_MODEL,
            prompt=prompt,
            options={
                "temperature": temperature,
                "num_predict": 1000,   # Room for complex code
                "num_ctx": 8192,
            },
            stream=True,
        ):
            chunk_count += 1
            
            # Gemma3n only has response field
            response = getattr(chunk, 'response', '') or ''
            
            if response:
                print(response, end="", flush=True)
                full_response += response
            
            # Progress dots every 100 chars
            if len(full_response) % 100 == 0 and len(full_response) > 0:
                print(".", end="", flush=True)
        
        print(f"\n    [{chunk_count} chunks, {len(full_response)}c]", end="", flush=True)
        
        print(f" {len(full_response)}c")
        sys.stdout.flush()
        return full_response.strip()
    except Exception as e:
        print(f"\n    [ERROR] {e}")
        sys.stdout.flush()
        raise

def llm_step_control(task_desc: str, step_prompt: str, history: list[dict]) -> tuple[str, str]:
    """One control step. Returns (thinking, answer)."""
    messages = [
        {"role": "system", "content": f"You are solving this programming task: {task_desc}"},
        *history,
        {"role": "user", "content": step_prompt},
    ]
    raw = chat(messages)
    return split_thinking(raw)

def llm_step_grokken(task_desc: str, step_idx: int, grokken: str, history: list[dict], step_list: list) -> tuple[str, str]:
    """One grokken step. Returns (thinking, answer)."""
    step_prompt = (
        f"You have these compressed semantic tokens summarising the previous reasoning step: "
        f"[{grokken}] "
        f"Now continue to: {step_list[step_idx]}"
    )
    messages = [
        {"role": "system", "content": f"You are solving this programming task: {task_desc}"},
        *history,
        {"role": "user", "content": step_prompt},
    ]
    raw = chat(messages)
    return split_thinking(raw)

# ── GROKKEN GENERATION ───────────────────────────────────────────────────────────

def extract_keywords(text: str) -> str:
    prompt = (
        f"Summarize the following reasoning step as exactly {GROKKEN_TOKEN_COUNT} "
        "essential keywords or short tokens (1-2 words max each) that capture its "
        "full semantic meaning. Respond ONLY with comma-separated tokens, nothing else. "
        f"TEXT: {text}"
    )
    # Use fast compression model
    resp = client.chat(
        model=COMPRESS_MODEL,
        messages=[{"role": "user", "content": prompt}],
        options={"temperature": 0.2},
    )
    raw = resp["message"]["content"].strip()
    _, answer = split_thinking(raw)
    # strip any accidental prose — keep only comma-separated part
    match = re.search(r"[a-zA-Z][^ ]*(?:,[^ ]*){2,}", answer)
    return match.group(0).strip() if match else answer.strip()

def grokkenize(full_text: str) -> tuple[str, float]:
    """Hybrid: LLM keywords → embedding refinement. Returns (tokens, final_sim)."""
    keywords = extract_keywords(full_text)
    v_full = embed(full_text)
    
    for attempt in range(3):
        v_kw = embed(keywords)
        sim = cosine_sim(v_full, v_kw)
        if sim >= SIMILARITY_THRESHOLD:
            break
        
        prompt = (
            f"These keywords scored {sim:.2f} cosine similarity to the original (target {SIMILARITY_THRESHOLD}). "
            f"Adjust them to better capture the meaning. "
            f"Respond ONLY with comma-separated tokens. "
            f"ORIGINAL: {full_text} CURRENT KEYWORDS: {keywords}"
        )
        # Use fast compression model for refinement
        resp = client.chat(
            model=COMPRESS_MODEL,
            messages=[{"role": "user", "content": prompt}],
            options={"temperature": 0.3},
        )
        raw = resp["message"]["content"].strip()
        _, keywords = split_thinking(raw)
        match = re.search(r"[a-zA-Z][^ ]*(?:,[^ ]*){2,}", keywords)
        if match:
            keywords = match.group(0).strip()
    
    return keywords, cosine_sim(v_full, embed(keywords))

# ── CODE EXTRACTION & TESTING ────────────────────────────────────────────────────

def extract_code(text: str) -> str:
    match = re.search(r"```python\n(.*?)```", text, re.DOTALL)
    if match:
        return match.group(1).strip()
    match = re.search(r"```\n(.*?)```", text, re.DOTALL)
    if match:
        return match.group(1).strip()
    return text.strip()

def run_tests(code: str, task: dict) -> dict:
    namespace = {}
    try:
        exec(code, namespace)
    except Exception as e:
        return {tc[0]: f"EXEC_ERROR: {e}" for tc in task["test_cases"]}
    
    results = {}
    for expr, expected in task["test_cases"]:
        try:
            actual = eval(expr, namespace)
            results[expr] = "PASS" if actual == expected else f"FAIL (got {actual!r})"
        except Exception as e:
            results[expr] = f"ERROR: {e}"
    return results

# ── MAIN EXPERIMENT ──────────────────────────────────────────────────────────────

def run_chain_control(task: dict, step_list: list) -> dict:
    """Run the control chain, return full record."""
    history = []
    steps = []
    
    for i, step_prompt in enumerate(step_list):
        # Trim history to prevent context overflow
        trimmed_history = trim_history(history, MAX_HISTORY_STEPS)
        
        thinking, answer = llm_step_control(task["description"], step_prompt, trimmed_history)
        steps.append({"thinking": thinking, "answer": answer})
        
        # Add to history (but will be trimmed on next iteration)
        history += [
            {"role": "user", "content": step_prompt},
            {"role": "assistant", "content": answer},  # history uses answer only
        ]
        
        print(f"  [control] step {i+1}/{len(step_list)} — think:{len(thinking.split())}w answer:{len(answer.split())}w")
    
    return {"steps": steps}

def run_chain_grokken(task: dict, grokken_tokens: list[str], label: str, step_list: list) -> dict:
    """Run the grokken chain, return full record with drift."""
    history = []
    steps = []
    
    for i, step_prompt in enumerate(step_list):
        # Grokken chains work with compressed tokens from previous step only
        # No need for full history - just keep minimal context
        trimmed_history = trim_history(history, 1)  # Keep only last exchange
        
        if i == 0:
            thinking, answer = llm_step_control(task["description"], step_prompt, trimmed_history)
        else:
            thinking, answer = llm_step_grokken(task["description"], i, grokken_tokens[i-1], trimmed_history, step_list)
        
        steps.append({"thinking": thinking, "answer": answer})
        history += [
            {"role": "user", "content": step_prompt},
            {"role": "assistant", "content": answer},
        ]
        print(f"  [{label}] step {i+1}/{len(step_list)} — think:{len(thinking.split())}w answer:{len(answer.split())}w")
    
    return {"steps": steps}

def compute_drifts(control: dict, grokken: dict) -> list[dict]:
    drifts = []
    for i, (cs, gs) in enumerate(zip(control["steps"], grokken["steps"])):
        d_think = drift(cs["thinking"], gs["thinking"]) if cs["thinking"] and gs["thinking"] else None
        d_answer = drift(cs["answer"], gs["answer"])
        latent = (d_think - d_answer) if d_think is not None else None
        
        drifts.append({
            "step": i + 1,
            "d_think": d_think,
            "d_answer": d_answer,
            "latent": latent,
        })
        
        think_str = f"{d_think:.3f}{drift_label(d_think)}" if d_think is not None else "n/a"
        latent_str = f"{latent:+.3f}" if latent is not None else "n/a"
        print(f"    step {i+1}: think={think_str}  answer={d_answer:.3f}{drift_label(d_answer)}  latent={latent_str}")
    
    return drifts

def process_task(task: dict, step_list: list, task_idx: int, total_tasks: int):
    """Process a single task through all phases."""
    import time
    task_start = time.time()
    
    print(f"\n{'='*60}")
    print(f"TASK {task_idx}/{total_tasks}: {task['name']} ({len(step_list)} steps)")
    print(f"{'='*60}")
    
    # ── CONTROL ──────────────────────────────────────
    print("\n[CONTROL]")
    ctrl = run_chain_control(task, step_list)
    
    # ── GROKKENIZE CONTROL OUTPUTS ───────────────────
    print("\n[GROKKENIZE]")
    grokken_tokens = []
    grokken_sims = []
    for i, step in enumerate(ctrl["steps"]):
        full_text = step["answer"]
        tokens, sim = grokkenize(full_text)
        grokken_tokens.append(tokens)
        grokken_sims.append(sim)
        ratio = len(full_text.split()) / max(len(tokens.split(",")), 1)
        print(f"  step {i+1}: sim={sim:.3f}  {ratio:.1f}x compression")
        print(f"    → [{tokens}]")
    
    # ── GROKKEN CHAINS ───────────────────────────────
    print("\n[GROKKEN-A]")
    gk_a = run_chain_grokken(task, grokken_tokens, "grokken-A", step_list)
    
    print("\n[GROKKEN-B]")
    gk_b = run_chain_grokken(task, grokken_tokens, "grokken-B", step_list)
    
    # ── DRIFT ────────────────────────────────────────
    print("\n[DRIFT — A vs control]")
    drifts_a = compute_drifts(ctrl, gk_a)
    
    print("\n[DRIFT — B vs control]")
    drifts_b = compute_drifts(ctrl, gk_b)
    
    # ── TESTS ────────────────────────────────────────
    print("\n[TESTS]")
    results = {}
    for label, chain in [("control", ctrl), ("grokken_A", gk_a), ("grokken_B", gk_b)]:
        code = extract_code(chain["steps"][-1]["answer"])
        test_res = run_tests(code, task)
        passed = sum(1 for v in test_res.values() if v == "PASS")
        print(f"  {label}: {passed}/{len(test_res)} passed")
        results[label] = {"code": code, "tests": test_res}
    
    task_result = {
        "control": ctrl,
        "grokken_A": gk_a,
        "grokken_B": gk_b,
        "drifts_A": drifts_a,
        "drifts_B": drifts_b,
        "grokken_tokens": grokken_tokens,
        "grokken_sims": grokken_sims,
        "test_results": results,
    }
    
    # Task completion timing
    task_elapsed = time.time() - task_start
    print(f"\n  ✅ Task {task_idx}/{total_tasks} complete in {task_elapsed/60:.1f}m")
    
    return task_result

def run_experiment():
    import time
    all_results = {}
    start_time = time.time()
    
    # Run only simple 3-step tasks
    all_task_list = [(t, SIMPLE_STEPS) for t in SIMPLE_TASKS]
    # all_task_list = [(t, SIMPLE_STEPS) for t in SIMPLE_TASKS] + [(t, STEPS) for t in TASKS]  # Uncomment to include 7-step tasks
    total_tasks = len(all_task_list)
    
    for task_idx, (task, step_list) in enumerate(all_task_list, 1):
        result = process_task(task, step_list, task_idx, total_tasks)
        all_results[task["name"]] = result
        
        # ETA calculation
        total_elapsed = time.time() - start_time
        avg_task_time = total_elapsed / task_idx
        remaining_tasks = total_tasks - task_idx
        eta_seconds = remaining_tasks * avg_task_time
        
        if remaining_tasks > 0:
            print(f"  ⏱️  ETA: {eta_seconds/60:.1f}m ({remaining_tasks} tasks remaining)")
    
    # ── SUMMARY ──────────────────────────────────────────────────
    print(f"\n{'='*60}\nSUMMARY\n{'='*60}")
    for task_name, res in all_results.items():
        print(f"\n{task_name}:")
        for chain in ["control", "grokken_A", "grokken_B"]:
            tr = res["test_results"][chain]["tests"]
            passed = sum(1 for v in tr.values() if v == "PASS")
            print(f"  {chain}: {passed}/{len(tr)} tests passed", end="")
            
            if chain != "control":
                key = "drifts_A" if chain == "grokken_A" else "drifts_B"
                avg_think = np.mean([d["d_think"] for d in res[key] if d["d_think"] is not None])
                avg_answer = np.mean([d["d_answer"] for d in res[key]])
                avg_latent = np.mean([d["latent"] for d in res[key] if d["latent"] is not None])
                print(f"  | avg drift: think={avg_think:.3f}  answer={avg_answer:.3f}  latent={avg_latent:+.3f}", end="")
            print()
    
    return all_results

if __name__ == "__main__":
    results = run_experiment()
