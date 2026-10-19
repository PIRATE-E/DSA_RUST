# 🧮 Domain 2: Top-K Elements

> **Parent Topic:** [Topic 6 — Heaps & Priority Queues](../../README.md)  
> **Master Guide:** [Heaps Umbrella Master Guide](../heaps_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [Top-K Elements Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 2 (Gentle-Moderate)  
> **Status:** 🟢 Complete (4/4 Archetypes Mastered)

---

## 🎯 Domain Overview

The Top-K Elements pattern is governed by the **Opposite-Heap Gatekeeper Law**:
- To retain the **Top $K$ Largest** elements, maintain a **Min-Heap of size $K$** (so the smallest of the top $K$ sits at the root ready to be evicted).
- To retain the **Top $K$ Smallest** elements, maintain a **Max-Heap of size $K$** (so the largest of the bottom $K$ sits at the root ready to be evicted).

By bounding heap capacity to strictly $K$, time complexity scales as $\mathcal{O}(N \log K)$ instead of $\mathcal{O}(N \log N)$, and auxiliary memory shrinks to $\mathcal{O}(K)$.

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Status | Code | Dedicated Note |
|---|---|---|---|---|---|---|
| 01 | **Scalar Size-K Gatekeeper** | Min-Heap bounded to size $K$ for streaming $K$-th largest | Kth Largest Element in an Array (LC #215), Kth Largest in Stream (LC #703) | 🟢 Mastered | [`01_lc215_kth_largest.rs`](../../code/top_k/01_lc215_kth_largest.rs) | [`01_scalar_gatekeeper.md`](01_scalar_gatekeeper.md) |
| 02 | **Counter + Gatekeeper** | 2-stage pipeline: `HashMap` count $\mathcal{O}(N)$ $\to$ size-$K$ Min-Heap of `(freq, val)` | Top K Frequent Elements (LC #347), Sort Characters By Frequency (LC #451) | 🟢 Mastered | [`02_lc347_top_k_frequent.rs`](../../code/top_k/02_lc347_top_k_frequent.rs) | [`02_counter_gatekeeper.md`](02_counter_gatekeeper.md) |
| 03 | **Geometric Distance Tuples** | Max-Heap of size $K$ holding squared Euclidean distance `(dist_sq, x, y)` | K Closest Points to Origin (LC #973) | 🟢 Mastered | [`03_lc973_k_closest_points.rs`](../../code/top_k/03_lc973_k_closest_points.rs) | [`03_distance_tuples.md`](03_distance_tuples.md) |
| 04 | **Multi-Key Custom Comparators** | Custom `Ord` / `PartialOrd` for composite keys with opposite polarities | Top K Frequent Words (LC #692), Find K Closest Elements (LC #658) | 🟢 Mastered | [`04_lc692_top_k_frequent_words.rs`](../../code/top_k/04_lc692_top_k_frequent_words.rs) | [`04_custom_comparator_tie_breaker.md`](04_custom_comparator_tie_breaker.md) |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Zero-cost Min-Heap: `BinaryHeap<Reverse<T>>` for the size-$K$ gatekeeper.
- [x] Peek before Push: checking `if val > heap.peek()` to avoid unnecessary log-factor push/pop operations.
- [x] Avoiding allocation inside comparator: implement `Ord` and `PartialEq` on custom lightweight tuple structs.
