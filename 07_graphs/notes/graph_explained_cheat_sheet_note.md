# 🌐 Graph Data Structure Explained — First-Principles Anatomy, Terminology & Memory Representation

> **Primary Objective:** Provide a 100% complete, jargon-free foundational grounding in the **Graph Data Structure itself**—its physical intuition, terminology glossary, Tree-to-Graph bridge, and how raw problem inputs transform into cache-friendly Rust memory representations—*before* encountering any domain algorithms or routing trees.
> **Parent Topic:** [Topic 7 — Graphs](../../README.md)  
> **Master Guide:** [Graphs Umbrella Master Guide](graphs_umbrella_master_guide.md)  
> **Standard Law:** [cheatsheet_for_cheatsheet.md](../../cheatsheet_for_cheatsheet.md)

---

## 🧠 1. What is a Graph? (First-Principles Definition & Physical Metaphor)

In **Linear Data Structures** (Arrays, Linked Lists, Stacks, Queues), every element has at most **1 predecessor and 1 successor** (a straight line).  
In **Trees** (`DSA_PYTHON/05_trees`), data branches strictly downward: every node has **exactly 1 parent** (except the Root, which has none), **0 or more children**, and **zero cycles** ($E = V - 1$).

A **Graph** $G = (V, E)$ removes all hierarchy rules:
- Any node can connect to **any other node** in any direction.
- Nodes can have **multiple parents** (edges converging on a single node).
- Connections can loop back on themselves (**cycles**).
- Nodes can be isolated in disconnected groups (**islands / connected components**).

Every Tree is simply a restricted Graph (connected, undirected, acyclic), but most Graphs are **not** Trees.

```text
Title: The Structural Spectrum: Linear ──► Hierarchical (Tree) ──► Arbitrary Network (Graph)
========================================================================================
1. LINEAR (1:1 Flow)           2. TREE (1:N Hierarchy)        3. GRAPH (N:M Arbitrary Network)
   [0] ──► [1] ──► [2]                 [0] (Root)                      [0] ────────── [1]
                                      ┌───┴───┐                        │  ╲         ╱ │
   At most 1 next,                   [1]     [2]                       │    ╲     ╱   │
   at most 1 prev.                  ┌─┴─┐     │                        │      [2]     │  <-- Cycle!
                                   [3] [4]   [5]                       │     ╱   ╲    │
                                                                      [3] ──       ──[4]
                                 1 Parent per child,                              [5]  <-- Island!
                                 No cycles, 1 Root.             Any-to-any connections,
                                                                Multi-parent, loops, islands.
========================================================================================
```

### 🌍 Physical Metaphor — The Global Flight & Highway Network
- **Vertices / Nodes ($V$):** Airports or cities (e.g., Chicago, London, Tokyo, labeled `0, 1, 2, ..., n - 1`).
- **Edges ($E$):** Flights or highways linking two cities `(u, v)`.
- **Undirected Edge (`u <──► v`):** A two-way highway between two cities—if you can drive from $u$ to $v$, you can drive back from $v$ to $u$.
- **Directed Edge (`u ──► v`):** A one-way flight, a river flowing downhill, or a Cargo crate dependency (`crate A` must compile before `crate B`). Traversal flows only in the direction of the arrow.
- **Edge Weight ($w$):** The toll price, ticket cost, distance in kilometers, or latency in milliseconds along connection `(u, v)`.

---

## 📖 2. The Comprehensive Graph Jargon & Terminology Decoder

Before reading any algorithm sheet, anchor every technical term to its plain-English meaning:

| Term | Plain-English Meaning (4–12 Words) | Mathematical / Structural Reality | Practical Code / SDE Implication |
| :--- | :--- | :--- | :--- |
| **Vertex / Node ($V$)** | A single entity, location, or state in the network. | Total count $V = \|V\|$ (usually indexed $0 \dots N-1$). | Represents the outer length of your graph array: `vec![vec![]; n]`. |
| **Edge ($E$)** | A connection linking two vertices $u$ and $v$. | Total count $E = \|E\|$. In simple graphs: $0 \le E \le V(V-1)$. | Stored as items inside neighbor vectors `graph[u].push(v)`. |
| **Adjacent (Neighbor)** | Two vertices sharing an immediate, direct edge. | $v$ is adjacent to $u \iff (u, v) \in E$. | Found by iterating `for &v in &graph[u]`. |
| **Degree (`deg(u)`)** | Number of edges touching node $u$ (undirected). | $\sum_{u \in V} \text{deg}(u) = 2E$ (Handshaking Lemma). | Size of neighbor list: `graph[u].len()`. |
| **In-Degree (`in_deg[u]`)** | Number of arrows pointing **into** node $u$ ($x \to u$). | In directed graphs: how many incoming prerequisites $u$ has. | Critical for **Kahn's Topological Sort**: queue starts where `in_degree == 0`! |
| **Out-Degree (`out_deg[u]`)** | Number of arrows pointing **out from** node $u$ ($u \to y$). | Number of downstream tasks or destinations reachable from $u$. | Equals `graph[u].len()` in a directed adjacency list. |
| **Path & Simple Path** | A sequence of edges leading from a start node to a target. | Simple path = no repeated vertices along the walk. | Found via BFS (shortest hops) or DFS (any valid route). |
| **Cycle** | A closed path that starts and ends at the exact same vertex. | A path $v_0 \to v_1 \to \dots \to v_0$ with distinct edges. | **The infinite loop trap.** Requires a `visited` array to prevent endless cycling. |
| **DAG (Directed Acyclic Graph)** | A directed graph with one-way arrows and **zero cycles**. | No path allows returning to an ancestor. | **The ONLY graph type that allows a Topological Sort.** |
| **Connected Component** | An isolated island of nodes reachable from one another. | Maximal subgraph where a path exists between any two nodes. | Counted using DFS, BFS, or Union-Find (e.g., LC #200 Number of Islands). |
| **Strongly Connected Component (SCC)** | In directed graphs: every node in the group can reach every other node. | Bidirectional reachability across all pairs in the subset. | Advanced topic (Tarjan / Kosaraju); rarely tested in standard interviews. |
| **Dense vs. Sparse** | Almost every node connected ($E \approx V^2$) vs. few edges ($E \ll V^2$). | Sparse: road networks, social trees; Dense: all-to-all flight matrices. | Sparse $\implies$ Adjacency List; Dense $\implies$ Adjacency Matrix. |
| **Bipartite** | Graph nodes can be split into two groups with no intra-group edges. | Can be 2-colored (e.g., Red vs. Blue) with no conflicts. | Tested via 2-color BFS/DFS (e.g., LC #785 Is Graph Bipartite?). |
| **Bridge / Cut-Edge** | An edge whose removal disconnects the graph into more pieces. | Critical single point of failure in network infrastructure. | Solved via Tarjan's discovery-time low-link values (LC #1192). |

---

## 🌉 3. The Tree ↔ Graph Mental Bridge (Why You Already Know 80% of This)

Learners often fear graphs because they think it is an entirely new mathematical universe. It is not. **A Tree is merely a Graph that wears 3 pairs of handcuffs**:

```text
Title: The Mathematical Hierarchy of Graph Families
========================================================================================
   ┌────────────────────────────────────────────────────────┐
   │ GENERAL GRAPHS                                         │  Arbitrary edges, cycles,
   │                                                        │  disconnected islands.
   │   ┌────────────────────────────────────────────────┐   │
   │   │ DIRECTED ACYCLIC GRAPHS (DAGs)                 │   │  One-way arrows,
   │   │                                                │   │  ZERO cycles.
   │   │   ┌────────────────────────────────────────┐   │   │
   │   │   │ TREES                                  │   │   │  1 Unique Root,
   │   │   │                                        │   │   │  Exactly 1 parent per child,
   │   │   │                                        │   │   │  E = V - 1 edges,
   │   │   │                                        │   │   │  Guaranteed connected!
   │   │   └────────────────────────────────────────┘   │   │
   │   └────────────────────────────────────────────────┘   │
   └────────────────────────────────────────────────────────┘
========================================================================================
```

### Why Tree Traversal Needs No `visited` Array, but Graph Traversal Does
- In a **Tree**, you start at the root and move downward to children. You never go upward because children don't point to parents. Infinite loops are physically impossible!
- In a **Graph**, node $A$ connects to $B$, and $B$ connects to $A$. If you do not mark $A$ as seen, your code will bounce between $A$ and $B$ forever until your call stack or memory blows up.

> **The 1-Line Graph Secret:**  
> $\text{Graph Algorithm} = \text{Tree Algorithm} + \text{Visited Tracker (\textbf{Vec<bool>})}$.

```text
Title: Code Comparison: Tree BFS vs. Graph BFS
========================================================================================
TREE LEVEL-ORDER BFS (Topic 05)            GRAPH BFS (Topic 07 — Domain 1)
----------------------------------------   ----------------------------------------
let mut queue = VecDeque::new();           let mut visited = vec![false; n];
queue.push_back(root);                     let mut queue = VecDeque::new();

                                           visited[start] = true; // <-- WRISTBAND!
                                           queue.push_back(start);

while let Some(node) = queue.pop_front() { while let Some(u) = queue.pop_front() {
    for child in node.children {               for &v in &graph[u] {
        queue.push_back(child);                    if !visited[v] {
    }                                                  visited[v] = true; // <-- SKIP IF SEEN!
}                                                      queue.push_back(v);
                                                   }
                                               }
                                           }
========================================================================================
```

---

## 🏗️ 4. The 4 Memory Representations & Input Construction Blueprints

In technical interviews, problems **never** hand you a ready-to-traverse graph object. You are handed raw data (usually an **Edge List** like `[[0, 1], [0, 2], [1, 2]]` or a **2D Matrix Grid**) and you must construct the in-memory representation yourself.

### Why is it called an "Adjacency List"?
Because for every vertex index $u \in [0, n-1]$, `graph[u]` stores a **list of all vertices immediately *adjacent* to $u$** (its 1-hop neighbors).

```text
Title: Transforming a Raw Edge List into a Contiguous Adjacency List
========================================================================================
RAW PROBLEM INPUT:
  n = 4  (Vertices: 0, 1, 2, 3)
  edges = [[0, 1], [0, 2], [1, 2], [2, 3]]  (Undirected Highway Connections)

STEP 1: Allocate 4 empty neighbor vectors:
  let mut graph: Vec<Vec<usize>> = vec![vec![]; 4];

STEP 2: Iterate edges and push endpoints:
  For edge [0, 1]: graph[0].push(1), graph[1].push(0)
  For edge [0, 2]: graph[0].push(2), graph[2].push(0)
  For edge [1, 2]: graph[1].push(2), graph[2].push(1)
  For edge [2, 3]: graph[2].push(3), graph[3].push(2)

FINAL IN-MEMORY STRUCTURE:
  Index u (Vertex)     Adjacent Neighbors List (graph[u])
  ┌──────────────┐     ┌──────────────┐
  │ graph[0]     ├────►│ [ 1, 2 ]     │  (0 reaches 1 and 2)
  ├──────────────┤     ├──────────────┤
  │ graph[1]     ├────►│ [ 0, 2 ]     │  (1 reaches 0 and 2)
  ├──────────────┤     ├──────────────┤
  │ graph[2]     ├────►│ [ 0, 1, 3 ]  │  (2 reaches 0, 1, and 3)
  ├──────────────┤     ├──────────────┤
  │ graph[3]     ├────►│ [ 2 ]        │  (3 reaches only 2)
  └──────────────┘     └──────────────┘
========================================================================================
```

### Representation Comparison Matrix

| Representation | Rust In-Memory Type | Space Cost | Iterate Neighbors | Check Edge $(u, v)$ | Ideal Interview Use Case |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1. Unweighted Adjacency List** | `Vec<Vec<usize>>` | $\mathcal{O}(V + E)$ | $\mathcal{O}(\text{deg}(u))$ ⚡ | $\mathcal{O}(\text{deg}(u))$ | **Default (90% of problems):** BFS, DFS, Kahn's TopoSort, Connected Components. |
| **2. Weighted Adjacency List** | `Vec<Vec<(usize, u64)>>` | $\mathcal{O}(V + E)$ | $\mathcal{O}(\text{deg}(u))$ ⚡ | $\mathcal{O}(\text{deg}(u))$ | **Dijkstra & Prim's MST:** Storing `(neighbor_node, edge_weight)` tuples. |
| **3. Raw Edge List** | `Vec<(u64, usize, usize)>` | $\mathcal{O}(E)$ | $\mathcal{O}(E)$ ❌ | $\mathcal{O}(E)$ ❌ | **Kruskal's MST & Bellman-Ford:** Sorting all edges by cost or relaxing all edges iteratively. |
| **4. Adjacency Matrix** | `Vec<Vec<i32>>` | $\mathcal{O}(V^2)$ ❌ | $\mathcal{O}(V)$ | $\mathcal{O}(1)$ ⚡ | **Dense graphs or Floyd-Warshall:** Fast edge existence checks when $V \le 400$. |
| **5. Implicit 2D Grid** | `&[Vec<char>]` | $\mathcal{O}(1)$ extra | $\mathcal{O}(1)$ (4 directions) | $\mathcal{O}(1)$ | **Matrix Islands / Mazes:** Grid cells `(r, c)` are nodes; valid steps are implicit edges. |

---

## 🛠️ 5. Construction Code Bank (The 3 Canonical Rust Ingest Patterns)

Commit these three 5-line patterns to memory. Every graph problem starts with one of them:

```rust
// ============================================================================
// PATTERN 1: UNDIRECTED UNWEIGHTED GRAPH (Bidirectional)
// ============================================================================
pub fn build_undirected_graph(n: usize, edges: &[[usize; 2]]) -> Vec<Vec<usize>> {
    let mut graph = vec![vec![]; n];
    for edge in edges {
        let (u, v) = (edge[0], edge[1]);
        // Two-way highway: push BOTH directions!
        graph[u].push(v);
        graph[v].push(u);
    }
    graph
}

// ============================================================================
// PATTERN 2: DIRECTED GRAPH + IN-DEGREE ARRAY (Topological Sort / Prereqs)
// ============================================================================
pub fn build_directed_graph_with_indegree(
    n: usize,
    edges: &[[usize; 2]],
) -> (Vec<Vec<usize>>, Vec<u32>) {
    let mut graph = vec![vec![]; n];
    let mut in_degree = vec![0u32; n];
    for edge in edges {
        let (u, v) = (edge[0], edge[1]); // u -> v (u unlocks v)
        graph[u].push(v);
        in_degree[v] += 1; // v has 1 more incoming prerequisite!
    }
    (graph, in_degree)
}

// ============================================================================
// PATTERN 3: WEIGHTED DIRECTED GRAPH (Dijkstra / Shortest Path)
// ============================================================================
pub fn build_weighted_graph(n: usize, edges: &[[usize; 3]]) -> Vec<Vec<(usize, u64)>> {
    let mut graph = vec![vec![]; n];
    for edge in edges {
        let (u, v, w) = (edge[0], edge[1], edge[2] as u64);
        graph[u].push((v, w)); // Edge u -> v with weight w
    }
    graph
}
```

---

## 🐍 6. CPython ↔ Rust Memory Reality (Why Rust Uses Index Arenas)

In Python, developers often create object graphs with node pointers:
```python
# CPython approach: Node object with pointer list
class Node:
    def __init__(self, val=0, neighbors=None):
        self.val = val
        self.neighbors = neighbors if neighbors is not None else []
```

### The CPython Reality (Pointer Chasing & Garbage Collection):
In CPython, every `Node` is a 56-byte `PyObject` allocated on the heap. Its `neighbors` list is a separate `PyListObject` storing 8-byte pointers to other heap `Node` objects. Visiting neighbors requires bouncing across random heap addresses, triggering CPU cache misses. Furthermore, because graph nodes reference each other circularly ($A \to B \to A$), Python's reference counting cannot free them; they rely on Python's cyclical garbage collector.

### The Rust Reality (Index Arenas Win):
If you try to translate `class Node` directly into Rust using `Rc<RefCell<Node>>`, you enter a **borrow-checker nightmare**: circular references cause memory leaks, calling `borrow_mut()` while traversing panics at runtime, and your code becomes bloated with verbose wrappers.

**The Idiomatic Rust Solution:**  
Nodes are never heap-allocated objects; **nodes are simply integers (`usize`)** from `0` to `n - 1`. The entire graph is stored in a contiguous index arena: `Vec<Vec<usize>>`.

```text
Title: Rust Contiguous Index Arena vs. Python Pointer Chasing
========================================================================================
1. RUST INDEX ARENA (Vec<Vec<usize>>) — L1/L2 Cache Hot, Zero Pointers:
   Stack Descriptor: [ ptr | cap=4 | len=4 ]
          │
          ▼
   Heap Outer Vector: [ Vec 0 | Vec 1 | Vec 2 | Vec 3 ]
                           │        │        │        │
                           ▼        ▼        ▼        ▼
   Heap Buffers:        [ 1, 2 ]  [ 0, 2 ] [ 0, 1 ]  [ 2 ]  <-- Flat usize integers!

2. PYTHON POINTER CHASE (class Node with self.neighbors):
   Node 0 (Heap) ──► List [ ptr* | ptr* ]
                               │      │
        ┌──────────────────────┘      └──────────────┐
        ▼                                            ▼
   Node 1 (Random Heap Address)                 Node 2 (Random Heap Address)
   [ ob_refcnt | type | val | neighbors* ]      [ ob_refcnt | type | val | neighbors* ]
   (Pointer jumping across RAM stalls CPU caches!)
========================================================================================
```

---

## ⚠️ 7. The 5 Cardinal Traps for Graph Beginners

| Trap | What You Assumed (Mistake) | What Actually Happens (Reality) | 10-Second Recall Mantra |
| :--- | :--- | :--- | :--- |
| **1. Late Visited Marking** | *"I'll mark `visited[u] = true` when I pop $u$ from the queue."* | Multiple neighbors push $u$ to the queue before $u$ is popped, causing exponential queue explosion ($O(2^N)$ memory). | **"Wristband at the gate: mark visited at PUSH time, never at pop time."** |
| **2. One-Way Undirected Edges** | Writing `graph[u].push(v)` for an undirected graph. | The graph behaves as directed; you can travel $u \to v$ but can never travel back, giving wrong traversal outputs. | **"Two-way street means two pushes: push $u \to v$ AND $v \to u$."** |
| **3. Converging Diamond vs. Cycle** | Seeing two paths reach the same node ($A \to B \to D$ and $A \to C \to D$) and assuming it's a cycle. | In directed graphs, multiple paths converging on a node is a valid DAG. A cycle only occurs if a path reaches an *ancestor*. | **"Converging paths are not cycles; only back-edges to active ancestors are cycles."** |
| **4. Disconnected Graph Illusion** | Running BFS/DFS once starting from node 0 and assuming all nodes were visited. | If the graph has multiple disconnected islands (components), nodes in islands 2, 3, etc. are completely ignored! | **"Always wrap outer traversal in a `for i in 0..n` loop if components can be disconnected."** |
| **5. 1-Based vs. 0-Based Indices** | Assuming nodes are always `0 .. n - 1`. | Many LeetCode problems use `1 .. n`. Accessing `graph[n]` panics with index out of bounds! | **"Check node index base: allocate `n + 1` or normalize with `u - 1` on ingest."** |

---

## 🗺️ 8. How This Connects to the Rest of Topic 07

Now that you understand what a graph is, what its terms mean, and how to construct it, you are ready to explore the 5 specialized algorithm domains:

```text
Title: How Foundational Graph Knowledge Feeds the 5 Pattern Domains
========================================================================================
                  [🌐 FOUNDATION: Graph Data Structure]
                  - Vertices (V), Edges (E), Adjacency List Vec<Vec<usize>>
                  - Visited Array (Vec<bool>), In-Degree Counter (Vec<u32>)
                                     │
         ┌───────────────────────────┼───────────────────────────┐
         ▼                           ▼                           ▼
  [Domain 1: Traversal]       [Domain 2: TopoSort]        [Domain 4: Union-Find]
  - BFS Wavefront             - Kahn's In-Degree Peeling  - Component Merging
  - DFS Deep Dive             - DAG Dependency Ordering   - Undirected Cycle Check
  - Matrix Islands            - 3-State Cycle Detection   - Flat Array Parent Trees
         │                                                       │
         └───────────────────────────┬───────────────────────────┘
                                     ▼
                      [Domain 3: Shortest Path]
                      - Dijkstra (BFS + Topic 06 Min-Heap!)
                      - 0-1 BFS (Double-Ended Queue)
                                     │
                                     ▼
                      [Domain 5: MST & Advanced]
                      - Kruskal (Sort Edges + Domain 4 DSU)
                      - Prim (Cut Frontier + Topic 06 Min-Heap)
========================================================================================
```

### 🧭 Conceptual Engine Progression Map (How You Actually Mastered Graphs: Engine 1 $\to$ 4C)

> **Why Keep This Separate From Folder Domains:** Folder domains (`D1–D5`) organize files by *topic*; the **Engine Progression** below records the exact *mental-model sequence* you climbed from scratch (Unweighted World $\to$ Weighted World), so returning months later restores your exact intuition in 10 seconds.

```text
================================================================================
 🏆 CENTURY MILESTONE PASSED: 103 TOTAL DSA PROBLEMS SOLVED!
    DSA_PYTHON (00–05): 76  |  DSA_RUST (06–07): 27 (12 Heaps + 15 Graphs)
    07_graphs/ Tracked Progress: 15 / 18 [███████████████░░░] (83%)
================================================================================

PART I: UNWEIGHTED WORLD ──► [████████████] 12 / 12 Core Active Complete! ✅

[✓] ENGINE 1: Undirected DFS & Flood-Fill
    ├── Domain:  D1 graph_traversal  (5/6 Solved · #133 Paused No Rust)
    ├── Model:   Adj Arena `Vec<Vec<usize>>`, Two-Way Push, In-Place Grid Sinking
    └── Solved:  #1971 Path Exists, #200 Number of Islands

[✓] ENGINE 2: Wave Timer BFS (Grid + Implicit State-Space)
    ├── Domain:  D1 graph_traversal  (Free Rust LC 100% Done ✅)
    ├── Model:   FIFO `VecDeque::pop_front` + `len(q)` Wave + Push-Mark + `&[u8]`
    └── Solved:  #994 Rotting Oranges, #1091 Binary Matrix, #127 Word Ladder

[✓] ENGINE 3: Directed Dependencies, Cycles & Leaf Peeling
    ├── Domain:  D2 topological_sort (4/6 Solved · Free Track Done ✅)
    ├── Model:   Kahn's In-Degree BFS (3B), 3-State DFS (3C), Deg-1 Leaf Peel (3E)
    │            (Concept 3D: #210 DFS Post-Order parked in Revision Queue)
    └── Solved:  #207 Course Sched, #210 Course II, #802 Safe States, #310 MHT

[✓] ENGINE 4A: Union-Find / Disjoint Set (DSU)
    ├── Domain:  D4 union_find       [███] 3/3 🟢 DONE! (Chapter 4A Closed!)
    ├── Model:   `parent[]` + `rank[]` + Path Compression + `O(1)` `count` / Cycle
    └── Solved:  01_scratch_dsu, #547 Provinces, #684 Redundant (#100 Solved 🏆)

--------------------------------------------------------------------------------
PART II: WEIGHTED WORLD ──► [███] 3 / 3 Core Solved ✅ (Engines 4B + 4C-1 Done!)

[✓] ENGINE 4B: Weighted Shortest Path (Dijkstra & K-Stops)
    ├── Domain:  D3 shortest_path    [██] 2/2 DONE ✅ (Opt: #1631 Grid / #1368)
    ├── Model:   Weighted `(v, w)` Arena + `BinaryHeap<Reverse<(cost, u)>>`
    │            + `dist[]` / `min_edges[]` Two-Currency Pruning (`#787`)
    ├── Solved:  #743 Network Delay (#101 🏆), #787 Cheapest Flights K Stops (#102 🏆)
    └── Opt:     #1631 Path With Min Effort (Weighted 2D Grid)

[✓] ENGINE 4C: Final Boss — MST & Bipartite
    ├── Domain:  D5 mst_advanced     [█] 1/1 Core Boss DONE ✅!
    ├── Model:   Kruskal (Edge Sort + 4A DSU) / Prim (4B Min-Heap Cut) + 2-Coloring
    ├── Solved:  #1584 Min Cost Connect Points (#103 🏆 — Kruskal + UnionFind!)
    └── Opt:     #785 Is Graph Bipartite? (Engine 4C-2 2-Coloring) · Prim Alt (#1584)
================================================================================
```

---

## 📎 Navigation Links
- 🧭 **Umbrella Master Guide:** [graphs_umbrella_master_guide.md](graphs_umbrella_master_guide.md)
- 🌊 **Domain 1 (Graph Traversal):** [graph_traversal/README.md](graph_traversal/README.md)
- 📋 **Domain 2 (Topological Sort):** [topological_sort/README.md](topological_sort/README.md)
- 🛣️ **Domain 3 (Shortest Path):** [shortest_path/README.md](shortest_path/README.md)
- 🤝 **Domain 4 (Union-Find):** [union_find/README.md](union_find/README.md)
- 🌉 **Domain 5 (MST & Advanced):** [mst_advanced/README.md](mst_advanced/README.md)
