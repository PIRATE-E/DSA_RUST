# 📋 Domain 2: Topological Sort & DAG Processing

> **Parent Topic:** [Topic 7 — Graphs](../../README.md)  
> **Master Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [Topological Sort Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 2 (Natural DFS / BFS Extension — Steady Slope)  
> **Status:** ⏸️ Revision Queue (`4 / 6` `[████░░]`) — Free BFS/Cycle Track Mastered (`3D` & `#269` Parked for Local Revision)

---

## 🎯 Domain Overview

Topological Sorting linearizes a Directed Acyclic Graph (DAG) such that for every directed edge $u \to v$, vertex $u$ appears before vertex $v$ in the ordering. It is the mathematical backbone of **dependency resolution**—from compilers sequencing build targets (`cargo build`) to university curricula scheduling prerequisites.

This domain covers:
1. **Kahn's Algorithm (BFS Layer Peeling):** Maintaining in-degree counts (`in_degree[v]`), enqueueing nodes with in-degree 0, and decrementing dependent counters. If fewer than $N$ nodes are output, a cycle exists.
2. **Kahn's Sequence Reconstruction:** Accumulating popped vertices into an output buffer with an all-or-nothing completeness check (`completed == n`).
3. **3-State Directed DFS (Tri-Coloring):** Distinguishing active recursion call-stack ancestors (`State 1: Visiting`) from verified safe subtrees (`State 2: Safe`), catching back-edge cycles in $\mathcal{O}(V + E)$.
4. **Inward Leaf Peeling (Tree Centroid BFS):** Reverse Kahn's algorithm run on undirected trees; repeatedly peel nodes with degree 1 to find tree centroids ($\le 2$ nodes) minimizing tree height.
5. **DFS Post-Order Reversal (`↻ Revision Queue`):** Exploiting recursion completion times; the node that finishes all its dependencies last is reversed to sit first.
6. **Lexicographical DAG Construction (`⏸️ Paused — Paid on LC`):** Extracting directed dependencies from prefix rules (Alien Dictionary).

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Dedicated Note | Status |
|---|---|---|---|---|---|
| 01 | **Kahn's Algorithm (BFS In-Degree Peeling)** | Maintain `in_degree` counts; repeatedly peel nodes with 0 in-degree into a queue. If output count $< N \implies$ Cycle! | Course Schedule (LC #207) | [`01_kahns_bfs_indegree_peeling.md`](01_kahns_bfs_indegree_peeling.md) | ✅ Mastered |
| 02 | **Kahn's Sequence Reconstruction** | Accumulate popped vertices into an output buffer `topological_order`; return `vec![]` if embedded cycles prevent all nodes from peeling. | Course Schedule II (LC #210) | [`02_kahns_sequence_reconstruction.md`](02_kahns_sequence_reconstruction.md) | ✅ Mastered |
| 03 | **3-State Directed DFS (Tri-Coloring)** | Distinguish active ancestors (`State 1: Visiting`) from safe nodes (`State 2: Safe`); detect back-edge cycles and memoize. | Find Eventual Safe States (LC #802) | [`03_3state_directed_dfs_cycle_coloring.md`](03_3state_directed_dfs_cycle_coloring.md) | ✅ Mastered |
| 04 | **Inward Leaf Peeling (Tree Centroids)** | Peel degree-1 leaves inward until $\le 2$ nodes remain. Minimizes maximum height of rooted tree. | Minimum Height Trees (LC #310) | [`04_kahns_inward_leaf_peeling_mht.md`](04_kahns_inward_leaf_peeling_mht.md) | ✅ Mastered |
| 05 | **DFS Post-Order Reversal (Concept 3D)** | Recurse deep; append node to result upon completion; reverse array. Detect back-edges with 3-state recursion coloring. | Course Schedule II (LC #210 Alt) | `05_dfs_postorder_finish_time.md` | ↻ Revision Queue |
| 06 | **Dependency Construction from Rules** | Derive directed graph edges from pairwise orderings (e.g., adjacent words in a sorted dictionary). | Alien Dictionary (LC #269) | `06_alien_dictionary_constraint_dag.md` | ⏸️ Paused (Paid on LC · Revision) |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Store in-degrees in a flat `Vec<usize>` rather than a `HashMap` for contiguous cache performance.
- [x] For Kahn's queue, use `VecDeque<usize>` to maintain $O(1)$ amortized pop/push.
- [x] Cycle detection via Kahn's is zero-cost: simply check `completed == n`.
- [x] Pre-allocate topological order buffer via `Vec::with_capacity(num_courses as usize)` for zero re-allocations.
- [x] Enforce all-or-nothing completeness check (`if completed == num_courses { order } else { vec![] }`) to guard against partial cycles.
- [x] For DFS cycle detection, represent 3-state status using a flat state array: `0 = Unvisited`, `1 = Visiting`, `2 = Safe`.
- [ ] Avoid aliasing borrows when updating in-degrees while inspecting neighbor lists.
