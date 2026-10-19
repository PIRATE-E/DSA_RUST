# 🧮 Domain 1: Heap Fundamentals & Scheduling

> **Parent Topic:** [Topic 6 — Heaps & Priority Queues](../../README.md)  
> **Master Guide:** [Heaps Umbrella Master Guide](../heaps_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [Heap Fundamentals & Scheduling Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 1 (Fundamentals — Gentle Slope)  
> **Status:** 🟢 100% Mastered (4 / 4 Complete)

---

## 🎯 Domain Overview

This domain establishes the foundational mechanics of the Binary Heap data structure:
1. **The Invariant:** A complete binary tree mapped onto a flat 1D array (`Vec<T>`) where every parent obeys the partial ordering invariant relative to its children.
2. **The Arithmetic:** Array index navigation without pointers:
   - Left Child: `2 * i + 1`
   - Right Child: `2 * i + 2`
   - Parent: `(i - 1) / 2`
3. **The Sifting Mechanics:** $\mathcal{O}(\log N)$ `sift_up` on insertion and `sift_down` on root extraction.
4. **Floyd's Algorithm:** Bottom-up in-place $\mathcal{O}(N)$ `heapify` starting from the first non-leaf node $\lfloor N/2 \rfloor - 1$ down to index $0$.
5. **Greedy Scheduling & Cooldown State Machines:** Combining heaps with FIFO queues to simulate CPU cooling periods and resource allocation.

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Dedicated Note | Status |
|---|---|---|---|---|---|
| 01 | **Raw Sift & Floyd Build** | Scratch array math ($2i+1, 2i+2$), `sift_up`, `sift_down`, $\mathcal{O}(N)$ bottom-up heapify | Custom MinHeap / MaxHeap, Floyd Heapify | [`01_raw_sift_and_floyd_build.md`](01_raw_sift_and_floyd_build.md) | ✅ Mastered |
| 02 | **Smash / Reduction Simulation** | Extract top 2 extremums, collide/reduce, push remainder if $> 0$ | Last Stone Weight (LC #1046), Halve Array Sum (LC #2208) | [`02_smash_reduction_simulation.md`](02_smash_reduction_simulation.md) | ✅ Mastered |
| 03 | **Interval Room Allocator** | Sort intervals by start time; Min-Heap tracks active room end times | Divide Intervals (LC #2406), Meeting Rooms II (LC #253) | [`03_interval_room_allocator.md`](03_interval_room_allocator.md) | ✅ Mastered |
| 04 | **Cooldown State Machine** | Max-Heap prioritizes pending work; FIFO queue holds cooling tasks until $t \ge t_{ready}$ | Task Scheduler (LC #621), Reorganize String (LC #767) | [`04_cooldown_state_machine.md`](04_cooldown_state_machine.md) | ✅ Mastered |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Contiguous memory layout: `Vec<T>` elements stored inline, eliminating node pointer indirection.
- [x] Safe `usize` arithmetic: avoiding underflow in `(i - 1) / 2` when $i = 0$ (root node sentinel guard `while idx > 0`).
- [x] In-place element swapping via slice helper `arr.swap(i, j)`.
- [x] `std::collections::BinaryHeap<T>` Max-Heap default vs `std::cmp::Reverse<T>` for Min-Heap.
- [x] Dual-structure state synchronization: `BinaryHeap` + `VecDeque` for time-delayed cooldown tasks.


