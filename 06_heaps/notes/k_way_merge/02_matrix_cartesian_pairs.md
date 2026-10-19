# 🧮 K-Way Merge Archetype 2 — 2D Matrix / Cartesian Frontier

> **Domain:** [Domain 4: K-Way Merge](README.md)  
> **Master Cheat Sheet:** [K-Way Merge Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** Treating the rows of a sorted 2D matrix or Cartesian combinations of two sorted arrays as $K$ virtual streams.  
> **Anchor Problems:** LeetCode #378 (Kth Smallest Element in a Sorted Matrix), LeetCode #373 (Find K Pairs with Smallest Sums)

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — Kth Smallest Element in a Sorted Matrix (LeetCode 378)](https://youtu.be/oeQlc8lQO38)** — Frontier coordinates in a sorted matrix.

---

## 🌍 1. Physical Metaphor: The Escalator Steps

An $N \times N$ matrix with sorted rows is like $N$ parallel escalators:
- The person at step 0 of each escalator is currently visible.
- Stepping off an escalator reveals the person immediately behind them.

---

## 🎯 2. The Frontier Invariant

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn kth_smallest(matrix: Vec<Vec<i32>>, k: i32) -> i32 {
    let n = matrix.len();
    let k = k as usize;
    // Min-Heap of (Reverse(val), row, col)
    let mut min_heap = BinaryHeap::new();

    // Initialize frontier with the first element of each row (up to k rows)
    for r in 0..n.min(k) {
        min_heap.push((Reverse(matrix[r][0]), r, 0));
    }

    let mut result = 0;
    for _ in 0..k {
        let (Reverse(val), r, c) = min_heap.pop().unwrap();
        result = val;
        if c + 1 < n {
            min_heap.push((Reverse(matrix[r][c + 1]), r, c + 1));
        }
    }

    result
}
```

- **Time Complexity:** $\mathcal{O}(K \log(\min(K, N)))$
- **Space Complexity:** $\mathcal{O}(\min(K, N))$ auxiliary memory!
