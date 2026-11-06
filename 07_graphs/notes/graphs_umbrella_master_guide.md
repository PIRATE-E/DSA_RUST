# 🧭 Graphs Master Guide — 30-Second Routing & Python ↔ Rust Paradigm

> **Primary Objective:** Within 30 seconds of reading any Graph interview prompt, route to the exact pattern domain, state the CPython ↔ Rust memory shift, and know the compiler rules guarding it.
> **Foundational Grounding:** [Graph Data Structure Explained](graph_explained_cheat_sheet_note.md) (Read first if terms like In-Degree, DAG, or Adjacency Lists feel unfamiliar!)
> **Python Anchor:** Python graphs typically live as `dict[node, list[neighbor]]` with heap-allocated `PyObject*` pointers per edge. In Rust, graphs live as flat, contiguous `Vec<Vec<usize>>` index arenas with zero-pointer indirection and cache-line locality.

---

## 📺 1. Curated Learning Sources

| Source | Topic / Focus | Why This Source |
| :--- | :--- | :--- |
| **[NeetCode Graph Playlist](https://www.youtube.com/playlist?list=PLot-Xpze53ldBT_7QA8NVot219jYLr_GI)** | Visual Traversal, Kahn's Algo, Dijkstra | Clear visual intuition, step-by-step whiteboard traces without academic clutter. |
| **[William Fiset — Graph Theory](https://www.youtube.com/playlist?list=PLDV1Zeh2NRsDGO4--qE8yH72HFL1Km93P)** | DSU, Topological Sort, Shortest Path | Gold standard for algorithmic invariants, edge-case analysis, and code walkthroughs. |
| **[Striver's A2Z Graph Series](https://takeuforward.org/strivers-a2z-dsa-course/strivers-a2z-dsa-course-sheet-2/)** | BFS/DFS, Multi-Source BFS, Bipartite | Exhaustive interview taxonomy, matrix/grid graph transformations. |
| **[The Rust Programming Language (Book)](https://doc.rust-lang.org/book/)** | Ownership, Slices, `VecDeque` | Grounding memory mechanics: why adjacency lists beat node-pointer graphs. |

---

## 🐍 2. Python ↔ Rust Rosetta Stone

| Python Idiom / Runtime | Rust Zero-Cost Idiom | Memory & Runtime Reality |
| :--- | :--- | :--- |
| `graph = defaultdict(list)` | `let mut graph: Vec<Vec<usize>> = vec![vec![]; n];` | Python allocates a hash table with linked-list buckets; Rust pre-allocates an indexed contiguous vector array with direct memory offsets. |
| `visited = set()` | `let mut visited: Vec<bool> = vec![false; n];` | `HashSet<usize>` incurs hash computation and pointer dereferencing. A flat `Vec<bool>` provides $O(1)$ L1/L2 cache hits. |
| `queue = collections.deque([start])` | `let mut queue = VecDeque::new(); queue.push_back(start);` | Python's `deque` is a doubly-linked block list; Rust's `VecDeque` is a contiguous ring buffer with zero per-node allocation overhead. |
| `for neighbor in graph[u]:` | `for &v in &graph[u] {` | Python increments pointer ref-counts; Rust borrows the neighbor slice `&[usize]` and dereferences the integer by copy. |
| `heapq.heappush(pq, (cost, u))` | `pq.push(Reverse((cost, u)));` | Python's `heapq` is a Min-Heap by default. Rust's `BinaryHeap` is a Max-Heap by default; `Reverse` inverts ordering with zero runtime cost. |
| `sys.setrecursionlimit(100000)` | Explicit stack via `Vec<usize>` (Iterative DFS) | Python can dynamically inflate recursion limit; Rust threads default to 2–8 MB stack frames. Deep graph recursion (>50k nodes) must use iterative stack to prevent stack overflow. |

---

## 🧭 3. 30-Second Topic Decision Tree

```text
Title: 30-Second Graph Prompt-to-Domain Routing Tree
========================================================================================
Prompt gives Nodes, Edges, Dependencies, or 2D Grids?
│
├─► 1. Does the problem specify a WEIGHTED graph and ask for MINIMUM COST / SHORTEST TIME?
│      ├── Weights are non-negative (≥ 0)?
│      │   └── YES ──► [Domain 3: Shortest Path] — Dijkstra with BinaryHeap<Reverse<(Cost, Node)>>
│      ├── Weights are only 0 or 1?
│      │   └── YES ──► [Domain 3: Shortest Path] — 0-1 BFS with VecDeque (push_front for 0, push_back for 1)
│      └── Weights can be negative, or detect negative cycles?
│          └── YES ──► [Domain 3: Shortest Path] — Bellman-Ford
│
├─► 2. Does the problem ask to ORDER tasks with PREREQUISITES, build systems, or detect cycles in DIRECTED graphs?
│      └── YES ──► [Domain 2: Topological Sort] — Kahn's Algorithm (in-degree queue) or DFS Post-Order
│
├─► 3. Does the problem ask for DYNAMIC CONNECTIVITY, merging sets, or cycle detection in UNDIRECTED edge streams?
│      └── YES ──► [Domain 4: Union-Find (DSU)] — Disjoint Set Union with Path Compression & Rank
│
├─► 4. Does the problem ask to CONNECT ALL NODES with minimum total edge cost (no cycles)?
│      └── YES ──► [Domain 5: MST & Advanced] — Kruskal's (Sort + DSU) or Prim's (Min-Heap)
│
└─► 5. Does the problem ask for CONNECTED COMPONENTS, flood fill, unweighted shortest hop, or grid paths?
       ├── Unweighted shortest distance / level-by-level / simultaneous spread?
       │   └── YES ──► [Domain 1: Graph Traversal] — BFS Wavefront (`VecDeque`)
       └── Explore all paths / connected islands / reachability / cycle check?
           └── YES ──► [Domain 1: Graph Traversal] — DFS Deep Dive (Recursive / Explicit Stack)
========================================================================================
```

---

## ⚖️ 4. Domain Contrast & Dual Invariant Matrix

| Domain | Core Algorithmic Invariant | Rust Ownership / Borrow Mode | Fatal Pythonic Trap | Time & Space Target |
| :--- | :--- | :--- | :--- | :--- |
| **Domain 1: Graph Traversal (BFS & DFS)** | BFS: Process all distance $d$ nodes before any $d+1$.<br>DFS: Deep dive along one branch to dead end before backtracking. | `&Vec<Vec<usize>>` immutable graph borrow; `&mut Vec<bool>` mutable visited tracker. | Re-visiting nodes due to missing `visited[start] = true` at push time (causes queue explosion). | Time: $O(V + E)$<br>Space: $O(V)$ |
| **Domain 2: Topological Sort & DAG** | Every directed edge $u \to v$ guarantees $u$ appears before $v$ in linear ordering. | Owned `Vec<u32>` in-degree counts; `VecDeque<usize>` zero-degree queue. | Using DFS post-order without tracking an active recursion stack (misses cycles completely). | Time: $O(V + E)$<br>Space: $O(V)$ |
| **Domain 3: Shortest Path** | Settled distance invariant: when node $u$ is popped from Min-Heap, `dist[u]` is globally optimal. | `BinaryHeap<Reverse<(u64, usize)>>` owns frontier; `&mut Vec<u64>` owns distance table. | Storing floats or un-inverted tuples in `BinaryHeap` (extracts maximum instead of minimum). | Dijkstra: $O((V + E) \log V)$<br>Space: $O(V)$ |
| **Domain 4: Union-Find (DSU)** | Equivalence classes: two elements share an identical representative root if and only if connected. | `&mut self` on `find()` due to path compression mutating the `parent` vector. | Forgetting path compression, causing trees to degenerate into linked lists ($O(N)$ operations). | Operations: $\approx O(\alpha(V)) \approx O(1)$<br>Space: $O(V)$ |
| **Domain 5: MST & Advanced** | Tree property: exactly $V - 1$ edges connecting all $V$ vertices with minimal sum of weights. | Kruskal owns `Vec<(Weight, usize, usize)>` sorted; Prim borrows adjacency list. | Trying to run Kruskal without sorting edges first or forgetting cycle check via DSU. | Kruskal: $O(E \log E)$<br>Prim: $O(E \log V)$ |

---

## 📈 5. Cognitive Learning Curve (Which Domain First & Why)

```text
Title: Topic 7 (Graphs) Cognitive Difficulty Progression
========================================================================================
Complexity
  ▲
  │                                                         [Domain 5: MST & Advanced]
  │                                                         Kruskal (Sort + DSU) & Prim (Heap)
  │                                                       ▲ (LC #1584, LC #785)
  │                                                       │
  │                                   [Domain 3: Shortest]│
  │                                   Dijkstra & 0-1 BFS  │
  │                                   (LC #743, LC #787)  │
  │                                 ▲                     │
  │             [Domain 2: TopoSort]│ [Domain 4: DSU]     │
  │             Kahn's & DAG cycles │ Disjoint Set Union  │
  │             (LC #207, LC #210)  │ (LC #547, LC #684)  │
  │           ▲                     ▲                     │
  │ [Domain 1: Traversal]           │                     │
  │ BFS Wavefront & DFS Dive        │                     │
  │ (LC #200, LC #994, LC #133)     │                     │
  └───────────┴─────────────────────┴─────────────────────┴─────────────────────────►
           Phase 1               Phase 2               Phase 3               Phase 4
        (Foundation)          (Direct DAG)          (Pushed Frontier)      (Boss Level)
         Base Camp            Steady Trail            Steep Grade         Peak Mastery
========================================================================================
```

- **Phase 1 — Domain 1 (Graph Traversal):** The absolute foundation. If you cannot fluently construct an adjacency list `Vec<Vec<usize>>` and drive a BFS queue or DFS recursion, every subsequent domain will fail. Metaphor: *Learning to walk before running.*
- **Phase 2 — Domain 2 (Topological Sort) & Domain 4 (Union-Find):**
  - Domain 2 treats directed graphs as dependency trees (e.g., compile steps, course prerequisites).
  - Domain 4 introduces dynamic set partitioning without traversal queues. It is self-contained, elegant, and blazing fast.
- **Phase 3 — Domain 3 (Shortest Path):** Combines Domain 1 (BFS) with **Topic 06 (BinaryHeap)**! Dijkstra is literally *BFS powered by a Min-Heap priority queue*.
- **Phase 4 — Domain 5 (MST & Advanced Patterns):** The culmination. Prim's algorithm connects Dijkstra's heap logic; Kruskal's algorithm connects Edge Sorting with Domain 4's Union-Find.

### 🧠 Conceptual Engine-Based Learning Map (Actual Study Order: Engine 1 $\to$ 4C)

> **Important Revision Anchor:** You did **not** study Domains 1 $\to$ 5 mechanically in raw folder order. You climbed the conceptual **Engine Ladder** below (completing Part I Unweighted World 100% first, then entering Part II Weighted World). Each Engine maps cleanly to its home Domain folder:

```text
PART I: UNWEIGHTED WORLD (100% Core Complete ✅ — 12 Solved in Graphs)
  [✓] Engine 1 (Undirected DFS & Flood-Fill)      ──► Domain 1: #1971, #200
  [✓] Engine 2 (Wave BFS & Implicit State-Space)  ──► Domain 1: #994, #1091, #127
  [✓] Engine 3 (Directed DAGs, 3-State & Peeling) ──► Domain 2: #207, #210, #802, #310
  [✓] Engine 4A (Disjoint Set Union / DSU Struct) ──► Domain 4: 01_scratch_dsu, #547, #684

PART II: WEIGHTED WORLD (100% Core Active Track Complete ✅ — 3 Solved, Optionals Below)
  [✓]  Engine 4B (Dijkstra Min-Heap + K-Stops)    ──► Domain 3: #743 ✅, #787 ✅ (Opt: #1631)
  [✓]  Engine 4C (MST Kruskal/Prim & Bipartite)   ──► Domain 5: #1584 ✅ (Opt: #785 Bipartite)
```

---

## 🛡️ 6. Compiler Enforcement & Panic Map

| Error / Panic Code | Compiler / Runtime Cause | Bug Prevented | 10s Rust Mantra Fix |
| :--- | :--- | :--- | :--- |
| `attempt to subtract with overflow` (`usize`) | Doing `row - 1` when `row == 0` during 4-directional grid neighbor expansion. | Silent memory wrap-around to $2^{64}-1$ leading to massive out-of-bounds segfaults. | Check bounds before subtraction: `if r > 0 { queue.push_back((r - 1, c)); }` or use signed deltas with safe casting. |
| `error[E0502]: cannot borrow *graph as mutable because it is also borrowed as immutable` | Attempting to mutate an adjacency list or push new nodes while iterating over `&graph[u]`. | Iterator invalidation and dangling pointer memory corruption. | Collect modifications into a separate buffer first, or update a secondary state vector (`visited`, `dist`). |
| `thread 'main' has overflowed its stack` | Deep recursive DFS on dense or long-chain graphs (e.g., $10^5$ nodes on default thread stack). | Unrecoverable stack overflow crash in production. | Switch from recursive DFS to iterative DFS using an explicit heap-allocated `Vec<usize>` stack. |
| `BinaryHeap` extracting largest instead of smallest | Storing raw `(cost, node)` tuples inside `BinaryHeap` without `Reverse`. | Algorithmic failure: Dijkstra explores the most expensive paths first. | Wrap elements in `std::cmp::Reverse`: `BinaryHeap<Reverse<(u64, usize)>>`. |
| `error[E0499]: cannot borrow *self as mutable more than once` | Calling `uf.find(u)` and `uf.find(v)` inside the same parameter list of a helper function. | Aliased mutable pointers breaking Rust's XOR aliasability rule. | Evaluate sequentially: `let root_u = uf.find(u); let root_v = uf.find(v);`. |

---

## 🗺️ 7. Domain Registry & Navigation Index

| Domain | Directory Link | Focus | Status |
| :--- | :--- | :--- | :--- |
| **Domain 1: Graph Traversal** | [`graph_traversal/README.md`](graph_traversal/README.md) | BFS Wavefront, DFS Deep Dive, Grid Islands, Implicit State-Space BFS | 🟢 Free Track Complete (`5/6` · `#133` `⏸️` Revision) |
| **Domain 2: Topological Sort** | [`topological_sort/README.md`](topological_sort/README.md) | Kahn's In-Degree BFS, 3-State DFS, Leaf Peeling | ⏸️ Revision Queue (`4/6` · `3D` & `#269` `⏸️` Revision) |
| **Domain 3: Shortest Path** | [`shortest_path/README.md`](shortest_path/README.md) | Dijkstra (`BinaryHeap<Reverse>`), K-Stops Pruning, 0-1 BFS (`#743` ✅, `#787` ✅) | 🟢 Chapter 4B Complete (`2/2` · Optional `#1631` / `#1368`) |
| **Domain 4: Union-Find (DSU)** | [`union_find/README.md`](union_find/README.md) | Path Compression, Union by Rank, Matrix Components & Live Cycles (`01_scratch_dsu` ✅, `#547` ✅, `#684` ✅) | 🟢 Chapter 4A Complete (`3/3` · Optional `#1319` / `#721`) |
| **Domain 5: MST & Advanced** | [`mst_advanced/README.md`](mst_advanced/README.md) | Kruskal's (`Sort + DSU` `#1584` ✅), Prim's, Bipartite 2-Coloring | 🟢 Core Boss Complete (`1/1` · Optional `#785` Bipartite / Prim Alt) |

---

## ⏳ 8. Concept Manifest Boundaries & Deferral Map

To keep graph mastery strictly anchored to high-frequency SDE interview patterns without getting bogged down in esoteric academia, the following boundaries are established:

| Concept / Technique | Deferred To | Rationale & Practical Alternative |
| :--- | :--- | :--- |
| **Pointer-Linked Graph Nodes (`Rc<RefCell<Node>>`)** | ❌ Strictly Avoided | Complex circular reference cycles and runtime borrow crashes. We enforce **Contiguous Index Arenas (`Vec<Vec<usize>>`)** for 100% of graph problems. |
| **Concurrent Graph Traversal** | `learn_rust` Topic 08 (Concurrency) | Lock contention, `Arc<Mutex<Graph>>`, and rayon work-stealing belong in multithreading systems study, not sequential algorithmic drills. |
| **Production Graph Libraries (`petgraph`)** | External Systems Engineering | In technical interviews, third-party crates are prohibited. All primitives must be built using Rust's `std` library (`Vec`, `VecDeque`, `BinaryHeap`). |
| **Network Flow (Ford-Fulkerson, Dinic's)** | Advanced Competitive Programming | Extremely low interview frequency (<0.1%) with heavy mathematical setup. |
| **Heuristic Search ($A^*$ Algorithm)** | Specialized Robotics / AI Study | Requires domain-specific heuristic functions; standard Dijkstra and BFS cover 100% of interview pathfinding. |
