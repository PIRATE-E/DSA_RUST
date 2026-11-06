# 🌊 Graph Traversal (BFS & DFS) Cheat Sheet & 30-Second Invariants

> **Primary Objective:** Within 30 seconds of reading any graph traversal prompt, determine whether BFS or DFS is optimal, select the proper zero-cost Rust data structure (`VecDeque` vs `Vec`), and execute a bug-free, zero-allocation traversal loop.
> **Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md) · **Domain Index:** [README.md](README.md)

---

## 📺 1. Curated Learning Sources

| Source | Focus | Key Takeaway |
| :--- | :--- | :--- |
| **[NeetCode — Graph Traversal Patterns](https://neetcode.io/)** | BFS vs DFS intuition | BFS = shortest path on unweighted graphs; DFS = exhaustive search and components. |
| **[William Fiset — BFS & DFS Traces](https://www.youtube.com/playlist?list=PLDV1Zeh2NRsDGO4--qE8yH72HFL1Km93P)** | Queue & Stack dynamics | Visualizing active frontiers and avoiding duplicate node processing. |
| **[Rust Docs — `std::collections::VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)** | Ring buffer mechanics | Why `VecDeque` provides $O(1)$ front and back operations without reallocating. |

---

## 🧭 2. 30-Second Archetype Decision Tree (Prompt ──► Exact Pattern + Rust Type)

```text
Title: Graph Traversal Archetype Routing Tree
========================================================================================
Prompt asks to explore or process an interconnected network or 2D grid?
│
├─► 1. Does the problem ask for the FEWEST MOVES, SHORTEST PATH (unweighted),
│      or MINIMUM TIME where every step costs equal weight (1 unit)?
│      ├── Explicit Graph / 2D Grid? ──► Archetype 04: BFS Wavefront (`VecDeque`)
│      └── Word/State Transformations (1-char edits)? ──► Archetype 05: Implicit State BFS (`HashSet` + `VecDeque<String>`)
│
├─► 2. Does the problem involve MULTIPLE STARTING POINTS simultaneously expanding
│      (e.g., rotten oranges rotting adjacent fresh oranges every minute)?
│      └── YES ──► Archetype 03: Multi-Source BFS (`VecDeque<(usize, usize)>` initialized with all sources)
│
├─► 3. Does the problem ask to COUNT ISLANDS, find MAXIMUM AREA, or check REACHABILITY
│      where any path to the target suffices?
│      └── YES ──► Archetype 02: DFS Deep Dive (Iterative `Vec<usize>` stack or clean recursive helper)
│
├─► 4. Does the problem ask to DETECT A CYCLE in a directed or undirected graph?
│      ├── Undirected Graph?
│      │   └── YES ──► DFS with Parent Tracking (`if neighbor != parent && visited[neighbor] -> Cycle!`)
│      └── Directed Graph?
│          └── YES ──► DFS 3-State Coloring: `enum State { Unvisited, Visiting, Visited }`
│
└─► 5. Does the problem require making a DEEP CLONE of an arbitrary graph?
       └── YES ──► Archetype 06: Graph Deep Clone via `HashMap<NodeId, NodeCopy>` (⏸️ Paused for Revision)
========================================================================================
```

---

## ⚖️ 3. Dual Invariant Matrix (Algorithmic Target Matrix + Rust Read/Write Borrow Matrix)

### 3.1 Algorithmic Target Matrix

| Archetype | Core Algorithmic Invariant | Termination Condition | Complexity |
| :--- | :--- | :--- | :--- |
| **BFS Wavefront** | Layer-by-layer expansion: all vertices at distance $d$ are popped before any vertex at distance $d+1$. | Queue becomes empty or target vertex is dequeued. | Time: $O(V + E)$<br>Space: $O(V)$ |
| **DFS Deep Dive** | Deepest unvisited path explored first; backtracks only when all adjacent edges are exhausted. | All reachable vertices marked visited. | Time: $O(V + E)$<br>Space: $O(V)$ |
| **Multi-Source BFS** | Concentric wavefronts advance in parallel; step count tracks global elapsed time. | Queue becomes empty. | Time: $O(R \times C)$<br>Space: $O(R \times C)$ |
| **Cycle Check (Directed)** | A back-edge exists if and only if a node points to an ancestor currently in the active recursion call stack. | Back-edge detected (cycle) or all nodes marked completed. | Time: $O(V + E)$<br>Space: $O(V)$ |

### 3.2 Rust Ownership & Borrowing Matrix

| Structure / Variable | Ownership & Borrow Mode | Lifetime Scope | Why This Model |
| :--- | :--- | :--- | :--- |
| `graph` | Immutable borrow `&Vec<Vec<usize>>` | Entire traversal duration | Read-only adjacency access; graph topology never mutates during search. |
| `visited` | Mutable borrow `&mut Vec<bool>` | Initialized locally, passed to visits | Direct index lookups with zero heap overhead and zero borrow conflicts. |
| `queue` (`VecDeque`) | Owned `VecDeque<usize>` | Local to traversal function | Manages active exploration frontier; pops ownership of node IDs. |
| `stack` (`Vec`) | Owned `Vec<usize>` | Local to iterative DFS | Replaces OS thread call-stack with heap memory to prevent stack overflows. |

---

## 🐍 4. CPython ↔ Rust Bridge Delta (Family-Specific Memory & Runtime Contrast)

| Feature | Python Approach (`collections.deque` / recursion) | Rust High-Performance Approach (`VecDeque` / flat arrays) |
| :--- | :--- | :--- |
| **Queue Type** | `collections.deque` (linked list of 64-element blocks). | `std::collections::VecDeque` (contiguous ring buffer on heap). |
| **Queue Push** | `queue.append(node)` | `queue.push_back(node)` |
| **Queue Pop** | `node = queue.popleft()` | `let node = queue.pop_front().unwrap();` |
| **Visited Tracker** | `visited = set()` — creates hash overhead per node. | `let mut visited = vec![false; n];` — $O(1)$ fast indexed access. |
| **Adjacency Loop** | `for v in graph[u]:` | `for &v in &graph[u] {` — slice borrow with primitive copy. |
| **Grid Boundary** | `if 0 <= nr < R and 0 <= nc < C:` | `if nr < R && nc < C` (with `usize` underflow protection: `if r > 0`). |
| **Recursion Depth** | `sys.setrecursionlimit(200000)` modifies runtime VM. | Native call stack limited to 2–8 MB. Iterative DFS avoids stack overflows. |

---

## 🧠 5. Physical Metaphor Register (1:1 Physical Analogy per Mechanism)

1. **BFS Wavefront — The Pond Ripple:**
   Dropping a pebble in still water creates concentric circular ripples expanding outwards. Every point at distance 1 foot is touched before any point at distance 2 feet. If you seek the shortest path, the first ripple to hit the target took the minimum steps.
2. **DFS Deep Dive — The Spelunker's Thread:**
   A spelunker exploring an uncharted cave attaches a spool of thread at the entrance and picks a passage, walking until hitting a solid wall (dead end). Only then do they reel back the thread to the most recent fork and test the next passage.
3. **Multi-Source BFS — Multiple Forest Fires:**
   If lightning strikes 5 separate trees simultaneously, each fire expands outwards at 1 grid square per minute. The fires grow together, and the time when the last tree burns is the maximum time from any active source.
4. **Visited Mark at Enqueue Time — The VIP Wristband:**
   When guests stand in line for a concert, security puts wristbands on them **the moment they join the line**, NOT when they reach the front door. If you wait until they reach the door, 10 copies of the same guest will sneak into the queue, causing catastrophic queue bloat!

---

## 🛠️ 6. Idiomatic Rust Syntax Bank (Runnable ≤25-line Templates with Invariant Comments)

### Template 1: Canonical BFS on Adjacency List (`VecDeque`)

```rust
use std::collections::VecDeque;

pub fn bfs_traversal(n: usize, graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![false; n];
    let mut queue = VecDeque::with_capacity(n);
    let mut order = Vec::with_capacity(n);

    // Invariant: Mark visited AT PUSH TIME to prevent duplicate queuing
    visited[start] = true;
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        order.push(curr);
        for &neighbor in &graph[curr] {
            if !visited[neighbor] {
                visited[neighbor] = true; // Invariant preserved: wristband at push
                queue.push_back(neighbor);
            }
        }
    }
    order
}
```

### Template 2: Canonical Iterative DFS (`Vec<usize>` Stack)

```rust
pub fn dfs_iterative(n: usize, graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![false; n];
    let mut stack = Vec::with_capacity(n);
    let mut order = Vec::with_capacity(n);

    stack.push(start);

    while let Some(curr) = stack.pop() {
        if visited[curr] {
            continue; // Skip nodes visited via another path
        }
        visited[curr] = true;
        order.push(curr);

        // Iterate in reverse if forward neighbor order is desired
        for &neighbor in graph[curr].iter().rev() {
            if !visited[neighbor] {
                stack.push(neighbor);
            }
        }
    }
    order
}
```

---

## 🔬 7. Visual Memory Model (Fenced ASCII Stack/Heap/Guard Layout + State Table)

```text
Title: Rust Contiguous Vec<Vec<usize>> Adjacency Representation in Memory
========================================================================================
1. STACK MEMORY                   2. HEAP MEMORY (Outer Vector)
   [ graph: &Vec<Vec<usize>> ] ──► [ Buffer: ptr | cap=4 | len=4 ]
                                     │
                                     ├── [0] ──► Heap Inner: [ 1 | 2 ]      (Neighbors of 0)
                                     ├── [1] ──► Heap Inner: [ 0 | 3 ]      (Neighbors of 1)
                                     ├── [2] ──► Heap Inner: [ 0 | 3 ]      (Neighbors of 2)
                                     └── [3] ──► Heap Inner: [ 1 | 2 ]      (Neighbors of 3)

3. BFS QUEUE STATE EVOLUTION (Ring Buffer in VecDeque)
   Step 0: Start at 0      ──► Queue: [ 0 ]                Visited: [ T, F, F, F ]
   Step 1: Pop 0, Push 1,2 ──► Queue: [ 1, 2 ]             Visited: [ T, T, T, F ]
   Step 2: Pop 1, Push 3   ──► Queue: [ 2, 3 ]             Visited: [ T, T, T, T ]
   Step 3: Pop 2 (3 seen)  ──► Queue: [ 3 ]                Visited: [ T, T, T, T ]
   Step 4: Pop 3 (all seen)──► Queue: [ ]                  Complete!
========================================================================================
```

---

## 🛡️ 8. Compiler Diagnostics & Chakravyuh Decoder Table (`error[E0xxx]` ──► Why ──► Fix)

| Compiler Error | Root Cause | Plain-English Mantra & 10s Fix |
| :--- | :--- | :--- |
| `error[E0502]: cannot borrow *visited as mutable because it is also borrowed as immutable` | Attempted to read from `visited[v]` while holding a mutable borrow to `visited` elsewhere. | **"One writer or many readers."** Separate the condition check from the modification, or use indexing directly. |
| `error[E0382]: use of moved value: graph` | Passed `graph` by value into a recursive helper function inside a loop. | **"Pass graphs by shared reference `&`."** Change helper signature to `graph: &[Vec<usize>]`. |
| `error[E0277]: &[u8]: Borrow<Vec<u8>>` | Passed `&buf` (`&Vec<u8>`) into generic `HashSet::contains`/`take` (generics skip Deref coercion!). | **"Concrete params auto-deref; generics need `.as_slice()`."** Pass `buf.as_slice()` or `&buf[..]`. |
| `attempt to subtract with overflow` (`usize`) | Calculated `r - 1` when `r == 0` for grid navigation. | **"Guard unsigned coordinates before stepping back."** Use `if r > 0 { queue.push_back((r - 1, c)); }`. |
| `cannot infer type of queue` | Created `let mut q = VecDeque::new();` without type hint or early push. | **"Anchor type early."** Write `let mut q: VecDeque<usize> = VecDeque::new();`. |

---

## ⚠️ 9. Condensed Trap Archive (`What You Assumed` ──► `What Compiler/Runtime Saw` ──► `10s Mantra Fix`)

1. **Trap: Marking Visited at Dequeue Time Instead of Enqueue Time**
   - *What You Assumed:* "I'll pop a node, and then mark it visited."
   - *What Runtime Saw:* Multiple parents queued the same node before it was popped, leading to exponential memory usage and $O(2^N)$ queue bloat!
   - *10s Mantra Fix:* **"Put the wristband on when they enter the queue: `visited[neighbor] = true; queue.push_back(neighbor);`."**
2. **Trap: Grid `usize` Arithmetic Underflow**
   - *What You Assumed:* `for (dr, dc) in [(-1, 0), (1, 0)]` allows doing `r + dr`.
   - *What Compiler Saw:* Adding negative `isize` to `usize` causes ugly type casting, and subtraction can panic on underflow.
   - *10s Mantra Fix:* **"Check unsigned boundary before decrementing: `if r > 0 { ... }`."**
3. **Trap: Recursive DFS on Deep Line Graphs**
   - *What You Assumed:* "A simple `fn dfs()` works for all test cases."
   - *What Runtime Saw:* A graph shaped like a straight line with 100,000 nodes blows the 8 MB thread stack with `SIGSEGV`.
   - *10s Mantra Fix:* **"Deep paths belong on the heap: use iterative `Vec<usize>` stack for safety."**

---

## 🏆 10. Solved Problem Library (Problem | Archetype | Key Rust Mantra | Code & Note Links)

| # | Problem | Difficulty | Archetype | Key Rust Mantra | Code Link | Note Link | Status |
|---|---|---|---|---|---|---|---|
| 01 | Find if Path Exists in Graph (LC #1971) | Easy | Explicit DFS Reachability | `Vec<Vec<usize>>` two-way push + `visited` notepad | [`01_lc1971_find_if_path_exists.rs`](../../code/graph_traversal/01_lc1971_find_if_path_exists.rs) | [`01_explicit_graph_dfs_reachability.md`](01_explicit_graph_dfs_reachability.md) | 🟢 Mastered |
| 02 | Number of Islands (LC #200) | Medium | Implicit 2D Grid DFS Sinking | In-place `'1' -> '0'` mutation + `usize` guard before decrement | [`02_lc200_number_of_islands.rs`](../../code/graph_traversal/02_lc200_number_of_islands.rs) | [`02_grid_dfs_sinking_components.md`](02_grid_dfs_sinking_components.md) | 🟢 Mastered |
| 03 | Rotting Oranges (LC #994) | Medium | Multi-Source BFS Wavefront | Seed queue at $t=0$ + `wave_size = q.len()` wave timer + `isize` offsets | [`03_lc994_rotting_oranges.rs`](../../code/graph_traversal/03_lc994_rotting_oranges.rs) | [`03_multisource_bfs_wavefront.md`](03_multisource_bfs_wavefront.md) | 🟢 Mastered |
| 04 | Shortest Path in Binary Matrix (LC #1091) | Medium | 8-Directional BFS Wavefront | In-place enqueue sinking + Chebyshev 8-dir offsets + `wave_len = q.len()` | [`04_lc1091_shortest_path_in_binary_matrix.rs`](../../code/graph_traversal/04_lc1091_shortest_path_in_binary_matrix.rs) | [`04_bfs_wavefront_shortest_path_binary_matrix.md`](04_bfs_wavefront_shortest_path_binary_matrix.md) | 🟢 Mastered |
| 05 | Word Ladder (LC #127) | Hard | Implicit State-Space BFS | `HashSet<&[u8]>::take(buf.as_slice())` + single `Vec<u8>` dial + `hops = 0` wave freeze | [`05_lc127_word_ladder.rs`](../../code/graph_traversal/05_lc127_word_ladder.rs) | [`05_implicit_word_ladder_bfs.md`](05_implicit_word_ladder_bfs.md) | 🟢 Mastered |

---

## ⏳ 11. Deferred Concepts (Manifest Boundary)

- **Bidirectional BFS:** Reduces search space from $b^d$ to $2b^{d/2}$; deferred to specialized competitive optimization drills.
- **Tarjan's & Kosaraju's Strongly Connected Components (SCC):** Advanced directed graph analysis, rare in standard interviews.
- **Parallel BFS with Rayon:** High-throughput systems exploration, deferred to `learn_rust` Topic 08.

---

## 📎 12. Tier 2 Variation Notes Directory & Mini Learning Progression

> *In accordance with AGENTS.md §4.3 & §14 (Write-Behind Lifecycle), dedicated Tier 2 variation notes are authored after solving each problem.*

- 🟢 [`01_explicit_graph_dfs_reachability.md`](01_explicit_graph_dfs_reachability.md) — LC #1971: Type-1 Explicit Graph Adjacency Arena & DFS Visited Cycle Defense.
- 🟢 [`02_grid_dfs_sinking_components.md`](02_grid_dfs_sinking_components.md) — LC #200: Implicit 2D Grid Graph In-Place DFS Sinking & Component Counting.
- 🟢 [`03_multisource_bfs_wavefront.md`](03_multisource_bfs_wavefront.md) — LC #994: Multi-Source Simultaneous BFS & Level-by-Level Wave Timer.
- 🟢 [`04_bfs_wavefront_shortest_path_binary_matrix.md`](04_bfs_wavefront_shortest_path_binary_matrix.md) — LC #1091: 8-Directional BFS Wavefront & Shortest Path in Binary Matrix.
- 🟢 [`05_implicit_word_ladder_bfs.md`](05_implicit_word_ladder_bfs.md) — LC #127: Implicit State-Space BFS (`HashSet<&[u8]>::take` + reusable byte dial).
- ⏸️ `06_clone_graph_hashmap_dfs.md` — LC #133: **Paused (Local Revision)** — Deep graph cloning via `HashMap` isomorphism (No Rust target on LeetCode).
