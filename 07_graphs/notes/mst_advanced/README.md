# 🌉 Domain 5: Minimum Spanning Trees & Advanced Patterns

> **Parent Topic:** [Topic 7 — Graphs](../../README.md)  
> **Master Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [MST & Advanced Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 4 (Combines Everything — Peak Mastery)  
> **Status:** 🟢 Engine 4C-1 Core Boss Mastered (`1 / 1` `[█]` · Kruskal `#1584` ✅ · Optional Prim Alt & Engine 4C-2 `#785` Bipartite below)

---

## 🎯 Domain Overview

A Minimum Spanning Tree (MST) of an undirected, connected, weighted graph is a subset of edges that connects all $V$ vertices together with **no cycles** and with the **minimum possible total edge weight**. Every valid spanning tree on $V$ vertices contains exactly $V - 1$ edges.

This domain represents the convergence of the entire graph curriculum:
1. **Kruskal's Algorithm (Greedy Edge Selection):** Sorts all $E$ edges in ascending order by weight, then uses **Union-Find (Domain 4)** to greedily add edges that bridge separate components without creating cycles.
2. **Prim's Algorithm (Greedy Node Expansion):** Starts at an arbitrary vertex, maintains a cut frontier using a **Min-Heap (Domain 3 & Topic 06)**, and repeatedly selects the cheapest edge leaving the settled tree.
3. **Bipartite Graph 2-Coloring:** Partitions vertices into two disjoint sets such that every edge connects vertices from opposing sets. Verified via BFS/DFS with alternating colors.
4. **Eulerian & Hamiltonian Paths:** Conceptual boundaries and traversal properties.

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Dedicated Note | Status |
|---|---|---|---|---|---|
| 01 | **Kruskal's Algorithm (Sort + DSU)** | Sort edges by cost; add edge if `uf.union(u, v)` succeeds. Stop when $V-1$ edges accepted. | Min Cost to Connect All Points (LC #1584 ✅) | [`01_kruskals_mst_dsu_sorting.md`](01_kruskals_mst_dsu_sorting.md) | ✅ Mastered (`#1584`) |
| 02 | **Prim's Algorithm (Min-Heap Cut)** | Maintain visited set; push frontier edges to `BinaryHeap<Reverse<...>>`; expand closest unvisited vertex. | Min Cost to Connect All Points (LC #1584) | `02_prims_mst_heap_cut.md` | ⏳ Planned |
| 03 | **Bipartite Verification (2-Coloring)** | Color node $A$; all neighbors must receive color $B$. If neighbor already has color $A \implies$ Not Bipartite! | Is Graph Bipartite? (LC #785), Possible Bipartition (LC #886) | `03_bipartite_two_coloring.md` | ⏳ Planned |
| 04 | **Graph Cut & Critical Connections** | Bridges and articulation points; edges whose removal increases connected component count. | Critical Connections in a Network (LC #1192) | `04_bridges_and_articulation_points.md` | ⏳ Planned |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Sort edge tuples by weight using `edges.sort_unstable_by_key(|e| e.0)` for zero heap allocations.
- [x] Connect Kruskal directly with `UnionFind` struct from Domain 4.
- [ ] Connect Prim directly with `BinaryHeap<Reverse<(Weight, Node)>>` from Topic 06.
- [ ] Represent 2-coloring states using `enum Color { Uncolored, Red, Blue }`.
- [ ] Avoid allocating duplicate edge structs; use flat tuples `(u64, usize, usize)` for `(weight, u, v)`.
