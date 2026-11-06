# 📋 Topological Sort & DAG Processing Cheat Sheet & 30-Second Invariants

> **Primary Objective:** Within 30 seconds of reading a dependency or build-order prompt, determine whether Kahn's algorithm or DFS post-order is optimal, construct the in-degree array, and execute the linear ordering loop while catching cycles.
> **Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md) · **Domain Index:** [README.md](README.md)

---

## 📺 1. Curated Learning Sources

| Source | Focus | Key Takeaway |
| :--- | :--- | :--- |
| **[William Fiset — Topological Sort & Kahn's](https://www.youtube.com/watch?v=cIBFEhD77b4)** | In-degree queue mechanics | Intuitive visual demonstration of peeling zero-indegree nodes. |
| **[NeetCode — Course Schedule](https://www.youtube.com/watch?v=EgI5nU9etnU)** | Directed cycle detection | Detecting cycles in directed graphs using recursion state arrays. |
| **[Rust By Example — Enums](https://doc.rust-lang.org/rust-by-example/custom_types/enum.html)** | Safe state modeling | Using `enum VisitState` instead of numeric codes (0, 1, 2) for cycle checking. |

---

## 🧭 2. 30-Second Archetype Decision Tree (Prompt ──► Exact Pattern + Rust Type)

```text
Title: Topological Sort Archetype Decision Tree
========================================================================================
Prompt involves dependencies, prerequisites, build systems, or orderings?
│
├─► 1. Does the problem only ask if ALL tasks CAN be finished (boolean yes/no)?
│      └── YES ──► Archetype 01: Kahn's Algorithm (check if `processed_count == n`)
│
├─► 2. Does the problem ask to RETURN A VALID ORDERING of all tasks?
│      ├── Kahn's BFS (`VecDeque<usize>`) ──► Peels nodes with in_degree == 0 layer by layer.
│      └── DFS Post-Order (`Vec<usize>`)  ──► Recurse deep, push on finish, reverse at end.
│
├─► 3. Does the problem ask to find the "ROOTS" that minimize tree height (leaf peeling)?
│      └── YES ──► Archetype 04: In-degree leaf peeling from degree 1 inward (LC #310)
│
└─► 4. Does the problem give a list of WORDS or LEXICOGRAPHICAL rules to deduce an alphabet?
       └── YES ──► Archetype 03: Build DAG from adjacent prefix differences + Kahn's TopoSort
========================================================================================
```

---

## ⚖️ 3. Dual Invariant Matrix (Algorithmic Target Matrix + Rust Read/Write Borrow Matrix)

### 3.1 Algorithmic Target Matrix

| Archetype | Core Algorithmic Invariant | Cycle Detection Mechanism | Complexity |
| :--- | :--- | :--- | :--- |
| **Kahn's BFS In-Degree** | Only nodes whose dependencies have all been processed (`in_degree == 0`) enter the queue. | If `order.len() < n` when queue empties, a cycle exists. | Time: $O(V + E)$<br>Space: $O(V + E)$ |
| **DFS Post-Order Reversal** | A node is pushed to the finish order only after all its outgoing paths are completely explored. | Back-edge: visiting a node currently in `Visiting` state indicates a cycle. | Time: $O(V + E)$<br>Space: $O(V + E)$ |
| **Alien Dictionary** | Prefix rules define strict partial order $c_1 \to c_2$; invalid if longer word prefixes shorter word. | Cycle detection on character graph ($|\Sigma| \le 26$). | Time: $O(C)$<br>Space: $O(1)$ |

### 3.2 Rust Ownership & Borrowing Matrix

| Structure / Variable | Ownership & Borrow Mode | Lifetime Scope | Why This Model |
| :--- | :--- | :--- | :--- |
| `graph` | Immutable borrow `&[Vec<usize>]` | Entire sorting phase | Fixed dependency lookup. |
| `in_degree` | Mutable owned `Vec<u32>` | Local to function | Mutated in-place as upstream dependencies are popped. |
| `queue` (`VecDeque`) | Owned `VecDeque<usize>` | Local | Holds available zero-dependency candidates. |
| `state` (DFS 3-State) | Mutable owned `Vec<NodeState>` | Passed into recursion | Prevents infinite loops and catches back-edges cleanly. |

---

## 🐍 4. CPython ↔ Rust Bridge Delta (Family-Specific Memory & Runtime Contrast)

| Feature | Python TopoSort (`defaultdict` / `list`) | Rust High-Performance TopoSort (`Vec` / `VecDeque`) |
| :--- | :--- | :--- |
| **In-Degree Counter** | `in_degree = defaultdict(int)` (hash lookup per edge). | `let mut in_degree = vec![0u32; n];` (zero hash overhead). |
| **Zero-Degree Candidates**| `queue = deque([u for u in range(n) if in_degree[u] == 0])` | `let mut queue: VecDeque<usize> = (0..n).filter(|&u| in_degree[u] == 0).collect();` |
| **Degree Decrement** | `in_degree[v] -= 1; if in_degree[v] == 0: queue.append(v)` | `in_degree[v] -= 1; if in_degree[v] == 0 { queue.push_back(v); }` |
| **Cycle Check** | `return len(order) == n` | `order.len() == n` |
| **State Tracking** | Numeric flags: `0 = unvisited, 1 = visiting, 2 = visited` | Idiomatic enum: `enum State { Unvisited, Visiting, Visited }` |

---

## 🧠 5. Physical Metaphor Register (1:1 Physical Analogy per Mechanism)

1. **Topological Sort — Getting Dressed in the Morning:**
   You cannot put on your shoes before your socks; you cannot put on your belt before your pants. Every directed edge `underwear -> pants` enforces a chronological prerequisite.
2. **Kahn's Algorithm — University Prerequisite Unlocking:**
   A freshman enters college. They can only register for 100-level courses that require zero prerequisites (`in_degree == 0`). Once they complete CS101, all 200-level courses that required CS101 have their prerequisite counter decremented by 1. As soon as a course has zero remaining prerequisites, the student is permitted to enroll.
3. **Directed Cycle — Circular Deadlock (Bureaucracy Trap):**
   To get a work permit, you need an apartment lease. To get an apartment lease, you need a local bank account. To get a local bank account, you need a work permit. None of them have `in_degree == 0`. Kahn's queue stays empty immediately, signaling a deadlock (cycle).

---

## 🛠️ 6. Idiomatic Rust Syntax Bank (Runnable ≤25-line Templates with Invariant Comments)

### Template 1: Canonical Kahn's Algorithm (BFS In-Degree Peeling)

```rust
use std::collections::VecDeque;

pub fn find_order_kahns(n: usize, edges: &[[usize; 2]]) -> Option<Vec<usize>> {
    let mut graph = vec![vec![]; n];
    let mut in_degree = vec![0u32; n];

    // Edge u -> v: u must be taken before v
    for edge in edges {
        let (u, v) = (edge[0], edge[1]);
        graph[u].push(v);
        in_degree[v] += 1;
    }

    // Invariant: Enqueue all nodes with 0 initial dependencies
    let mut queue: VecDeque<usize> = (0..n).filter(|&i| in_degree[i] == 0).collect();
    let mut order = Vec::with_capacity(n);

    while let Some(curr) = queue.pop_front() {
        order.push(curr);
        for &neighbor in &graph[curr] {
            in_degree[neighbor] -= 1;
            if in_degree[neighbor] == 0 {
                queue.push_back(neighbor); // Invariant: newly unlocked node
            }
        }
    }

    // If order.len() == n, a valid topological sort exists; else cycle detected!
    if order.len() == n { Some(order) } else { None }
}
```

### Template 2: Canonical DFS Post-Order with 3-State Cycle Detection

```rust
#[derive(Clone, Copy, PartialEq, Eq)]
enum State { Unvisited, Visiting, Visited }

pub fn find_order_dfs(n: usize, graph: &[Vec<usize>]) -> Option<Vec<usize>> {
    let mut state = vec![State::Unvisited; n];
    let mut order = Vec::with_capacity(n);

    for i in 0..n {
        if state[i] == State::Unvisited && !dfs(i, graph, &mut state, &mut order) {
            return None; // Cycle detected
        }
    }
    order.reverse(); // Post-order reversed yields topological order
    Some(order)
}

fn dfs(u: usize, graph: &[Vec<usize>], state: &mut [State], order: &mut Vec<usize>) -> bool {
    state[u] = State::Visiting; // Marked on current call path
    for &v in &graph[u] {
        if state[v] == State::Visiting { return false; } // Back-edge = Cycle!
        if state[v] == State::Unvisited && !dfs(v, graph, state, order) { return false; }
    }
    state[u] = State::Visited; // Subtree complete
    order.push(u);
    true
}
```

---

## 🔬 7. Visual Memory Model (Fenced ASCII Stack/Heap/Guard Layout + State Table)

```text
Title: Kahn's Algorithm Queue & In-Degree Reduction Trace
========================================================================================
Graph Edges: 0 -> 1, 0 -> 2, 1 -> 3, 2 -> 3

1. INITIAL STATE:
   in_degree: [ 0: 0, 1: 1, 2: 1, 3: 2 ]
   queue:     [ 0 ]
   order:     [ ]

2. STEP 1 (Pop 0):
   order:     [ 0 ]
   in_degree: [ 0: 0, 1: 0, 2: 0, 3: 2 ]  <-- 1 and 2 decremented to 0
   queue:     [ 1, 2 ]

3. STEP 2 (Pop 1):
   order:     [ 0, 1 ]
   in_degree: [ 0: 0, 1: 0, 2: 0, 3: 1 ]  <-- 3 decremented to 1
   queue:     [ 2 ]

4. STEP 3 (Pop 2):
   order:     [ 0, 1, 2 ]
   in_degree: [ 0: 0, 1: 0, 2: 0, 3: 0 ]  <-- 3 decremented to 0
   queue:     [ 3 ]

5. STEP 4 (Pop 3):
   order:     [ 0, 1, 2, 3 ]
   queue:     [ ]  <-- Done! order.len() == 4 == N. No cycles!
========================================================================================
```

---

## 🛡️ 8. Compiler Diagnostics & Chakravyuh Decoder Table (`error[E0xxx]` ──► Why ──► Fix)

| Compiler Error | Root Cause | Plain-English Mantra & 10s Fix |
| :--- | :--- | :--- |
| `error[E0502]: cannot borrow *in_degree as mutable because it is also borrowed as immutable` | Iterating over an `in_degree` iterator while trying to decrement it. | **"Index by integer, don't hold iterators."** Use `for &v in &graph[curr] { in_degree[v] -= 1; }`. |
| `cannot find value: Unvisited` | Used raw enum variant name without qualification. | **"Qualify or import variants."** Write `State::Unvisited` or `use State::*;`. |
| `attempt to subtract with overflow` | Decrementing an unsigned integer that was already 0. | **"Check before decrementing or trust invariant."** With Kahn's, `in_degree` is always $\ge 1$ for neighbor edges. |

---

## ⚠️ 9. Condensed Trap Archive (`What You Assumed` ──► `What Compiler/Runtime Saw` ──► `10s Mantra Fix`)

1. **Trap: Inverting Prerequisite Edge Direction**
   - *What You Assumed:* In LeetCode LC #207 `[ai, bi]` means `take ai then bi`.
   - *What LeetCode Spec Actually Stated:* "To take course $a_i$, you must first take $b_i$." This means edge is $b_i \to a_i$!
   - *10s Mantra Fix:* **"Prerequisite points to target: `graph[prereq].push(course)`."**
2. **Trap: Forgetting to Reverse DFS Post-Order**
   - *What You Assumed:* DFS finish order is directly the topological order.
   - *What Actually Happened:* The first node to finish has no outgoing edges (it is a sink, not a source!).
   - *10s Mantra Fix:* **"DFS post-order is reversed topological order: call `order.reverse()` before returning."**
3. **Trap: Treating Undirected Cycle Logic as Directed**
   - *What You Assumed:* "If visited, then cycle."
   - *What Directed Graphs Actually Mean:* Two paths leading to the same node (a diamond topology $0 \to 1 \to 3$ and $0 \to 2 \to 3$) is NOT a cycle!
   - *10s Mantra Fix:* **"Only back-edges to currently active recursion ancestors (`State::Visiting`) are cycles."**

---

## 🏆 10. Solved Problem Library (Problem | Archetype | Key Rust Mantra | Code & Note Links)

| # | Problem | Difficulty | Archetype | Key Rust Mantra | Code Link | Note Link | Status |
|---|---|---|---|---|---|---|---|
| 01 | Course Schedule (LC #207) | Medium | Kahn's In-Degree BFS Peeling | `b ──► a` arrow direction + zero-in-degree `VecDeque` + `completed == n` | [`01_lc207_course_schedule.rs`](../../code/topological_sort/01_lc207_course_schedule.rs) | [`01_kahns_bfs_indegree_peeling.md`](01_kahns_bfs_indegree_peeling.md) | 🟢 Mastered |
| 02 | Course Schedule II (LC #210) | Medium | Kahn's Sequence Reconstruction | order buffer + `if completed == n { order } else { vec![] }` | [`02_lc210_course_schedule_ii.rs`](../../code/topological_sort/02_lc210_course_schedule_ii.rs) | [`02_kahns_sequence_reconstruction.md`](02_kahns_sequence_reconstruction.md) | 🟢 Mastered |
| 03 | Find Eventual Safe States (LC #802) | Medium | 3-State Directed DFS (Tri-Coloring) | `0/1/2` states + back-edge detection (`state == 1`) + memoized safe returns | [`03_lc802_find_eventual_safe_states.rs`](../../code/topological_sort/03_lc802_find_eventual_safe_states.rs) | [`03_3state_directed_dfs_cycle_coloring.md`](03_3state_directed_dfs_cycle_coloring.md) | 🟢 Mastered |
| 04 | Minimum Height Trees (LC #310) | Medium | Inward Leaf Peeling (Tree Centroid BFS) | Centroid theorem ($\le 2$ centers) + peel `degree == 1` while `remaining > 2` | [`04_lc310_minimum_height_trees.rs`](../../code/topological_sort/04_lc310_minimum_height_trees.rs) | [`04_kahns_inward_leaf_peeling_mht.md`](04_kahns_inward_leaf_peeling_mht.md) | 🟢 Mastered |

---

## ⏳ 11. Deferred Concepts (Manifest Boundary)

- **Dynamic Topological Sort:** Maintaining order under incremental edge insertions; deferred to advanced database engine study.
- **Transitive Reduction & Closure:** Matrix multiplication on reachability; not required in standard interview rounds.

---

## 📎 12. Tier 2 Variation Notes Directory & Mini Learning Progression

> *In accordance with AGENTS.md §4.3 & §14 (Write-Behind Lifecycle), dedicated Tier 2 variation notes are authored after solving each problem.*

- 🟢 [`01_kahns_bfs_indegree_peeling.md`](01_kahns_bfs_indegree_peeling.md) — LC #207: In-degree counting and zero-degree queue peeling.
- 🟢 [`02_kahns_sequence_reconstruction.md`](02_kahns_sequence_reconstruction.md) — LC #210: Topological order accumulation and all-or-nothing completeness checking.
- 🟢 [`03_3state_directed_dfs_cycle_coloring.md`](03_3state_directed_dfs_cycle_coloring.md) — LC #802: 3-state cycle detection, back-edge identification, and safe state memoization.
- 🟢 [`04_kahns_inward_leaf_peeling_mht.md`](04_kahns_inward_leaf_peeling_mht.md) — LC #310: Inward degree-1 leaf peeling, wavefront shrinking, and tree centroid detection.
- ↻ `05_dfs_postorder_finish_time.md` — **Revision Queue** (Concept 3D / LC #210 Alt): Postorder traversal reversal and Eulerian topological linearization.
- ⏸️ `06_alien_dictionary_constraint_dag.md` — **Paused (Paid on LC — Local Revision)**: Extracting DAG edges from lexical prefixes (LC #269).
