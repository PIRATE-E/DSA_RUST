# 🧮 Top-K Archetype 2 — Two-Stage Counter + Gatekeeper

> **Domain:** [Domain 2: Top-K Elements](README.md)  
> **Master Cheat Sheet:** [Top-K Elements Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** A two-stage pipeline: first aggregate raw elements into unique frequency counts with a `HashMap` in $\mathcal{O}(N)$ time, then filter the $U$ unique pairs through a size-$K$ Min-Heap in $\mathcal{O}(U \log K)$ time.  
> **Anchor Problems:** LeetCode #347 (Top K Frequent Elements), LeetCode #451 (Sort Characters By Frequency)  
> **Status:** 🟢 Mastered (LC #347 Accepted)

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — Top K Frequent Elements (LeetCode 347)](https://youtu.be/YPTqKIgVk-k)** — Hash Map frequency count + size-K Min-Heap vs Bucket Sort.

---

## 🌍 1. Physical Metaphor: The Election Ballot Tally

Imagine a nationwide election with 10,000,000 ballots:
- **Stage 1 (Precinct Tally):** Election workers first tally all 10,000,000 raw ballots into summary sheets of vote totals for the 50 candidate parties (`HashMap<Party, Votes>`). You cannot rank parties on the podium until ballots are fully counted.
- **Stage 2 (Winner Podium Gatekeeper):** The national commission only needs the Top $K = 3$ leading parties. They feed the 50 summary totals through a 3-seat winner podium (`BinaryHeap` of size 3).

---

## 🎯 2. Two-Stage Pipeline & Write-Behind Derivation

### Target Invariant Matrix
| Pipeline Stage | Data Structure | Operation | Complexity | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| **Stage 1: Frequency Aggregation** | `HashMap<i32, i32>` | `.entry(x).or_insert(0) += 1` | $\mathcal{O}(N)$ time, $\mathcal{O}(U)$ space | Compresses $N$ raw stream elements into $U$ unique `(val, freq)` pairs. |
| **Stage 2: Bounded Gatekeeper** | `BinaryHeap<(Reverse<i32>, i32)>` | Inverted tuple ordering by frequency | $\mathcal{O}(U \log K)$ time, $\mathcal{O}(K)$ space | Weakest winner (least frequent) sits at root `[0]` ready to be checked and evicted. |
| **Stage 3: Drain & Projection** | Iterator Chain | `.into_iter().map(\|(_, v)\| v)` | $\mathcal{O}(K)$ time, $\mathcal{O}(K)$ space | Drains the heap buffer and extracts only the payload values into `Vec<i32>`. |

### Verified Production Solution (Learner's `fold` + `peek_mut` Architecture)
```rust
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
    let k = k as usize;

    // Stage 1: O(N) Hash Aggregation via functional fold
    let freq_map = nums
        .iter()
        .fold(HashMap::<i32, i32>::new(), |mut frequency_map, num| {
            *frequency_map.entry(*num).or_insert(0) += 1;
            frequency_map
        });

    // Stage 2: O(U log K) Gatekeeper Min-Heap with peek_mut optimization
    let mut min_heap: BinaryHeap<(Reverse<i32>, i32)> =
        BinaryHeap::with_capacity(k + 1);

    for (val, freq) in freq_map {
        if min_heap.len() < k {
            min_heap.push((Reverse(freq), val));
        } else {
            let mut peak_candidate = min_heap.peek_mut().unwrap();
            if freq > peak_candidate.0.0 {
                *peak_candidate = (Reverse(freq), val); // Single sift-down pass on drop
            }
        }
    }

    // Stage 3: Zero-cost iterator drain projecting values
    min_heap
        .into_iter()
        .map(|(_, val)| val)
        .collect()
}
```

- **Time Complexity:** $\mathcal{O}(N + U \log K)$ where $U \le N$ is the number of unique elements.
- **Space Complexity:** $\mathcal{O}(U + K)$ auxiliary space for hash table and size-$K$ heap buffer.

---

## 🔬 3. Deep Systems Insight: Lexicographical Tuple Ordering & `peek_mut`

### Tuple Comparison Mechanics
In Rust, tuples implement `Ord` lexicographically from left to right:
- `(Reverse(freq), val)` evaluates `Reverse(freq)` first.
- Because `BinaryHeap` is a Max-Heap, smaller frequencies wrapped in `Reverse` evaluate as "greater", bubbling the **lowest frequency** to `heap.peek()`.
- If two candidates have identical frequencies, Rust breaks the tie by inspecting `val`.

### Accessing Inner Values in Nested Tuples
Notice the expression `peak_candidate.0.0`:
- `peak_candidate` is a `PeekMut<'_, (Reverse<i32>, i32)>`.
- `peak_candidate.0` accesses the first tuple slot (`Reverse<i32>`).
- `peak_candidate.0.0` unwraps the inner `i32` frequency payload from the `Reverse` tuple struct.

---

## ⚠️ 4. Dual Learner Pitfall Archive

### Part A: Algorithmic & Math Pitfalls
- **Forgetting to Drain the Heap (Returning `nums`):** Accidentally returning the input array `nums` instead of draining `min_heap`. Returning `nums` returns all $N$ elements with duplicates rather than the $K$ winners.
- **Inverted Tuple Key Order:** Storing `(val, freq)` instead of `(freq, val)`. Rust compares index 0 first; placing `val` at index 0 sorts by the number's identity rather than its frequency.

### Part B: Rust Ergonomic & Compiler Pitfalls
- **`peek_mut` Tuple Dereferencing (`.0.0`):** In a `BinaryHeap<(Reverse<i32>, i32)>`, dereferencing the frequency through a mutable peek guard requires chaining `.0.0` (slot 0 of tuple, then slot 0 of `Reverse`).
- **Intermediate Allocations on Heap Drain:** Avoid calling `min_heap.iter().cloned().collect()` which clones. Use `min_heap.into_iter().map(|(_, val)| val).collect()` which consumes the heap buffer directly with zero allocation overhead.
