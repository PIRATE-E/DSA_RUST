# 🎯 Inward Leaf Peeling (Tree Centroid BFS) & Minimum Height Trees — Deep-Dive & Write-Behind Certificate

> **Problem Anchor:** [LeetCode #310 — Minimum Height Trees](../../code/topological_sort/04_lc310_minimum_height_trees.rs)  
> **Domain Sheet:** [Topological Sort Master Cheat Sheet](cheat_sheet.md) · **Topic Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **30-Second Takeaway:** Minimizing tree height requires finding the tree's topological center(s) (**centroids**). A tree mathematically has at most **two** centroids. By applying Kahn's Algorithm in reverse—peeling nodes with `degree == 1` (leaves) layer-by-layer inward like an onion—the tree diameter collapses by 2 per wave until $\le 2$ nodes remain in $\mathcal{O}(V)$ time and $\mathcal{O}(V)$ auxiliary space, eliminating the $O(V^2)$ brute-force BFS trap.

---

## 📺 1. Recommended Learning Video & Reference Sources

| Source | Focus | Timestamp / Chapter |
| :--- | :--- | :--- |
| **[NeetCode — Minimum Height Trees (LeetCode 310)](https://www.youtube.com/watch?v=ivl6BHJVcB0)** | Onion-peeling BFS & Centroid intuition | Step-by-step reduction from leaf perimeters to 1-2 core centroids |
| **[William Fiset — Tree Center & Centroid Finding Algorithms](https://www.youtube.com/watch?v=2hZNE_xU_uM)** | Graph theory of tree centers | Mathematical proof that any tree has exactly 1 or 2 centers |
| **[The Rust Book — Collections: VecDeque](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)** | Ring-buffer queue mechanics | $O(1)$ amortized `push_back` and `pop_front` for wave-based BFS |

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### Production Engineering Hook
In distributed systems, cluster topology design, and peer-to-peer networks (such as Kubernetes node cluster coordinators or IP multicast spanning trees), network architects need to place a centralized coordinator or telemetry broker. Placing the broker at a random leaf or fringe server introduces high network latency to distant nodes ($h = \text{diameter}$). Placing the coordinator at a **tree centroid** minimizes the worst-case hop count (round-trip time) to every edge node across the entire infrastructure.

### The Physical Metaphor — The Onion Peeling of a Forest
- **The Tree Perimeter ($V$):** A connected forest of tree branches with no circular paths (acyclic).
- **The Leaves (`degree == 1`):** The tips of the outermost twigs. They have only one connection to the rest of the tree.
- **The Onion Layers (Wavefronts):** If you take scissors and simultaneously snip off all outer twigs (`degree == 1`), the perimeter shrinks inward by 1 level everywhere at once.
- **The Neighbors' Degree Drops:** Every internal node connected to snipped twigs sees its degree drop by 1 for each snipped twig. If an internal node is stripped until only 1 connection remains, it becomes a leaf in the *next* wave.
- **The Core Core (Centroids):** You keep snipping layer by layer as long as more than 2 nodes remain (`remaining > 2`). When $1$ or $2$ nodes remain, you stop! You have reached the physical center of gravity of the entire tree.

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Dimension | Specification | Invariant Guarantee |
| :--- | :--- | :--- |
| **The Centroid Theorem** | $1 \le \text{centroids.len()} \le 2$ | Any tree has at most 2 centroids: 1 if longest path is odd length, 2 if even length. |
| **The Inward Peeling Law** | Filter `degree == 1` (Leaves) | Kahn's algorithm run from degree-1 perimeters inward, opposite to standard root-to-leaf Kahn's. |
| **Wavefront Freeze** | `wave_len = queue.len()` | All current leaves must be popped and processed in one unified wave before new leaves are peeled. |
| **Remaining Node Tracker** | `remaining -= wave_len` | Loop continues while `remaining > 2`. Stops immediately when $\le 2$ nodes remain. |
| **Trivial Base Cases** | $n \le 2 \implies (0..n)$ | Trees of size 1 or 2 are already centroids; requires zero edge peeling. |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Identifier | Rust Type & Borrow Mode | Lifetime Scope | Why This Ownership Model |
| :--- | :--- | :--- | :--- |
| `edges` | `Vec<Vec<i32>>` (Owned Input) | Function body | Read-only input edge pairs. Iterated via `.iter()` to build arena. |
| `adj_vec` | `Vec<Vec<usize>>` (Owned Arena) | Traversal duration | Zero-allocation adjacency lists. Eliminates `Rc<RefCell<Node>>` pointer fights. |
| `in_degree` | `Vec<usize>` (Owned Flat Array) | Peeling duration | Flat contiguous array storing node connection counts. Enables zero-cost decrements. |
| `wave_queue` | `VecDeque<i32>` (Owned Ring Buffer) | Peeling duration | Ring-buffer queue for level-by-level BFS wave processing. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Wave-by-Wave Inward Leaf Peeling on 6-Node Tree (LeetCode Example 2)
========================================================================================
Initial Input: n = 6, edges = [[3, 0], [3, 1], [3, 2], [3, 4], [5, 4]]
Initial Degrees: d(0)=1, d(1)=1, d(2)=1, d(3)=3, d(4)=2, d(5)=1
Remaining Nodes: 6

Initial Graph Layout:
        0       1       2
         \      |      /
          3 ─── 4 ─── 5 (Leaf)
         (3)   (2)

Initial Wave Queue (degree == 1): [0, 1, 2, 5]

┌──────┬───────────────────────┬─────────────────────────┬─────────────────────────────┐
│ Wave │ Remaining Check       │ Leaves Peeled This Wave │ Degree Updates to Neighbors │
├──────┼───────────────────────┼─────────────────────────┼─────────────────────────────┤
│ 1    │ remaining = 6 > 2     │ Pop 0                   │ degree[3]: 3 ──► 2          │
│      │ wave_len = 4          │ Pop 1                   │ degree[3]: 2 ──► 1 (New!)   │
│      │ remaining: 6 - 4 = 2  │ Pop 2                   │ degree[3]: 1 ──► 0          │
│      │ (Loop will terminate!)│ Pop 5                   │ degree[4]: 2 ──► 1 (New!)   │
│      │                       │ Push newly formed leaves│ wave_queue.push_back(3, 4)  │
├──────┼───────────────────────┼─────────────────────────┼─────────────────────────────┤
│ 2    │ remaining = 2 <= 2    │ WHILE LOOP TERMINATES!  │ No further waves peeled.    │
└──────┴───────────────────────┴─────────────────────────┴─────────────────────────────┘

Final Centroids in Queue: [3, 4]
========================================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
use std::collections::VecDeque;

impl Solution {
    pub fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        // Step 1: Guard base cases (n <= 2 nodes are already centroids)
        if n <= 2 {
            return (0..n).collect();
        }

        // Step 2: Build undirected adjacency arena and flat degree array
        let mut adj_vec: Vec<Vec<usize>> = vec![vec![]; n as usize];
        let mut in_degree = vec![0usize; n as usize];

        for bucket in edges.iter() {
            let u = bucket[0] as usize;
            let v = bucket[1] as usize;

            adj_vec[u].push(v);
            adj_vec[v].push(u);

            in_degree[u] += 1;
            in_degree[v] += 1;
        }

        // Step 3: Seed initial leaf wave (nodes with degree == 1)
        let mut wave_queue = VecDeque::<i32>::new();
        for (inx, &deg) in in_degree.iter().enumerate() {
            if deg == 1 {
                wave_queue.push_back(inx as i32);
            }
        }

        // Step 4: Peel leaves inward wave-by-wave until <= 2 nodes remain
        let mut processed_nodes: usize = 0;
        while n as usize - processed_nodes > 2 {
            let wave_len = wave_queue.len();
            processed_nodes += wave_len;

            for _ in 0..wave_len {
                let outer_leaf = wave_queue.pop_front().unwrap();

                for &inner_neib in &adj_vec[outer_leaf as usize] {
                    in_degree[inner_neib] -= 1;

                    // If neighbor becomes a new leaf, enqueue for next wave
                    if in_degree[inner_neib] == 1 {
                        wave_queue.push_back(inner_neib as i32);
                    }
                }
            }
        }

        // Step 5: Remaining elements in queue are the tree centroids!
        wave_queue.into_iter().collect()
    }
}
```

### The Plain-English Rust Mantras Unpacked:
1. **"Freeze wave length before looping:"** Snapshot `let wave_len = wave_queue.len()` before the loop to guarantee the wave is processed as an atomic discrete layer.
2. **"Flat array decrements beat hash mutations:"** Decrement `in_degree[neighbor] -= 1` in flat memory rather than deleting edges from sets or shifting vector memory.
3. **"Guard small graphs at the door:"** Handle $n \le 2$ on line 1 so the peeling loop never underflows or encounters edge-free trees.
4. **"Keep node IDs as `usize` inside the graph engine:"** Minimize casts by using `usize` internally and converting to `i32` only when building final returns.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

- **Q1: Why does `for _ in 0..wave_queue.len()` not enter an infinite loop when we push new leaves to `wave_queue` inside it?**
  - **A:** In Rust, `0..wave_queue.len()` evaluates to a `Range<usize>` value *once* at loop entry. Rust creates an iterator with that frozen upper bound; pushing to `wave_queue` inside the loop body does *not* mutate the range iterator. However, writing `let wave_len = wave_queue.len(); for _ in 0..wave_len` is considered cleaner engineering practice because it makes the intention explicit to developers from C/C++ backgrounds where `for (int i=0; i<q.size(); ++i)` would cause an infinite loop!
- **Q2: Why can a tree NEVER have 3 centroids?**
  - **A:** Suppose a tree had 3 centroids $C_1, C_2, C_3$. For all three to share the minimal maximum distance to all leaves, they would have to be mutually adjacent ($C_1-C_2$, $C_2-C_3$, $C_3-C_1$). But that forms a 3-node cycle! A tree, by definition, is acyclic. Therefore, the longest path can only have either 1 center (if diameter length is even) or 2 centers (if diameter length is odd).
- **Q3: Why can't we just run a BFS from every node and find the one with minimum max depth?**
  - **A:** Running BFS from all $V$ nodes takes $\mathcal{O}(V \cdot (V + E)) = \mathcal{O}(V^2)$ time. With $N = 2 \times 10^4$, $V^2 = 4 \times 10^8$ operations, which hits LeetCode's Time Limit Exceeded (TLE). Inward leaf peeling processes each edge and node exactly twice in $\mathcal{O}(V)$ time.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
1. **The Single-Node Boundary Crash ($n = 1$):**  
   - *What Was Considered:* Running the leaf peeling loop directly without base case checks.  
   - *Why It Failed:* When $n = 1$, `edges` is empty. Node 0 has degree 0 (not 1!), so `wave_queue` starts empty, causing `remaining > 2` check to loop or return an empty array.  
   - *The Invariant Fix:* **"Guard $n \le 2$ at the function header: `if n <= 2 { return (0..n).collect(); }`"**

### Part B — Rust Ergonomic & Compiler Pitfalls
1. **Unused Allocation Left in Scope (`res_vec`):**  
   - *What Was Written:* `let mut res_vec = Vec::<i32>::with_capacity(3);` declared but never filled or returned.  
   - *Compiler Symptom:* Unused mutable variable warning.  
   - *The 10-Second Mantra Fix:* **"Direct stream return: `wave_queue.into_iter().collect()` eliminates intermediary result vectors."**
2. **Type Churn between `i32` and `usize`:**  
   - *What Was Written:* Typing `wave_queue` as `VecDeque<i32>`, requiring `outer_leaf as usize` and `*inner_neib as i32` on every hop.  
   - *The 10-Second Mantra Fix:* **"Use `usize` for all graph indices; cast to `i32` only at the external boundary."**

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **Time Complexity:** $\mathcal{O}(V)$  
  - Building adjacency list and degree array: $\mathcal{O}(V + E) = \mathcal{O}(V + (V-1)) = \mathcal{O}(V)$.
  - Seeding initial leaves: $\mathcal{O}(V)$.
  - Peeling leaves: Each node is pushed and popped from `wave_queue` at most once. Each edge is decremented at most twice.
  - Final collection: At most 2 elements collected into `Vec<i32>`.
  - Total Time: $\mathcal{O}(V)$ linear time.
- **Space Complexity:** $\mathcal{O}(V)$  
  - Adjacency list stores $2(V - 1)$ directed entries: $\mathcal{O}(V)$.
  - `in_degree` array stores $V$ integers: $\mathcal{O}(V)$.
  - `wave_queue` holds at most $V$ nodes: $\mathcal{O}(V)$.
  - Total Space: $\mathcal{O}(V)$.

### Benchmark Performance
In our test harness (`cargo run --bin 04_lc310_minimum_height_trees`), all 6 test cases passed in **1 to 7 microseconds**:
- TC-01 (Star Tree, 1 Centroid): **7 µs**
- TC-02 (Branching Tree, 2 Centroids [3, 4]): **2 µs**
- TC-03 (Single Node $n = 1$): **1 µs**
- TC-04 (Minimal Two-Node Line $n = 2$): **1 µs**
- TC-05 (Linear 5-Node Chain): **4 µs**
- TC-06 (Symmetric Balanced Branching Tree): **4 µs**

---

## 🔗 9. Related Variations & Next Frontier Links

- 📋 **Parent Domain Cheat Sheet:** [cheat_sheet.md](cheat_sheet.md)
- 🧭 **Umbrella Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md)
- ⏮️ **Sibling Topological Sort Variations:**
  - **Course Schedule (LC #207):** [01_kahns_bfs_indegree_peeling.md](01_kahns_bfs_indegree_peeling.md) — Forward in-degree 0 peeling.
  - **Course Schedule II (LC #210):** [02_kahns_sequence_reconstruction.md](02_kahns_sequence_reconstruction.md) — Linear sequence accumulation.
  - **Find Eventual Safe States (LC #802):** [03_3state_directed_dfs_cycle_coloring.md](03_3state_directed_dfs_cycle_coloring.md) — 3-State DFS back-edge coloring.
- ⏭️ **Direct Next Frontier Links:**
  - **Alien Dictionary (LC #269):** Lexicographic DAG construction + Kahn's BFS (Closes Domain 2 at 100% 🟢!).
  - **Shortest Path (Domain 3 / Engine 4B):** Dijkstra's algorithm with `BinaryHeap<Reverse<(cost, node)>>`.
