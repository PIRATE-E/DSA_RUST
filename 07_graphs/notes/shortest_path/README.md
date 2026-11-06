# 🛣️ Domain 3: Shortest Path Algorithms

> **Parent Topic:** [Topic 7 — Graphs](../../README.md)  
> **Master Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [Shortest Path Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 3 (Builds on BFS + Heaps — Steep Slope)  
> **Status:** 🟢 Chapter 4B Mastered (`2 / 2` `[██]` · Dijkstra `#743` ✅ + K-Stops `#787` ✅; Optional `#1631`, `#1368`, `#1162` below)

---

## 🎯 Domain Overview

Shortest Path algorithms find the route between two vertices in a weighted graph that minimizes total edge weight. In unweighted graphs, standard BFS (Domain 1) solves this in linear time. When edges carry arbitrary non-negative or negative costs, we transition to priority-guided or iterative relaxation mechanics.

This domain directly unlocks:
1. **Dijkstra's Algorithm (Non-Negative Weights):** A greedy expansion powered by a Min-Heap. Because edges are non-negative, the moment a vertex is popped from the Min-Heap, its shortest distance from the source is permanently settled. **Connects directly to Topic 06 (`BinaryHeap<Reverse<(Cost, Node)>>`)!**
2. **0-1 BFS (Double-Ended Queue):** For graphs where edge weights are strictly 0 or 1. Pushing weight-0 edges to the front of `VecDeque` and weight-1 edges to the back simulates Dijkstra in pure $O(V + E)$ linear time without a heap.
3. **Bellman-Ford Algorithm (Arbitrary Weights & Negative Cycles):** Iteratively relaxes all $E$ edges $V-1$ times. Can detect negative weight cycles that would cause infinite loops in Dijkstra.
4. **Floyd-Warshall (All-Pairs Shortest Path):** Dynamic programming on 2D adjacency matrix for small graphs ($V \le 400$).

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Dedicated Note | Status |
|---|---|---|---|---|---|
| 01 | **Dijkstra (Non-Negative Weights)** | Min-Heap priority queue; pop closest unsettled node, relax outgoing edges. Stale entries skipped if `cost > dist[u]`. | Network Delay Time (LC #743 ✅), Path with Minimum Effort (LC #1631) | [`01_dijkstra_min_heap_relaxation.md`](01_dijkstra_min_heap_relaxation.md) | ✅ Mastered (`#743`) |
| 02 | **0-1 BFS (Binary Weights)** | `VecDeque` double-ended queue; 0-cost edges pushed to front, 1-cost edges pushed to back. Linear $O(V + E)$ time. | Minimum Cost to Make at Least One Valid Path (LC #1368) | `02_zero_one_bfs_deque.md` | ⏳ Planned |
| 03 | **Stop-Bounded Shortest Path (Bellman-Ford / State Dijkstra)** | Track `min_edges[u]` in Cost-First Dijkstra OR run $K + 1$ snapshotted edge-relaxation passes (`prev` -> `next`). | Cheapest Flights Within K Stops (LC #787 ✅) | [`03_bellman_ford_k_stops.md`](03_bellman_ford_k_stops.md) | ✅ Mastered (`#787`) |
| 04 | **Multi-Source Dijkstra** | Initialize Min-Heap with multiple source vertices at distance 0; waves compete to reach all targets. | As Far from Land as Possible (LC #1162) | `04_multisource_dijkstra.md` | ⏳ Planned |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Use `std::cmp::Reverse<(i32, usize)>` / `Reverse<(u64, usize)>` inside `BinaryHeap` to create a zero-cost Min-Heap.
- [x] Initialize distance arrays with `i32::MAX` / `u64::MAX` ($\infty$) and guard unused index `0` on `1..=n` graphs (`.skip(1)` / `&dist[1..]`).
- [x] Discard stale heap entries with the lazy deletion guard: `if cost > dist[u] { continue; }`.
- [ ] For 0-1 BFS, use `VecDeque::push_front` and `push_back` instead of a priority queue.
- [ ] Use `u64` or `i64` for path costs to prevent arithmetic overflow on large graphs.
