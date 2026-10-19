# 🧮 Domain 4: K-Way Merge

> **Parent Topic:** [Topic 6 — Heaps & Priority Queues](../../README.md)  
> **Master Guide:** [Heaps Umbrella Master Guide](../heaps_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [K-Way Merge Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 3 (Moderate)  
> **Status:** 🟢 Complete (1/1 Anchor Problem Mastered — 100%)

---

## 🎯 Domain Overview

The K-Way Merge pattern generalizes the Two-Pointer Zipper Merge to $K$ sorted streams using a Min-Heap frontier:
- The heap holds at most **1 active frontier head** from each of the $K$ sorted streams.
- Extracting the global minimum takes $\mathcal{O}(\log K)$ time.
- As soon as a stream's head is popped, its direct successor in that same stream is pushed into the heap.
- Auxiliary memory is strictly bounded to $\mathcal{O}(K)$ regardless of total elements $N$!

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Status | Code | Dedicated Note |
|---|---|---|---|---|---|---|
| 01 | **Explicit K-List Zipper Merge** | Min-Heap of size $K$ holding `Nodeval(Box<ListNode>)` | Merge k Sorted Lists (LC #23) | 🟢 Mastered | [`01_lc23_merge_k_sorted_lists.rs`](../../code/k_way_merge/01_lc23_merge_k_sorted_lists.rs) | [`01_explicit_k_lists_zipper_merge.md`](01_explicit_k_lists_zipper_merge.md) |
| 02 | **2D Matrix / Cartesian Frontier** | Virtual sorted rows merged by popping `(val, r, c)` and advancing `c + 1` | Kth Smallest Element in a Sorted Matrix (LC #378), Find K Pairs with Smallest Sums (LC #373) | ⏳ Planned | — | [`02_matrix_cartesian_pairs.md`](02_matrix_cartesian_pairs.md) |
| 03 | **Tightest K-Stream Range** | Min-Heap frontier tracking `curr_min` paired with a running `curr_max` | Smallest Range Covering Elements from K Lists (LC #632) | ⏳ Planned | — | [`03_tightest_k_stream_range.md`](03_tightest_k_stream_range.md) |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Avoiding pointer ties & orphan rule: implemented newtype wrapper `struct Nodeval(Box<ListNode>)` with custom inverted `Ord` to satisfy compiler trait bounds without foreign trait collisions.
- [x] Frontier coordinate indexing: `BinaryHeap<Nodeval>` Min-Heap holding at most $K$ active list heads.
- [x] In-place list splicing: utilizing `Option::take()` (`min_node.0.next.take()`) and mutable cursor `&mut` to chain nodes in-place with zero allocations.
