# 🤝 Domain 4: Union-Find / Disjoint Set Union (DSU)

> **Parent Topic:** [Topic 7 — Graphs](../../README.md)  
> **Master Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [Union-Find Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 2 / 3 (Independent Elegant Pattern — Moderate Slope)  
> **Status:** 🟢 Chapter 4A Closed (`3 / 3` `[███]` Core + Bonus Cycle Rep Complete · Optional `#1319`, `#721` below)

---

## 🎯 Domain Overview

The Disjoint Set Union (DSU) or Union-Find data structure tracks a partition of a set into disjoint (non-overlapping) subsets. Unlike traversal algorithms (BFS/DFS) that require exploring edges along paths, Union-Find operates directly on **connected components** in near-constant amortized time $\mathcal{O}(\alpha(N))$ (inverse Ackermann function $\le 4$).

It solves two fundamental operations:
1. **`find(x)`:** Determines which subset an element `x` belongs to by returning the representative root of `x`'s tree, flattening the tree via **Path Compression**.
2. **`union(x, y)`:** Merges the subsets containing `x` and `y` into a single subset, balancing tree height via **Union by Rank** or **Union by Size** while updating `count`.

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Dedicated Note | Status |
|---|---|---|---|---|---|
| 01 | **Scratch `UnionFind` Engine** | Identity `(0..n)` init, path compression in `find(&mut self)`, tie-only `rank += 1`, `count -= 1` guard. | Build DSU from Scratch (`01_scratch_dsu.rs`) | [`01_scratch_dsu_rank_compression.md`](01_scratch_dsu_rank_compression.md) | ✅ Mastered |
| 02 | **Matrix Component Counting** | Ingest symmetric adjacency matrix `isConnected[i][j] == 1` (`j > i`) into DSU and track live `count`. | Number of Provinces (LC #547) | [`02_provinces_matrix_dsu.md`](02_provinces_matrix_dsu.md) | ✅ Mastered |
| 03 | **Cycle Detection (Undirected Streams)** | If `find(u) == find(v)` before unioning edge $(u, v) \implies$ edge forms a cycle! | Redundant Connection (LC #684) | [`03_undirected_cycle_detection_dsu.md`](03_undirected_cycle_detection_dsu.md) | ✅ Mastered |
| 04 | **Grid Connectivity Mapping** | Flatten 2D cell `(r, c)` to 1D index `r * cols + c` to unite adjacent land cells dynamically. | Number of Operations to Make Network Connected (LC #1319) | `04_grid_flattening_dsu.md` | ⏳ Planned |
| 05 | **Component Label String Equivalence** | Map arbitrary strings or entities to integers, then merge equivalence classes. | Accounts Merge (LC #721) | `05_accounts_merge_string_equivalence.md` | ⏳ Planned |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Path compression modifies `self.parent`, requiring `&mut self` on `find()`.
- [x] Avoid borrow conflicts by calling `find` sequentially: `let root_u = uf.find(u); let root_v = uf.find(v);`.
- [x] Initialize parents with identity mapping: `parent: (0..n).collect()`.
- [x] Encapsulate DSU into a reusable Rust struct (`struct UnionFind`).
- [ ] Flatten 2D grid coordinates with `r * cols + c` using pure `usize` math.
