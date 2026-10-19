# 🧮 Top-K Archetype 1 — Scalar Size-K Gatekeeper

> **Domain:** [Domain 2: Top-K Elements](README.md)  
> **Master Cheat Sheet:** [Top-K Elements Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** Maintaining a Min-Heap capped at size $K$. The root `heap.peek()` is the $K$-th largest element seen so far.  
> **Anchor Problems:** LeetCode #215 (Kth Largest Element in an Array), LeetCode #703 (Kth Largest Element in a Stream)  
> **Status:** 🟢 Mastered (LC #215 Accepted)

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — Kth Largest Element in an Array (LeetCode 215)](https://youtu.be/XEmy13g1Qxc)** — Min-Heap of size K vs Quickselect.

---

## 🌍 1. Physical Metaphor: The VIP Bouncer at the Door

A nightclub holds strictly $K$ VIPs:
- The weakest/poorest VIP sits directly on the threshold stool (`min_heap.peek()`).
- When a newcomer arrives:
  - If the club is not full (`len < K`), they walk straight in.
  - If the club is full and the newcomer is richer than the person at the door, the door person is booted outside and the newcomer enters in $\mathcal{O}(\log K)$ time.
  - If the newcomer is poorer than the person at the door, the bouncer turns them away immediately in $\mathcal{O}(1)$ time.

---

## 🎯 2. The Gatekeeper Execution Loop & Write-Behind Derivation

### Target Invariant Matrix
| Condition | Action | Time Complexity | Why |
| :--- | :--- | :--- | :--- |
| `heap.len() < k` | `heap.push(Reverse(num))` | $\mathcal{O}(\log K)$ | Room still available in the top $K$ winners circle. |
| `heap.len() == k && num <= root.0` | Discard `num` immediately | $\mathcal{O}(1)$ | Candidate cannot beat the weakest member of the top $K$. |
| `heap.len() == k && num > root.0` | Evict `root`, Push `Reverse(num)` | $\mathcal{O}(\log K)$ | Candidate enters top $K$, displacing the previous $K$-th threshold. |

### Verified Production Solution (Learner's Peek-Before-Push Architecture)
```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
    let k = k as usize;
    let mut min_heap = BinaryHeap::with_capacity(k + 1);

    for &num in &nums {
        if min_heap.len() < k {
            min_heap.push(Reverse(num));
        } else if num > min_heap.peek().unwrap().0 {
            min_heap.pop();
            min_heap.push(Reverse(num));
        }
    }

    min_heap.peek().unwrap().0
}
```

- **Time Complexity:** $\mathcal{O}(N \log K)$ worst case. On average or ascending streams, the $\mathcal{O}(1)$ skip branch prevents unnecessary tree rebalancings.
- **Space Complexity:** $\mathcal{O}(K)$ strictly — fits into L1/L2 CPU cache lines and scales effortlessly to infinite streaming inputs ($N \to \infty$).

---

## 🔬 3. Deep Systems Insight: `pop() + push()` vs `peek_mut()`

When replacing the root threshold:
1. `min_heap.pop()`: Moves the last element to the root and performs a **sift-down** pass ($\mathcal{O}(\log K)$).
2. `min_heap.push(Reverse(num))`: Appends candidate to the vector buffer and performs a **sift-up** pass ($\mathcal{O}(\log K)$).
   - Total: **Two** heap rebalancing traversals.

### The Single-Pass In-Place Optimization with `PeekMut`:
Rust provides an RAII guard called [`PeekMut`](https://doc.rust-lang.org/std/collections/binary_heap/struct.PeekMut.html). Mutating through this guard automatically triggers a single sift-down when the guard drops:

```rust
if let Some(mut top) = min_heap.peek_mut() {
    if num > top.0 {
        *top = Reverse(num); // Single sift-down pass executed upon drop!
    }
}
```

---

## ⚠️ 4. Dual Learner Pitfall Archive

### Part A: Algorithmic & Math Pitfalls
- **Using a Max-Heap for K-th Largest:** Pushing all $N$ elements into a Max-Heap wastes $\mathcal{O}(N)$ memory and $\mathcal{O}(N \log N)$ time. The opposite heap (Min-Heap) bounded to $K$ is the optimal pattern because the smallest of the top $K$ sits at `[0]` ready to be checked and evicted.
- **Unchecked Eviction (`pop` before inspecting):** Evicting before checking if `num > root` can accidentally delete a top-$K$ winner and insert an inferior number.

### Part B: Rust Ergonomic & Compiler Pitfalls
- **Tuple Unwrapping of `Reverse<T>`:** `Reverse(x)` is a tuple struct `pub struct Reverse<T>(pub T)`. Peeking yields `&Reverse<i32>`, which cannot be directly compared with an `i32`. Use `.0` to access the inner scalar: `min_heap.peek().unwrap().0`.
- **Heap Buffer Reallocation:** Calling `BinaryHeap::new()` triggers dynamic buffer doubling. Always use `BinaryHeap::with_capacity((k + 1) as usize)` to guarantee zero allocation churn.
