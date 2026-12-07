# 🕸️ Topic 7 — Graphs

> **Status:** 🟢 Core Free Track Complete (`5/5` Engines Done · Optional & Revision Queue Below)  
> **Mode:** 🎓 Mode B (Full Hybrid Teaching — Core DSA + Rust Systems)  
> **Problems Solved:** 15 / 18 (83% · 100% of Active Core Free Targets!)  
> **Confidence:** 🟩🟩🟩🟩🟩 (5/5 · All 5 Domains & Engines 1–4C-1 Complete — 103 Total Solved!)  
> **Foundational Guide:** [Graph Data Structure Explained](notes/graph_explained_cheat_sheet_note.md)  
> **Master Guide:** [Graphs Umbrella Master Guide](notes/graphs_umbrella_master_guide.md)

---

## 🌍 1. Real-World Hook & Learning Objectives

> "Google Maps finds the shortest route from your home to office — that's Dijkstra's algorithm running on a weighted graph where roads are edges and intersections are nodes. `cargo build` resolves dependencies between your Rust crates using Topological Sort on a Directed Acyclic Graph."

**Production Engineering Use Cases:**
- **Google Maps & Navigation** — Shortest path via Dijkstra & 0-1 BFS
- **Dependency Resolution** — `cargo build`, `pip install`, Makefile scheduling via Topological Sort
- **Social Networks & Clustering** — Friend circles, connected components via Union-Find (DSU)
- **Infrastructure & Fiber Networks** — Minimal cost cable via Minimum Spanning Trees (Kruskal & Prim)

**Learning Objectives Checklist:**
- [x] Understand graph representations: Edge List → Adjacency List (`Vec<Vec<usize>>` arena)
- [x] BFS wavefront with `VecDeque` for shortest unweighted paths & multi-source expansion
- [x] DFS reachability on explicit graphs and implicit 2D grids (in-place sinking)
- [x] Directed cycle detection: Diamond Trap vs True Cycle distinction
- [x] Kahn's Algorithm: In-degree BFS for topological ordering + cycle detection
- [x] 3-State DFS (White/Gray/Black) for back-edge cycle detection & safe node classification
- [x] Leaf Peeling / Reverse Topological BFS (LC #310 — Minimum Height Trees)
- [x] Implicit State-Space BFS (LC #127 — Word Ladder) with zero-copy `HashSet<&[u8]>::take`
- [x] Union-Find / DSU with path compression, union-by-rank & `count` (`01_scratch_dsu.rs`)
- [ ] Graph Deep Cloning (LC #133 — Clone Graph) — `⏸️ Paused: No Rust target on LC; parked for Revision Pass`
- [ ] DFS Post-Order Finish-Time Reversal (Concept 3D / LC #210 Alt) — `↻ Revision Queue`
- [ ] Lexicographic DAG ordering (LC #269 — Alien Dictionary) — `⏸️ Paused: Paid on LC; parked for Revision Pass`
- [x] DSU Matrix Provinces (`LC #547` ✅ `0ms`) & Live Undirected Cycle Detection (`LC #684` ✅)
- [x] Dijkstra's Min-Heap relaxation (`LC #743` ✅) & Stop-Bounded K-Stops Pruning (`LC #787` ✅)
- [x] Kruskal's MST (`sort_unstable_by_key` + `UnionFind`: `LC #1584` ✅) & Prim's / Bipartite (`#785` Optional)

---

## 📈 2. Cognitive Difficulty & Domain Sequence Curve

```text
Difficulty ▲
     5 │                                                 ┌──D5──┐
       │                                                 │ MST & │
     4 │                                   ┌──D3──┐     │Bipart.│
       │                                   │Dijkst│     │      │
     3 │                     ┌──D4──┐     │ 0-1  │     │      │
       │                     │ DSU  │     │BFS   │     │      │
     2 │       ┌──D2──┐     │Union │     │      │     │      │
       │       │Kahn's│     │-Find │     │      │     │      │
     1 │ ┌──D1──┐3-St │     │      │     │      │     │      │
       │ │Trav. │DFS  │     │      │     │      │     │      │
     0 └─┴──────┴──────┴─────┴──────┴─────┴──────┴─────┴──────┴──► Order
         Engine 1       Engine 3        Engine 4A     4B      4C
         ✅ 100%        ✅ 100%        ✅ 100%       ✅100%   ✅100%

Sequence: D1 (Traversal) ──► D2 (TopoSort) ──► D4 (DSU) ──► D3 (Dijkstra) ──► D5 (MST)
```

```text
CONCEPTUAL ENGINE PROGRESSION MAP (15 / 18 Tracked · 103 Total Solved!)
==================================================================================
PART I: UNWEIGHTED WORLD ──► [████████████] 100% Core Complete ✅

[✓] ENGINE 1: Undirected DFS & Flood-Fill                 ──► D1 graph_traversal
    ├── Model:  Adj Arena `Vec<Vec<usize>>`, Two-Way Edge, Grid Sinking
    └── Solved: #1971 Path Exists, #200 Number of Islands

[✓] ENGINE 2: Wave Timer BFS (Grid + Implicit State-Space)──► D1 graph_traversal
    ├── Model:  `VecDeque::pop_front` + `len(q)` Wave + Push-Mark + `&[u8]`
    └── Solved: #994 Oranges, #1091 Binary Matrix, #127 Word Ladder (D1 Free Done ✅)
                (Paused in D1: #133 Clone Graph — No Rust on LC)

[✓] ENGINE 3: Directed Dependencies, Cycles & Leaf Peeling──► D2 topological_sort
    ├── Model:  Kahn's (3B), 3-State DFS (3C), Deg-1 Leaf Peeling (3E)
    └── Solved: #207, #210, #802 Safe States, #310 MHT (D2 Free Done ✅)
                (Revision: Concept 3D #210 DFS Post-Order · Paused: #269 Paid)

[✓] ENGINE 4A: Union-Find / Disjoint Set (DSU)            ──► D4 union_find [███] 3/3 ✅
    ├── Model:  `parent[]` + `rank[]` + Path Comp + `O(1)` `count` / Cycle Check
    └── Solved: 01_scratch_dsu, #547 Provinces, #684 Redundant (#100 Solved 🏆)

----------------------------------------------------------------------------------
PART II: WEIGHTED WORLD ──► [███] 100% Core Active Track Complete! ✅

[✓] ENGINE 4B: Weighted Shortest Path (Dijkstra & K-Stops)──► D3 shortest_path [██] 2/2 ✅
    ├── Model:  Weighted `(v, w)` + `BinaryHeap<Reverse>` + `dist[]` / `min_edges[]`
    ├── Solved: #743 Network Delay (#101 🏆), #787 Cheapest Flights K Stops (#102 🏆)
    └── Opt:    #1631 Path With Min Effort (Weighted Grid)

[✓] ENGINE 4C: Final Boss — MST & Bipartite               ──► D5 mst_advanced [█] 1/1 ✅
    ├── Model:  Kruskal (`sort_unstable_by_key` + 4A DSU) / Prim (4B Min-Heap)
    ├── Solved: #1584 Min Cost Connect Points (#103 🏆 — Kruskal + UnionFind!)
    └── Opt:    #785 Is Graph Bipartite? (Engine 4C-2 2-Coloring) · Prim Alt (#1584)
==================================================================================
```

---

## 🗺️ 3. Domain Map & Live Progress Table

| Domain | Focus & Archetypes | Progress (1 Bar = 1 Problem) | Confidence | Status | Next Up / Remaining | Cheat Sheet |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **D1: Graph Traversal** | DFS Reachability, 2D Grid Islands, Multi-Source BFS, 8-Dir & Word BFS | `5 / 6` `[█████░]` | 🟩🟩🟩⬜⬜ | 🟢 Free Done | `⏸️ #133` Clone Graph (No Rust — Revision) | [`cheat_sheet.md`](notes/graph_traversal/cheat_sheet.md) |
| **D2: Topological Sort** | Kahn's In-Degree BFS, 3-State DFS, Leaf Peeling | `4 / 6` `[████░░]` | 🟩🟩🟩⬜⬜ | ⏸️ Revision | `↻ #210 Alt` DFS Post-Order (Concept 3D), `⏸️ #269` Alien Dict (Paid — Revision) | [`cheat_sheet.md`](notes/topological_sort/cheat_sheet.md) |
| **D4: Union-Find (DSU)** | Scratch `UnionFind`, Path Compression, Rank, Provinces & Cycle Streams | `3 / 3` `[███]` | 🟩🟩🟩🟩🟩 | 🟢 Completed | Chapter 4A Closed! (Optional `#1319` / `#721`) | [`cheat_sheet.md`](notes/union_find/cheat_sheet.md) |
| **D3: Shortest Path** | Dijkstra (`BinaryHeap<Reverse>`), K-Stops Pruning, 0-1 BFS | `2 / 2` `[██]` | 🟩🟩🟩🟩🟩 | 🟢 Completed | Chapter 4B Complete! (Optional `#1631` / `#1368`) | [`cheat_sheet.md`](notes/shortest_path/cheat_sheet.md) |
| **D5: MST & Advanced** | Kruskal's (Sort + DSU `#1584` ✅), Prim's (Heap), Bipartite | `1 / 1` `[█]` | 🟩🟩🟩🟩⬜ | 🟢 Core Done | Chapter 4C Boss Cleared! (Optional `#785` Bipartite / Prim Alt) | [`cheat_sheet.md`](notes/mst_advanced/cheat_sheet.md) |

**Domain Navigation:** [`graph_traversal/`](notes/graph_traversal/README.md) · [`topological_sort/`](notes/topological_sort/README.md) · [`shortest_path/`](notes/shortest_path/README.md) · [`union_find/`](notes/union_find/README.md) · [`mst_advanced/`](notes/mst_advanced/README.md)

---

## 🦀 Rust Ergonomic & Systems Focus

| Rust Concept | Systems Reality & Algorithmic Consequence |
| :--- | :--- |
| **Index Arenas (`Vec<Vec<usize>>`)** | Avoid recursive node pointer graphs (`Rc<RefCell<Node>>`)! Adjacency lists as indices in flat vectors eliminate borrow-checker fights completely. |
| **`std::collections::VecDeque<usize>`** | High-performance contiguous ring buffer for BFS queues with $O(1)$ `push_back` and `pop_front`. |
| **Flat Visitation Arrays** | Fixed-size `vec![false; n]` flat bool arrays instead of heap-allocated `HashSet<usize>` for $10\times$ cache speedup. |
| **Dijkstra Priority Queue** | `BinaryHeap<Reverse<(u64, usize)>>` tuple ordering for min-heap shortest path extraction, directly leveraging Topic 06 mastery. |
| **`UnionFind` Struct Encapsulation** | Custom struct with path compression on `find(&mut self)` and rank balancing for near-constant time dynamic connectivity. |

---

## 📂 Folder Structure

```text
07_graphs/
├── notes/
│   ├── graph_explained_cheat_sheet_note.md # 🌐 Foundations: Terms, Anatomy, Representations
│   ├── graphs_umbrella_master_guide.md     # 🧭 Tier 0 Master Guide (M1-M8 Routing)
│   ├── graph_traversal/                    # Domain 1
│   │   ├── README.md                       # Domain Index
│   │   ├── cheat_sheet.md                  # Tier 1 Cheat Sheet (C1-C12)
│   │   ├── 01_explicit_arena_dfs.md        # Tier 2 — LC #1971
│   │   ├── 02_grid_sinking_dfs.md          # Tier 2 — LC #200
│   │   ├── 03_multisource_wave_bfs.md      # Tier 2 — LC #994
│   │   ├── 04_bfs_wavefront_shortest_path_binary_matrix.md # Tier 2 — LC #1091
│   │   └── 05_implicit_word_ladder_bfs.md  # Tier 2 — LC #127
│   ├── topological_sort/                   # Domain 2
│   │   ├── README.md
│   │   ├── cheat_sheet.md
│   │   ├── 01_kahns_cycle_detection.md     # Tier 2 — LC #207
│   │   ├── 02_kahns_sequence_reconstruction.md # Tier 2 — LC #210
│   │   ├── 03_3state_directed_dfs_cycle_coloring.md # Tier 2 — LC #802
│   │   └── 04_kahns_inward_leaf_peeling_mht.md # Tier 2 — LC #310
│   ├── shortest_path/                      # Domain 3
│   │   ├── README.md
│   │   ├── cheat_sheet.md
│   │   ├── 01_dijkstra_min_heap_relaxation.md # Tier 2 — LC #743
│   │   └── 03_bellman_ford_k_stops.md      # Tier 2 — LC #787
│   ├── union_find/                         # Domain 4
│   │   ├── README.md
│   │   ├── cheat_sheet.md
│   │   ├── 01_scratch_dsu_rank_compression.md
│   │   ├── 02_provinces_matrix_dsu.md      # Tier 2 — LC #547
│   │   └── 03_undirected_cycle_detection_dsu.md # Tier 2 — LC #684
│   └── mst_advanced/                       # Domain 5
│       ├── README.md
│       ├── cheat_sheet.md
│       └── 01_kruskals_mst_dsu_sorting.md  # Tier 2 — LC #1584
├── code/
│   ├── graph_traversal/                    # Domain 1 code files
│   │   ├── 01_lc1971_find_if_path_exists.rs
│   │   ├── 02_lc200_number_of_islands.rs
│   │   ├── 03_lc994_rotting_oranges.rs
│   │   ├── 04_lc1091_shortest_path_in_binary_matrix.rs
│   │   └── 05_lc127_word_ladder.rs
│   ├── topological_sort/                   # Domain 2 code files
│   │   ├── 01_lc207_course_schedule.rs
│   │   ├── 02_lc210_course_schedule_ii.rs
│   │   ├── 03_lc802_find_eventual_safe_states.rs
│   │   └── 04_lc310_minimum_height_trees.rs
│   ├── shortest_path/                      # Domain 3 code files
│   │   ├── 01_lc743_network_delay_time.rs  # ✅ Mastered (7/7, LC Accepted)
│   │   └── 02_lc787_cheapest_flights_within_k_stops.rs # ✅ Mastered (7/7, LC Accepted)
│   ├── union_find/                         # Domain 4 code files
│   │   ├── 01_scratch_dsu.rs               # ✅ Mastered (7/7 drills)
│   │   ├── 02_lc547_number_of_provinces.rs # ✅ Mastered (6/6, 0ms LC)
│   │   └── 03_lc684_redundant_connection.rs # ✅ Mastered (6/6, LC Accepted)
│   └── mst_advanced/                       # Domain 5 code files
│       └── 01_lc1584_min_cost_connect_points.rs # ✅ Mastered (7/7, LC Accepted)
└── README.md                               # This master dashboard
```

---

## 🏆 4. Unified Problem Catalog

| # | Problem | Difficulty | Domain | Concept / Archetype | Status | Code & Tests |
|---|---|---|---|---|---|---|
| 01 | Find if Path Exists in Graph (LC #1971) | Easy | D1: Traversal | Explicit Arena + DFS Reachability | ✅ Mastered | [`01_lc1971_find_if_path_exists.rs`](code/graph_traversal/01_lc1971_find_if_path_exists.rs) |
| 02 | Number of Islands (LC #200) | Medium | D1: Traversal | 2D Grid In-Place Sinking DFS | ✅ Mastered | [`02_lc200_number_of_islands.rs`](code/graph_traversal/02_lc200_number_of_islands.rs) |
| 03 | Rotting Oranges (LC #994) | Medium | D1: Traversal | Multi-Source Wave Timer BFS | ✅ Mastered | [`03_lc994_rotting_oranges.rs`](code/graph_traversal/03_lc994_rotting_oranges.rs) |
| 04 | Course Schedule (LC #207) | Medium | D2: TopoSort | Kahn's In-Degree BFS — Cycle Detection | ✅ Mastered | [`01_lc207_course_schedule.rs`](code/topological_sort/01_lc207_course_schedule.rs) |
| 05 | Course Schedule II (LC #210) | Medium | D2: TopoSort | Kahn's BFS — Topological Sequence Collection | ✅ Mastered | [`02_lc210_course_schedule_ii.rs`](code/topological_sort/02_lc210_course_schedule_ii.rs) |
| 06 | Find Eventual Safe States (LC #802) | Medium | D2: TopoSort | 3-State DFS — Back-Edge Cycle Coloring | ✅ Mastered | [`03_lc802_find_eventual_safe_states.rs`](code/topological_sort/03_lc802_find_eventual_safe_states.rs) |
| 07 | Shortest Path in Binary Matrix (LC #1091) | Medium | D1: Traversal | 8-Dir BFS Wavefront & In-Place Sinking | ✅ Mastered | [`04_lc1091_shortest_path_in_binary_matrix.rs`](code/graph_traversal/04_lc1091_shortest_path_in_binary_matrix.rs) |
| 08 | Word Ladder (LC #127) | Hard | D1: Traversal | BFS Level-Order + Implicit State Graph | ✅ Mastered | [`05_lc127_word_ladder.rs`](code/graph_traversal/05_lc127_word_ladder.rs) |
| 09 | Clone Graph (LC #133) | Medium | D1: Traversal | BFS/DFS + HashMap Cloning | ⏸️ Paused (No Rust on LC · Revision) | — |
| 10 | DFS Post-Order Topo Sort (LC #210 Alt · 3D) | — | D2: TopoSort | DFS Finish-Time Reversal | ↻ Revision Queue | — |
| 11 | Minimum Height Trees (LC #310) | Medium | D2: TopoSort | Inward Leaf Peeling (Tree Centroid BFS) | ✅ Mastered | [`04_lc310_minimum_height_trees.rs`](code/topological_sort/04_lc310_minimum_height_trees.rs) |
| 12 | Alien Dictionary (LC #269) | Hard | D2: TopoSort | Lexicographic DAG via Kahn's BFS | ⏸️ Paused (Paid on LC · Revision) | — |
| 13 | Network Delay Time (LC #743) | Medium | D3: Shortest | Dijkstra Min-Heap Relaxation | ✅ Mastered (7/7 · LC Accepted) | [`01_lc743_network_delay_time.rs`](code/shortest_path/01_lc743_network_delay_time.rs) · [Note](notes/shortest_path/01_dijkstra_min_heap_relaxation.md) |
| 14 | Cheapest Flights Within K Stops (LC #787) | Medium | D3: Shortest | Stops-Pruned Dijkstra / K-Round Bellman-Ford | ✅ Mastered (7/7 · LC Accepted) | [`02_lc787_cheapest_flights_within_k_stops.rs`](code/shortest_path/02_lc787_cheapest_flights_within_k_stops.rs) · [Note](notes/shortest_path/03_bellman_ford_k_stops.md) |
| 15 | Build Union-Find (DSU) from Scratch | Core Lab | D4: DSU | Path Compression + Union by Rank + `count` | ✅ Mastered (7/7 Drills) | [`01_scratch_dsu.rs`](code/union_find/01_scratch_dsu.rs) · [Note](notes/union_find/01_scratch_dsu_rank_compression.md) |
| 16 | Number of Provinces (LC #547) | Medium | D4: DSU | Matrix-to-DSU / Component Counting | ✅ Mastered (6/6 · 0ms LC) | [`02_lc547_number_of_provinces.rs`](code/union_find/02_lc547_number_of_provinces.rs) · [Note](notes/union_find/02_provinces_matrix_dsu.md) |
| 17 | Redundant Connection (LC #684) | Medium | D4: DSU | 1-Indexed Live Undirected Cycle Detection | ✅ Mastered (6/6 · LC Accepted) | [`03_lc684_redundant_connection.rs`](code/union_find/03_lc684_redundant_connection.rs) · [Note](notes/union_find/03_undirected_cycle_detection_dsu.md) |
| 18 | Min Cost to Connect All Points (LC #1584) | Medium | D5: MST | Kruskal's MST (`sort_unstable_by_key` + `UnionFind`) | ✅ Mastered (7/7 · LC Accepted) | [`01_lc1584_min_cost_connect_points.rs`](code/mst_advanced/01_lc1584_min_cost_connect_points.rs) · [Note](notes/mst_advanced/01_kruskals_mst_dsu_sorting.md) |
