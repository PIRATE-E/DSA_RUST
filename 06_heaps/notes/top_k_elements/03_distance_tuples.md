# 🧮 Top-K Archetype 3 — Geometric Distance Tuples

> **Domain:** [Domain 2: Top-K Elements](README.md)  
> **Master Cheat Sheet:** [Top-K Elements Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** Storing geometric distance coordinates in a bounded Max-Heap of size $K$ to retain the $K$ points closest to an origin or target.  
> **Anchor Problems:** LeetCode #973 (K Closest Points to Origin)  
> **Status:** 🟢 Mastered (LC #973 Accepted)

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — K Closest Points to Origin (LeetCode 973)](https://youtu.be/rI2EBUEMfTk)** — Why Max-Heap of size K retains closest points.

---

## 🌍 1. Physical Metaphor: Radar Defense Bubble

A defense radar dome tracks incoming aircraft:
- It maintains an alert zone containing strictly the $K$ closest bogeys.
- The aircraft at the outer edge of this bubble is the **furthest of the close group** (`max_heap.peek()`).
- If an aircraft flies inside that outer edge, the outermost aircraft is dropped from the high-priority threat table, shrinking the bubble radius!

---

## 🎯 2. Avoiding Floating-Point Precision Pitfalls & Monotonicity Derivation

To calculate the Euclidean distance between $(x, y)$ and the origin $(0, 0)$:
$$d = \sqrt{(x - 0)^2 + (y - 0)^2} = \sqrt{x^2 + y^2}$$

### The Monotonicity Simplification (The No-Float Rule):
Because the square root function $f(u) = \sqrt{u}$ is strictly monotonically increasing for all $u \ge 0$:
$$d_1 < d_2 \iff x_1^2 + y_1^2 < x_2^2 + y_2^2$$

1. **Precision & Speed:** Skipping `sqrt` avoids floating-point inaccuracies and saves expensive CPU square root cycles.
2. **Type System Compatibility:** In Rust, floating-point numbers (`f32`, `f64`) do NOT implement `Ord` because IEEE-754 defines `NaN != NaN`. Pure integers implement `Ord` natively, allowing zero-cost sorting in `BinaryHeap`.

---

## ⚖️ 3. The Target Invariant Matrix

| Condition | Action | Time Complexity | Why |
| :--- | :--- | :--- | :--- |
| `heap.len() < k` | `heap.push((dist_sq, x, y))` | $\mathcal{O}(\log K)$ | Defense bubble has room for more bogeys. |
| `heap.len() == k && dist_sq >= root.0` | Discard point immediately | $\mathcal{O}(1)$ | Point is outside the radar bubble perimeter; cannot beat current winners. |
| `heap.len() == k && dist_sq < root.0` | In-place root replace via `peek_mut` | $\mathcal{O}(\log K)$ | Point is inside bubble; evicts farthest bogey and shrinks bubble radius. |

---

## 🦀 4. Verified Production Solution (Learner's `peek_mut` Architecture)

```rust
use std::collections::BinaryHeap;

pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
    let k = k as usize;
    // Standard Max-Heap of (distance_squared, x, y)
    let mut max_heap = BinaryHeap::<(i32, i32, i32)>::with_capacity(k + 1);

    for point in &points {
        let (x, y) = (point[0], point[1]);
        let dist_sq = x * x + y * y;

        if max_heap.len() < k {
            max_heap.push((dist_sq, x, y));
        } else {
            let mut top = max_heap.peek_mut().unwrap();
            // If new candidate is closer than the farthest current winner
            if dist_sq < top.0 {
                *top = (dist_sq, x, y); // Single sift-down pass on drop
            }
        }
    }

    // Zero-cost heap buffer projection
    max_heap
        .into_iter()
        .map(|(_, x, y)| vec![x, y])
        .collect()
}
```

- **Time Complexity:** $\mathcal{O}(N \log K)$ worst-case; practically $\mathcal{O}(N)$ on distant points due to the $\mathcal{O}(1)$ skip branch.
- **Space Complexity:** $\mathcal{O}(K)$ strictly — bounds memory to $K$ coordinates regardless of $N$.

---

## ⚠️ 5. Dual Learner Pitfall Archive

### Part A: Algorithmic & Math Pitfalls
- **Polarity Inversion (Min-Heap for Closest):** Using a Min-Heap puts the *closest* point at the root and buries the farthest point in the tree leaves. You cannot tell in $\mathcal{O}(1)$ whether a new point beats the weakest contender, nor can you evict the worst point in $\mathcal{O}(1)$. Always use a **Max-Heap** when minimizing!
- **Integer Overflow in Coordinate Squares:** If coordinates exceed $10^5$, $x^2$ can overflow standard 32-bit `i32`. For LeetCode #973, $-10^4 \le x, y \le 10^4 \implies \max(x^2 + y^2) = 2 \times 10^8 < 2.14 \times 10^9$ (`i32::MAX`), so standard `i32` is completely safe.

### Part B: Rust Ergonomic & Systems Pitfalls
- **Attempting to Heapify `f64`:** Calculating `(x*x + y*y as f64).sqrt()` causes `error[E0277]: the trait Bound Ord is not satisfied for f64`. Always keep squared distances as integers.
- **Tuple Sorting Indexing:** `(dist_sq, x, y)` ensures Rust's built-in lexicographical tuple comparator orders strictly by distance first.
