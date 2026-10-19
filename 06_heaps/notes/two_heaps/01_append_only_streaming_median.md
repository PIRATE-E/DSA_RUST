# 🎯 Two Heaps Archetype 01: Append-Only Streaming Median — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LeetCode #295: Find Median from Data Stream](../../code/two_heaps/01_lc295_find_median_from_data_stream.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md) · **Domain Index:** [README.md](README.md)  
> **30-Second Takeaway:** Partition a continuous data stream into two balanced halves using an opposing `BinaryHeap<i32>` (Max-Heap) and `BinaryHeap<Reverse<i32>>` (Min-Heap). An unconditional 2-step cascade push guarantees both Order and Size Balance invariants without branching, exposing the live median in $\mathcal{O}(1)$ time.

---

## 📺 1. Recommended Learning Video & Reference Sources
- 🎥 **[NeetCode — Find Median from Data Stream (LeetCode 295)](https://youtu.be/itmhHWdUsek)** — Dynamic two-heap balancing and why midpoint roots eliminate full-array sorting.
- 📖 **[Rust std::cmp::Reverse Documentation](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)** — Zero-cost newtype wrapper for inverting `Ord` to construct a Min-Heap.
- 📖 **[Rust std::collections::BinaryHeap Documentation](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html)** — Cache-friendly contiguous array layout for priority queues.

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### 🏢 Real-World Systems Hook: SLA Latency Monitoring & Financial Spread Bidding
In network routers and cloud observability platforms (e.g., Datadog, Prometheus), telemetry events (RPC latencies in milliseconds) stream in continuously at millions of packets per second. Engineers monitor the live **p50 latency (median)** to alert on server degradations. Storing all latencies in an array and sorting takes $\mathcal{O}(N \log N)$ per query—a non-starter. By maintaining two opposing heaps, the streaming service inserts new ping times in $\mathcal{O}(\log N)$ and reads the exact median latency in $\mathcal{O}(1)$ clock cycles.

Similarly, in automated stock exchanges, order books maintain the highest bid price (Max-Heap) facing the lowest ask price (Min-Heap); the spread between them represents the market midpoint.

### 🏛️ The Physical Metaphor: The Hourglass / Midpoint Seesaw
Imagine two teams of students standing on opposite sides of a center rope:
- **The Short Team (Left Half):** Holds the shorter 50% of students. Their tallest teammate (`left_max.peek()`) stands right at the center line.
- **The Tall Team (Right Half):** Holds the taller 50% of students. Their shortest teammate (`right_min.peek()`) stands right at the center line facing the other captain.
- To determine the median height of the entire school, you never inspect the students behind the front line. You only measure the two captains standing face-to-face at the center rope!

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Invariant / Operation | Exact Mathematical Condition | Transition / Action | Why It Matters |
|---|---|---|---|
| **Order Invariant** | $\max(L) \le \min(R)$ | Step 1 of cascade: `left_max.push(num) ──► right_min.push(left_max.pop())`. | Ensures every number in the lower half is strictly $\le$ every number in the upper half. |
| **Size Balance Invariant** | $0 \le \|L\| - \|R\| \le 1$ | Step 2 of cascade: if $\|R\| > \|L\|$, move $\min(R)$ back to $L$. | Guarantees the median always rests at $L$'s root (if odd) or between $L$'s and $R$'s roots (if even). |
| **Odd Median ($N = 2k + 1$)** | $\|L\| = \|R\| + 1$ | Return $\max(L)$ as `f64`. | The lone middle element sits precisely at the root of `left_max`. |
| **Even Median ($N = 2k$)** | $\|L\| = \|R\|$ | Return $(\max(L) + \min(R)) / 2.0$. | The two central elements sit at the roots of both heaps. |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Field | Type & Ownership | Lifetime Scope | Purpose & Ergonomic Rationale |
|---|---|---|---|
| `left_max` | `BinaryHeap<i32>` (Owner) | Struct lifetime | Standard Max-Heap storing lower 50% contiguous unboxed `i32` values. |
| `right_min` | `BinaryHeap<Reverse<i32>>` (Owner) | Struct lifetime | Zero-cost Min-Heap storing upper 50% with inverted total ordering. |
| `num` | `i32` (Copy) | Function argument | Primitive copied by value directly into `left_max`. |
| `Reverse(val)` | `struct Reverse<i32>(i32)` | Temporary wrapper | Zero-overhead wrapper created during inter-heap transfer. |
| `.0` | `i32` scalar | Extracted value | Unboxes the inner integer without allocation or pointer indirection. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: The 2-Step Cascade Push Execution Trace
=============================================================================
Incoming Stream: [5, 2, 8, 1, 3]

1. Insert 5:
   Step 1 (Filter): left.push(5) ──► pop max (5) ──► right.push(Reverse(5))
                    left: [], right: [5]
   Step 2 (Balance): right.len() (1) > left.len() (0) ──► left.push(right.pop().0)
                    left: [5], right: []
   State: |L|=1, |R|=0. Median = 5.0

2. Insert 2:
   Step 1 (Filter): left.push(2) (left: [5, 2]) ──► pop max (5) ──► right.push(Reverse(5))
                    left: [2], right: [5]
   Step 2 (Balance): right.len() (1) <= left.len() (1) ──► No rebalance needed.
   State: |L|=1, |R|=1. Median = (2 + 5) / 2.0 = 3.5

3. Insert 8:
   Step 1 (Filter): left.push(8) (left: [8, 2]) ──► pop max (8) ──► right.push(Reverse(8))
                    left: [2], right: [5, 8]
   Step 2 (Balance): right.len() (2) > left.len() (1) ──► left.push(right.pop().0 (5))
                    left: [5, 2], right: [8]
   State: |L|=2, |R|=1. Median = left.peek() = 5.0

4. Insert 1:
   Step 1 (Filter): left.push(1) (left: [5, 2, 1]) ──► pop max (5) ──► right.push(Reverse(5))
                    left: [2, 1], right: [5, 8]
   Step 2 (Balance): right.len() (2) <= left.len() (2) ──► Balanced!
   State: |L|=2, |R|=2. Median = (2 + 5) / 2.0 = 3.5

5. Insert 3:
   Step 1 (Filter): left.push(3) (left: [3, 2, 1]) ──► pop max (3) ──► right.push(Reverse(3))
                    left: [2, 1], right: [3, 5, 8]
   Step 2 (Balance): right.len() (3) > left.len() (2) ──► left.push(right.pop().0 (3))
                    left: [3, 2, 1], right: [5, 8]
   State: |L|=3, |R|=2. Median = left.peek() = 3.0
=============================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Default)]
pub struct MedianFinder {
    pub left_max: BinaryHeap<i32>,              // Lower half: Max-Heap
    pub right_min: BinaryHeap<Reverse<i32>>,     // Upper half: Min-Heap
}

impl MedianFinder {
    pub fn new() -> Self {
        Self {
            left_max: BinaryHeap::new(),
            right_min: BinaryHeap::new(),
        }
    }

    // RUST MANTRA: "Push left, bubble max to right, pull back if right exceeds left."
    pub fn add_num(&mut self, num: i32) {
        // Step 1: Filter through left to guarantee Order Invariant: max(L) <= min(R)
        self.left_max.push(num);
        self.right_min.push(Reverse(self.left_max.pop().unwrap()));

        // Step 2: Restore Size Invariant: |left_max| must be in {|right_min|, |right_min| + 1}
        if self.right_min.len() > self.left_max.len() {
            self.left_max.push(self.right_min.pop().unwrap().0);
        }
    }

    // RUST MANTRA: "Odd reads left peak; even casts both before summing."
    pub fn find_median(&self) -> f64 {
        if self.left_max.len() > self.right_min.len() {
            *self.left_max.peek().unwrap() as f64
        } else {
            let left_top = *self.left_max.peek().unwrap() as f64;
            let right_top = self.right_min.peek().unwrap().0 as f64;
            (left_top + right_top) / 2.0
        }
    }
}
```

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

### Q1: Why use an unconditional 2-step cascade instead of `if num < left_max.peek()`?
**Answer:** On the very first insert, `left_max` and `right_min` are completely empty. Calling `left_max.peek().unwrap()` panics immediately! If you try to write conditional logic, you end up with special cases for empty heaps, 1-element heaps, and equal values. The 2-step cascade works identically whether the heaps have 0 elements or 50,000 elements. It is mathematically impossible to break the Order or Size invariants using this cascade.

### Q2: Why cast to `f64` before addition in `find_median()`?
**Answer:** Writing `((a + b) as f64) / 2.0` performs the addition `a + b` inside signed 32-bit integer arithmetic. If both `a` and `b` are large positive numbers (e.g., $1.5 \times 10^9$), their sum exceeds `i32::MAX` ($2.14 \times 10^9$), causing an arithmetic overflow panic in debug mode and wraparound in release mode. Casting `*a as f64` and `b.0 as f64` first prevents overflow entirely.

### Q3: Why does `right_min.pop().unwrap().0` have `.0` at the end?
**Answer:** `right_min` has type `BinaryHeap<Reverse<i32>>`. Its `pop()` returns `Option<Reverse<i32>>`. Calling `.unwrap()` gives `Reverse<i32>`, which is a tuple struct `Reverse(pub T)`. The `.0` accesses the public first field of the tuple, extracting the primitive `i32` to push into `left_max`.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
- **The Empty Heap First-Insert Trap:** Branching on `if num < *left_max.peek().unwrap()` before checking `is_empty()` crashes on Test 1 with `called Option::unwrap() on a None value`.
- **Integer Division Truncation:** Returning `(a + b) / 2` instead of dividing by floating-point `2.0`. For `[2, 3]`, `5 / 2 = 2`, producing incorrect median answers.
- **Size Imbalance Polarity Drift:** Letting `right_min` grow larger than `left_max`. By convention, the extra element must always reside in one chosen heap (e.g., `left_max`). If both sides can hold the surplus, `find_median()` requires branching on which side is larger.

### Part B — Rust Ergonomic & Compiler Pitfalls
- **Type Mismatch `E0308` on Reverse Push:** Attempting `self.left_max.push(self.right_min.pop().unwrap())` fails to compile because `left_max` expects `i32`, but `right_min` yields `Reverse<i32>`. Remember: `Reverse` wraps on entry, `.0` unwraps on exit.
- **Unnecessary Length Modulo Arithmetic:** Checking `(left.len() + right.len()) % 2 != 0` adds extra arithmetic instructions. Since size balance guarantees $|L| \in \{|R|, |R|+1\}$, `left.len() > right.len()` is an optimal single-branch comparison.

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **`add_num` Time Complexity:** $\mathcal{O}(\log N)$.
  - Step 1: 1 push + 1 pop on `left_max` ($\mathcal{O}(\log N)$) + 1 push on `right_min` ($\mathcal{O}(\log N)$).
  - Step 2: At most 1 pop and 1 push ($\mathcal{O}(\log N)$).
  - Total: Exact constant number of heap operations per insert.
- **`find_median` Time Complexity:** $\mathcal{O}(1)$ strictly.
  - Direct root inspection via `.peek()` takes constant time.
- **Space Complexity:** $\mathcal{O}(N)$ total auxiliary memory holding the $N$ integers split across two contiguous buffers.

### CPython vs. Rust Systems Reality
| Metric | CPython (`heapq` with `-x`) | Idiomatic Rust (`BinaryHeap` + `Reverse`) |
|---|---|---|
| **Memory Allocation** | Two `PyListObject` arrays holding boxed `PyLongObject*` pointers (multiple pointer dereferences per sift). | Two contiguous `Vec<i32>` buffers with 100% cache locality and zero pointer indirection. |
| **Negative Sign Negation** | Uses `-x` to invert max-heap. Fails if unsigned types (`usize`) or custom types without `Neg` are stored. | Type-safe `std::cmp::Reverse<T>` newtype wrapper with zero-cost monomorphized assembly. |
| **Median Lookup** | Dynamic Python object attribute and method resolution overhead. | Inlined direct array access (`heap[0]`) returning unboxed 64-bit float. |
| **Observed Benchmark** | ~80–250 µs across 10,000 operations. | **1–5 µs** across all test suites via Rich TUI harness. |

---

## 🔗 9. Related Variations & Next Frontier Links
- 🟢 **Two Heaps Family:**
  - [01_append_only_streaming_median.md](01_append_only_streaming_median.md) — LC #295 (Current Mastered Certificate)
  - ⏳ [02_dual_constraint_lock_unlock.md](02_dual_constraint_lock_unlock.md) — LC #502 (IPO / Capital Unlocking)
  - ⏳ [03_sliding_window_lazy_deletion.md](03_sliding_window_lazy_deletion.md) — LC #480 (Sliding Window Median)
- 🧭 **Master References:**
  - [Two Heaps Master Cheat Sheet](cheat_sheet.md)
  - [Domain 3 Index README](README.md)
  - [Topic 06 Master Dashboard](../../README.md)
