# 🧮 Archetype 3 — Interval Room Allocator

> **Domain:** [Domain 1: Heap Fundamentals & Scheduling](README.md)  
> **Master Cheat Sheet:** [Heap Fundamentals & Scheduling Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** Sorting requests by start time, while using a Min-Heap of end times to dynamically track and reuse active resource rooms.  
> **Anchor Problems:** LeetCode #2406 (Divide Intervals Into Minimum Number of Groups — Free), LeetCode #253 (Meeting Rooms II — Paid), LeetCode #2402 (Meeting Rooms III)  
> **Anchor Implementation:** `code/heap_fundamentals/03_lc2406_min_groups.rs`

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — Meeting Rooms II (LeetCode 253)](https://youtu.be/FdzJmTCVyJU)** — Tracking overlapping intervals with a Min-Heap.

---

## 🌍 1. Physical Metaphor: Conference Room Booking Desk

Imagine a hotel managing meeting rooms:
- Meetings arrive sorted by their scheduled start time.
- The receptionist tracks currently occupied rooms on a whiteboard ordered by **when the meeting finishes** (`min_heap` of end times).
- When a new meeting starts at time `t`:
  - Check the room finishing earliest (`heap.peek()`).
  - If that room is already free (`earliest_end <= start_time`), erase its old end time and assign it to the new meeting (`heap.pop()` then `heap.push(new_end)`).
  - If not, open a brand-new conference room (`heap.push(new_end)`).

---

## 🎯 2. Algorithmic Invariants

```text
Interval Scheduling Invariant:
1. Sort intervals by start_time ascending.
2. Initialize Min-Heap (holding room end times).
3. For each [start, end] in intervals:
   ├── While heap is not empty AND heap.peek() <= start:
   │       heap.pop() // Room is now free!
   └── heap.push(end) // Allocate room
4. Peak heap size = Minimum rooms required!
```

---

## 🦀 3. Rust Systems & Ergonomics: `Reverse<T>` Min-Heap

- In Rust, `BinaryHeap<T>` is a Max-Heap by default.
- To store end times in a **Min-Heap**, wrap each end time in `std::cmp::Reverse`:
  ```rust
  use std::cmp::Reverse;
  use std::collections::BinaryHeap;

  let mut room_ends = BinaryHeap::new();
  room_ends.push(Reverse(meeting_end));
  ```
- To inspect without moving:
  ```rust
  if let Some(&Reverse(earliest_end)) = room_ends.peek() {
      if earliest_end <= start {
          room_ends.pop();
      }
  }
  ```

---

## ⚠️ 4. Dual Learner Pitfall Archive

### Part A: Algorithmic & Math Pitfalls
- **Inclusive Boundary Inversion (`>` vs `>=` in Room Allocation):** In inclusive interval problems like LC #2406, two intervals touching at the exact same value (e.g. `[1, 5]` and `[5, 10]`) share that point and **intersect**. If the allocation condition is written as `if earliest_end > start`, then when `earliest_end == start` the condition evaluates to `false` and falls into the `else` branch, mistakenly reusing the room! The correct condition to allocate a new room must be `earliest_end >= start`.
- **Sorting by End Time Instead of Start Time:** Interval room allocation *requires* chronological sweep by `start_time` (unlike interval scheduling maximization which sorts by end time).

### Part B: Rust Ergonomic & Compiler Pitfalls
- **Unwrapping `Reverse<T>` Tuple Struct:** Accessing the inner value of a `Reverse<i32>` can be done via pattern matching `&Reverse(val)` or via tuple indexing `.0` (`groups_heap.peek().unwrap().0`).
- **`.sort_unstable_by_key()` vs `.sort()`:** Use `intervals.sort_unstable_by_key(|x| x[0])` for zero-allocation $O(1)$ auxiliary memory sorting on primitive integer pairs.

---

## 💬 5. Doubts from the Dialogue & Mental Breakthroughs

- **Doubt:** *"Why did `[[1, 5], [5, 10]]` return 1 group instead of 2?"*  
  **Breakthrough:** In code, the negation of `A > B` is `A <= B`, not `A < B`. When $5 == 5$, writing `if end > start` treated equality as non-overlapping, popping and reusing the room. Since intervals are inclusive, minute 5 is shared, requiring `>=` for new room allocation.

