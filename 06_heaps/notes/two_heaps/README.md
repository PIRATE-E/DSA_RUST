# 🧮 Domain 3: Two Heaps (Streaming Median & Balance)

> **Parent Topic:** [Topic 6 — Heaps & Priority Queues](../../README.md)  
> **Master Guide:** [Heaps Umbrella Master Guide](../heaps_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [Two Heaps Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 4 (Steep / Boss)  
> **Status:** 🟢 Complete (3/3 Archetypes Mastered — 100%)

---

## 🎯 Domain Overview

The Two Heaps pattern maintains an **Hourglass Equilibrium** between two opposing heaps facing each other:
1. **`small_max` (Max-Heap):** Holds the lower $50\%$ of all numbers (largest element points toward the center).
2. **`large_min` (Min-Heap):** Holds the upper $50\%$ of all numbers (smallest element points toward the center).

### Dual Invariant Contract:
1. **Order Invariant:** $\max(\text{small\_max}) \le \min(\text{large\_min})$.
2. **Size Invariant:** $|\text{small\_max}| - |\text{large\_min}| \in \{0, 1\}$.

Median query is pure $\mathcal{O}(1)$ inspection of the two inner roots!

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Status | Code | Dedicated Note |
|---|---|---|---|---|---|---|
| 01 | **Append-Only Streaming Median** | Max-Heap (left) + Min-Heap (right) with size balancing | Find Median from Data Stream (LC #295) | 🟢 Mastered | [`01_lc295_find_median_from_data_stream.rs`](../../code/two_heaps/01_lc295_find_median_from_data_stream.rs) | [`01_append_only_streaming_median.md`](01_append_only_streaming_median.md) |
| 02 | **Dual-Constraint Lock/Unlock** | Min-Heap (locked by capital) $\to$ Max-Heap (unlocked profit pool) | IPO (LC #502) | 🟢 Mastered | [`02_lc502_ipo.rs`](../../code/two_heaps/02_lc502_ipo.rs) | [`02_dual_constraint_lock_unlock.md`](02_dual_constraint_lock_unlock.md) |
| 03 | **Sliding Window + Lazy Deletion** | Dual heaps + hash map tombstone counter + virtual size balancing | Sliding Window Median (LC #480) | 🟢 Mastered | [`03_lc480_sliding_window_median.rs`](../../code/two_heaps/03_lc480_sliding_window_median.rs) | [`03_sliding_window_lazy_deletion.md`](03_sliding_window_lazy_deletion.md) |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Dual collection pairing: `BinaryHeap<i32>` (Max-Heap) with `BinaryHeap<Reverse<i32>>` (Min-Heap).
- [x] Safe arithmetic on median calculation: `(a as f64 + b as f64) / 2.0` to avoid 32-bit integer overflow.
- [x] In-place struct state management: maintaining state in a custom `MedianFinder` struct without memory leaks.
- [x] Orthogonal priority metrics: Min-Heap on barrier criteria flowing unidirectionally into Max-Heap on reward criteria.
- [x] Lazy tombstone deletion via `HashMap<i32, i32>` with root-only pruning on `peek()`.
- [x] Virtual balance factor `balance: i32` eliminating reliance on dead-polluted `heap.len()`.
