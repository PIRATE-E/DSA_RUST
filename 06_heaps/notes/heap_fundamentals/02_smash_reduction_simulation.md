# 🧮 Archetype 2 — Smash & Reduction Simulation

> **Domain:** [Domain 1: Heap Fundamentals & Scheduling](README.md)  
> **Master Cheat Sheet:** [Heap Fundamentals & Scheduling Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** Repeatedly extracting the top 2 global extremums, executing a collision/reduction operation, and reinserting the remainder back into the heap until $\le 1$ element remains.  
> **Anchor Problems:** LeetCode #1046 (Last Stone Weight), LeetCode #2208 (Minimum Operations to Halve Array Sum)

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — Last Stone Weight (LeetCode 1046)](https://youtu.be/B-QCq79-Vfw)** — Why a Max-Heap is optimal for collision loops.

---

## 🌍 1. Physical Metaphor: Asteroid Collisions in Deep Space

Two largest asteroids in a sector are pulled together by gravity and collide:
- If both asteroids have equal mass, both are completely obliterated.
- If one is heavier, it absorbs the impact and the leftover shattered fragment floats back into the sector, where it might collide with the next largest asteroid.

---

## 🎯 2. Algorithmic Invariant & The Simulation Loop

```text
Simulation Invariant:
├── While heap.len() >= 2:
│   ├── first = heap.pop()     // Largest element
│   ├── second = heap.pop()    // Second largest element
│   └── if first != second:
│           heap.push(first - second)
└── Return heap.pop().unwrap_or(0)
```

- **Time Complexity:** At most $N - 1$ collisions, each requiring 2 pops and at most 1 push $\implies \mathcal{O}(N \log N)$ total time.
- **Space Complexity:** $\mathcal{O}(N)$ contiguous heap allocation.

---

## 🦀 3. Rust Ergonomics: Native `BinaryHeap` & Floats

- **Max-Heap is Default:** In Rust, `std::collections::BinaryHeap<i32>` is natively a Max-Heap! Unlike Python (where you have to negate `-x` stones), Rust pops the largest stones out of the box.
- **Float Comparison (`f64`) in Halve Array Sum:** Rust's `f64` does NOT implement `Ord` because `NaN != NaN`. To use `BinaryHeap<OrderedFloat<f64>>` or `cmp::Ordering`, you must handle total ordering explicitly.

---

## ⚠️ 4. Dual Learner Pitfall Archive

### Part A: Algorithmic & Math Pitfalls
- **Over-Eager Base-Case Guard Inversion:** Writing `if !(stones.len() > 2)` as an early return. This condition evaluates to `true` when `len <= 2`, intercepting 2-element inputs (e.g., `[2, 2]`) and popping the raw stone before they ever reach the heap collision simulation. When an early guard is desired, it must strictly check `len <= 1` (or `!(len > 1)`), though the heap `while heap.len() >= 2` loop already handles `len == 0` and `len == 1` naturally.
- **Premature Loop Termination:** Exiting when `heap.len() == 1` but forgetting that the last stone might be the answer, or forgetting the `0` return when all stones destroy each other.

### Part B: Rust Ergonomic & Compiler Pitfalls
- **`Option` Precedence on Pop (`E0507`):** `heap.pop().unwrap()` is safe because `BinaryHeap::pop()` returns owned `Option<T>` values (not references).
- **Zero-Boilerplate In-Place Heap Conversion:** `BinaryHeap::from(stones)` takes ownership of the input `Vec<T>` without extra reallocation, executing Floyd's $O(N)$ heapify directly over the existing vector buffer.

---

## 💬 5. Doubts from the Dialogue & Mental Breakthroughs

- **Doubt:** *"Why did `[2, 2]` return `2` instead of `0`?"*  
  **Breakthrough:** The base-case guard `!(len > 2)` was evaluating to `true` for `len == 2`, returning `stones.pop()` directly. Correcting it to `!(len > 1)` (or letting the `while len >= 2` loop handle it) allows 2 equal stones to enter the heap, smash to `0`, and yield the correct empty-heap fallback `pop().unwrap_or(0) == 0`.

