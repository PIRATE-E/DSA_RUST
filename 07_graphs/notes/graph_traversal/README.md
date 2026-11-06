# 🌊 Domain 1: Graph Traversal (BFS & DFS)

> **Parent Topic:** [Topic 7 — Graphs](../../README.md)  
> **Master Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **Tier 1 Cheat Sheet:** [Graph Traversal Master Cheat Sheet](cheat_sheet.md)  
> **Cognitive Level:** Phase 1 (Foundation — Gentle Slope)  
> **Status:** 🟢 Free Track Complete (`5 / 6` `[█████░]`) · `⏸️ #133 Clone Graph` Parked for Revision (`No Rust on LC`)

---

## 🎯 Domain Overview

Graph traversal is the bedrock upon which all graph algorithms stand. Before computing shortest paths, topological orderings, or minimum spanning trees, you must be able to explore an unknown network of interconnected nodes methodically without getting trapped in endless loops or stack overflows.

This domain establishes three fundamental exploration strategies:
1. **Breadth-First Search (BFS):** Explores outward in concentric waves. Guarantees finding the minimum number of edges (unweighted shortest path) from a start node to any reachable node.
2. **Depth-First Search (DFS):** Explores as far along each branch as possible before backtracking. Essential for exhaustive path finding, connected component identification, cycle detection, and topological sequencing.
3. **Implicit State-Space & Grid Graphs:** Modeling 2D matrices (`(r, c)`) or dictionary word mutations (`word_list` neighbors differing by 1 byte) as implicit graphs without allocating an explicit edge list.

---

## 🗺️ Archetype Taxonomy & Learning Index

| # | Archetype | Target Invariant & Core Pattern | Anchor Problems | Dedicated Note | Status |
|---|---|---|---|---|---|
| 01 | **Explicit DFS Reachability** | Ingest two-way edges into `Vec<Vec<usize>>`; DFS with visited notepad defeats ping-pong loops. | Find if Path Exists in Graph (LC #1971) | [`01_explicit_graph_dfs_reachability.md`](01_explicit_graph_dfs_reachability.md) | ✅ Mastered |
| 02 | **DFS Deep Dive & Grid Components** | Exhaustive branch exploration; in-place sinking (`'1' -> '0'`) with `usize` underflow guards. | Number of Islands (LC #200) | [`02_grid_dfs_sinking_components.md`](02_grid_dfs_sinking_components.md) | ✅ Mastered |
| 03 | **Multi-Source BFS** | Multiple starting frontier nodes enqueued at $t=0$; waves propagate simultaneously across grid with level timer. | Rotting Oranges (LC #994) | [`03_multisource_bfs_wavefront.md`](03_multisource_bfs_wavefront.md) | ✅ Mastered |
| 04 | **BFS Wavefront (8-Directional)** | Concentric wave expansion; Chebyshev 8-dir offsets; in-place enqueue-time sinking (`grid = 1`). | Shortest Path in Binary Matrix (LC #1091) | [`04_bfs_wavefront_shortest_path_binary_matrix.md`](04_bfs_wavefront_shortest_path_binary_matrix.md) | ✅ Mastered |
| 05 | **Implicit State-Space BFS** | Generate 1-letter mutation neighbors on the fly (`Vec<u8>`); sink visited words at enqueue time via `HashSet::take`. | Word Ladder (LC #127) | [`05_implicit_word_ladder_bfs.md`](05_implicit_word_ladder_bfs.md) | ✅ Mastered |
| 06 | **Graph Deep Cloning** | Map original nodes to freshly allocated copies (`old_id -> new_id`) using a `HashMap` during traversal. | Clone Graph (LC #133) | `06_clone_graph_hashmap_dfs.md` | ⏸️ Paused (No Rust on LC · Revision) |

---

## 🦀 Rust Systems & Ergonomic Checklist

- [x] Use flat index arenas (`Vec<Vec<usize>>`) instead of pointer-heavy graphs (`Rc<RefCell<Node>>`).
- [x] Represent visitation tracking with flat arrays `vec![false; n]` or in-place matrix mutation for $O(1)$ memory.
- [x] Use `std::collections::VecDeque<(usize, usize)>` for BFS queues to ensure $O(1)$ amortized push/pop.
- [x] Guard grid boundary indexing against `usize` arithmetic underflow (`r > 0`, `c > 0` or `isize` offsets).
- [x] Use `HashSet<&[u8]>::take(buf.as_slice())` + reusable byte scratch buffers to run implicit word BFS with zero `String` heap clones.
- [ ] Prefer iterative DFS with `Vec<usize>` stack over deep recursion to protect against stack overflow on large inputs.
