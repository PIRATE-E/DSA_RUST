# 🌉 Minimum Spanning Trees & Advanced Patterns Cheat Sheet & 30-Second Invariants

> **Primary Objective:** Within 30 seconds of reading an all-connected minimum-cost or two-colorable graph prompt, choose between Kruskal's and Prim's algorithm, leverage Domain 4's `UnionFind` or Topic 06's `BinaryHeap`, and output the minimal edge weight sum.
> **Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md) · **Domain Index:** [README.md](README.md)

---

## 📺 1. Curated Learning Sources

| Source | Focus | Key Takeaway |
| :--- | :--- | :--- |
| **[William Fiset — Kruskal's & Prim's Algorithms](https://www.youtube.com/playlist?list=PLDV1Zeh2NRsDGO4--qE8yH72HFL1Km93P)** | MST Mechanics & Cut Property | Visualizing how greedy edge choices guarantee global optimality. |
| **[NeetCode — Min Cost to Connect All Points](https://www.youtube.com/watch?v=f7JOBJIC-NA)** | Kruskal vs Prim LeetCode Walkthrough | Comparing Prim's dense matrix performance vs Kruskal's edge sorting. |
| **[Rust Slice Docs — `sort_unstable_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable_by_key)** | Zero-cost edge sorting | In-place cache-friendly Quicksort variant without allocating auxiliary buffers. |

---

## 🧭 2. 30-Second Archetype Decision Tree (Prompt ──► Exact Pattern + Rust Type)

```text
Title: MST & Advanced Graph Patterns Decision Tree
========================================================================================
Prompt asks to connect all vertices with minimum cost, or test 2-colorability?
│
├─► 1. Does the problem ask to CONNECT ALL POINTS / CITIES with MINIMUM TOTAL COST?
│      ├── Is the graph SPARSE (few edges, E << V^2)?
│      │   └── YES ──► Archetype 01: Kruskal's Algorithm
│      │               - Sort edge vector: `edges.sort_unstable_by_key(|e| e.0)`
│      │               - Union-Find: add edge if `uf.union(u, v)` returns true
│      └── Is the graph DENSE (all pairs connected, e.g., points in 2D space)?
│          └── YES ──► Archetype 02: Prim's Algorithm
│                      - `BinaryHeap<Reverse<(Cost, Node)>>`
│
├─► 2. Does the problem ask if graph vertices can be partitioned into TWO CONFLICT-FREE GROUPS?
│      └── YES ──► Archetype 03: Bipartite 2-Coloring via BFS or DFS
│                  - `enum Color { Uncolored, Red, Blue }`
│
└─► 3. Does the problem ask for CRITICAL CONNECTIONS / BRIDGES (single points of failure)?
       └── YES ──► Archetype 04: Tarjan's Bridge Detection via Discovery & Low-Link Values
========================================================================================
```

---

## ⚖️ 3. Dual Invariant Matrix (Algorithmic Target Matrix + Rust Read/Write Borrow Matrix)

### 3.1 Algorithmic Target Matrix

| Algorithm | Graph Type Preferred | Core Algorithmic Invariant | Complexity |
| :--- | :--- | :--- | :--- |
| **Kruskal's MST** | Sparse graphs ($E \ll V^2$) | Greedily picks the globally cheapest available edge that does not form a cycle. Exactly $V-1$ edges chosen. | Time: $O(E \log E)$<br>Space: $O(V + E)$ |
| **Prim's MST** | Dense graphs ($E \approx V^2$) | Greedily picks the cheapest edge bridging the settled vertex set to the unsettled vertex set. | Time: $O(E \log V)$<br>Space: $O(V)$ |
| **Bipartite 2-Coloring** | Any undirected graph | No two adjacent vertices share the identical color: $\text{color}[u] \neq \text{color}[v]$. | Time: $O(V + E)$<br>Space: $O(V)$ |

### 3.2 Rust Ownership & Borrowing Matrix

| Structure / Variable | Ownership & Borrow Mode | Lifetime Scope | Why This Model |
| :--- | :--- | :--- | :--- |
| `edges` (Kruskal) | Mutable owned `Vec<(u64, usize, usize)>` | Local | In-place sorting by cost without allocating secondary buffers. |
| `uf` (Kruskal) | Mutable owned `UnionFind` | Duration of Kruskal | Validates acyclic edge addition and tracks connected components. |
| `heap` (Prim) | Owned `BinaryHeap<Reverse<(u64, usize)>>` | Duration of Prim | Maintains cut-frontier edges leaving the spanning tree. |
| `colors` (Bipartite) | Mutable owned `Vec<Color>` | Traversal duration | Tracks alternating assignments across disjoint components. |

---

## 🐍 4. CPython ↔ Rust Bridge Delta (Family-Specific Memory & Runtime Contrast)

| Feature | Python MST Approach | Rust High-Performance MST Approach |
| :--- | :--- | :--- |
| **Edge Sorting** | `edges.sort(key=lambda x: x[0])` (Timsort with `PyObject` wrappers) | `edges.sort_unstable_by_key(|e| e.0);` (in-place zero-allocation Quicksort). |
| **Tuple Representation** | `(weight, u, v)` (3 boxed `PyObject` pointers) | `(u64, usize, usize)` (24 contiguous bytes on stack, 0 pointer hops). |
| **Color Representation** | Integer codes `0, 1, -1` | Rust `enum Color { Uncolored, Red, Blue }` with pattern matching. |
| **Prim's Priority Queue**| `heapq` Min-Heap | `BinaryHeap<Reverse<(u64, usize)>>` (reusing Topic 06 skills!). |

---

## 🧠 5. Physical Metaphor Register (1:1 Physical Analogy per Mechanism)

1. **Kruskal's Algorithm — The Cheapest Road Contractor:**
   A government has a map of all possible roads connecting cities and their construction bids. The minister sorts all bids from cheapest to most expensive. They approve the cheapest road, then the second cheapest, skipping any road whose endpoints are already connected by previously approved roads (using Union-Find). They stop the exact moment all cities form a single network ($V - 1$ roads).
2. **Prim's Algorithm — Growing a Crystal from a Seed:**
   Start at a single seed crystal. Look at all bonds reaching outward to neighboring molecules. Pick the strongest (cheapest) bond and fuse that molecule into the crystal. Now expand the search to bonds reaching outward from the enlarged crystal. Repeat until every molecule is fused into the solid lattice.
3. **Bipartite Verification — Red vs. Blue Jerseys:**
   A referee must divide athletes into two teams (Red vs. Blue) such that athletes who are rivals (connected by an edge) never play on the same team. If the referee tries to assign a color to an athlete and discovers they are already wearing the same color jersey as their rival, the league cannot be partitioned (graph is not bipartite).

---

## 🛠️ 6. Idiomatic Rust Syntax Bank (Runnable ≤25-line Templates with Invariant Comments)

### Template 1: Canonical Kruskal's MST (Sorting + DSU)

```rust
// Assumes UnionFind struct from Domain 4
pub fn kruskal_mst(n: usize, mut edges: Vec<(u64, usize, usize)>) -> Option<u64> {
    // Sort edges ascending by weight (unstable is faster and zero-allocation)
    edges.sort_unstable_by_key(|e| e.0);

    let mut uf = UnionFind::new(n);
    let mut total_weight = 0u64;
    let mut edges_count = 0;

    for (weight, u, v) in edges {
        if uf.union(u, v) {
            total_weight += weight;
            edges_count += 1;
            // Invariant: An MST on N vertices has exactly N - 1 edges
            if edges_count == n - 1 {
                return Some(total_weight);
            }
        }
    }
    if n <= 1 { Some(0) } else { None } // Disconnected if edges_count < n - 1
}
```

### Template 2: Canonical Bipartite 2-Coloring Check (BFS)

```rust
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Color { Uncolored, Red, Blue }

impl Color {
    fn opposite(self) -> Self {
        match self {
            Color::Red => Color::Blue,
            Color::Blue => Color::Red,
            Color::Uncolored => Color::Uncolored,
        }
    }
}

pub fn is_bipartite(graph: &[Vec<usize>]) -> bool {
    let n = graph.len();
    let mut colors = vec![Color::Uncolored; n];
    let mut queue = VecDeque::new();

    for start in 0..n {
        if colors[start] != Color::Uncolored { continue; }
        colors[start] = Color::Red;
        queue.push_back(start);

        while let Some(curr) = queue.pop_front() {
            let neighbor_color = colors[curr].opposite();
            for &neighbor in &graph[curr] {
                if colors[neighbor] == Color::Uncolored {
                    colors[neighbor] = neighbor_color;
                    queue.push_back(neighbor);
                } else if colors[neighbor] != neighbor_color {
                    return false; // Conflict detected: not bipartite!
                }
            }
        }
    }
    true
}
```

---

## 🔬 7. Visual Memory Model (Fenced ASCII Stack/Heap/Guard Layout + State Table)

```text
Title: Kruskal's Greedy Edge Selection & Forest Merging
========================================================================================
Vertices: 4 (0, 1, 2, 3). Edges sorted by weight:
1. (cost=1, 0, 1)  --> uf.union(0, 1) returns true!  Accepted. (Edges: 1, Cost: 1)
2. (cost=2, 1, 2)  --> uf.union(1, 2) returns true!  Accepted. (Edges: 2, Cost: 3)
3. (cost=3, 0, 2)  --> uf.union(0, 2) returns false! REJECTED (Creates cycle 0-1-2-0!)
4. (cost=4, 2, 3)  --> uf.union(2, 3) returns true!  Accepted. (Edges: 3 == 4-1). DONE!

FINAL MINIMUM SPANNING TREE:
       [0] ──(1)── [1] ──(2)── [2] ──(4)── [3]
Total Minimum Cost = 1 + 2 + 4 = 7.
========================================================================================
```

---

## 🛡️ 8. Compiler Diagnostics & Chakravyuh Decoder Table (`error[E0xxx]` ──► Why ──► Fix)

| Compiler Error | Root Cause | Plain-English Mantra & 10s Fix |
| :--- | :--- | :--- |
| `the method sort_unstable_by_key exists for struct Vec, but its trait bounds were not satisfied` | Attempted to sort by a type that does not implement `Ord` (e.g. floats). | **"Sorting keys must implement `Ord`."** Cast to integer or wrap in an ordered float. |
| `error[E0507]: cannot move out of *v which is behind a shared reference` | Pattern matching on `&Color` without `Copy` derived. | **"Derive `Copy` on small enums."** Add `#[derive(Clone, Copy, PartialEq, Eq)]`. |
| `disconnected graph not handled` | Returned `Some(total_weight)` even when `edges_count < n - 1`. | **"Verify tree edge count."** A valid spanning tree on $N$ vertices must contain exactly $N - 1$ edges. |

---

## ⚠️ 9. Condensed Trap Archive (`What You Assumed` ──► `What Compiler/Runtime Saw` ──► `10s Mantra Fix`)

1. **Trap: Using Kruskal on a Dense Graph ($V \approx 1000, E \approx 10^6$)**
   - *What You Assumed:* Kruskal is always easy to write and fast.
   - *What Actually Happened:* Generating and sorting $10^6$ edges takes massive time and memory ($O(E \log E)$).
   - *10s Mantra Fix:* **"Dense graphs ($E \approx V^2$) favor Prim's ($O(V^2)$ or $O(E \log V)$); sparse graphs favor Kruskal's."**
2. **Trap: Forgetting Disconnected Components in Bipartite Check**
   - *What You Assumed:* Running BFS from node 0 visits the whole graph.
   - *What Actually Happened:* If the graph consists of 2 disconnected components, an odd cycle in component 2 is completely missed!
   - *10s Mantra Fix:* **"Always loop through all $0 \dots N-1$ starting nodes to cover isolated components."**
3. **Trap: Edge Weight Overflow in Accumulated Sums**
   - *What You Assumed:* `total_weight` fits inside `i32`.
   - *What Actually Happened:* Summing large edge weights exceeds $2 \times 10^9$, triggering debug panic or silent wrap-around.
   - *10s Mantra Fix:* **"Accumulate spanning tree weights in `u64` or `i64`."**

---

## 🏆 10. Solved Problem Library (Problem | Archetype | Key Rust Mantra | Code & Note Links)

| # | Problem | Difficulty | Archetype | Key Rust Mantra | Code Link | Note Link | Status |
|---|---|---|---|---|---|---|---|
| 01 | Min Cost to Connect All Points (LC `#1584`) | Medium | Kruskal's MST (`sort_unstable_by_key` + Engine 4A `UnionFind`) | Upper-triangle `n * (n - 1) / 2` Manhattan pairs + `total_min_cost = 0` + break at `n - 1` edges | [`01_lc1584_min_cost_connect_points.rs`](../../code/mst_advanced/01_lc1584_min_cost_connect_points.rs) | [`01_kruskals_mst_dsu_sorting.md`](01_kruskals_mst_dsu_sorting.md) | 🟢 Mastered |

---

## ⏳ 11. Deferred Concepts (Manifest Boundary)

- **Borůvka's Algorithm:** Parallel MST algorithm; primarily useful in distributed computing frameworks (MapReduce), not standard technical interviews.
- **Dynamic MST:** Re-evaluating MST under real-time edge updates using Link-Cut Trees.

---

## 📎 12. Tier 2 Variation Notes Directory & Mini Learning Progression

> *In accordance with AGENTS.md §4.3 & §14 (Write-Behind Lifecycle), dedicated Tier 2 variation notes are authored after solving each problem.*

- 🟢 [`01_kruskals_mst_dsu_sorting.md`](01_kruskals_mst_dsu_sorting.md) — LC #1584: Greedy edge sorting (`sort_unstable_by_key`) + Engine 4A DSU acyclic joining (`7/7`, LC Accepted).
- ⏳ `02_prims_mst_heap_cut.md` — Cut-frontier expansion via min-heap / `O(N^2)` dense array.
- ⏳ `03_bipartite_two_coloring.md` — Two-color conflict checking across components.
- ⏳ `04_bridges_and_articulation_points.md` — Tarjan's low-link algorithm for critical connections.
