# 🎯 3-State Directed DFS (Tri-Coloring) & Eventual Safe States — Deep-Dive & Write-Behind Certificate

> **Problem Anchor:** [LeetCode #802 — Find Eventual Safe States](../../code/topological_sort/03_lc802_find_eventual_safe_states.rs)  
> **Domain Sheet:** [Topological Sort Master Cheat Sheet](cheat_sheet.md) · **Topic Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **30-Second Takeaway:** In directed graphs, a binary `visited` boolean falsely flags diamond DAG convergences as cycles; the 3-State Tri-Coloring algorithm distinguishes active ancestors (`State 1: Visiting / Gray`) from completed subtrees (`State 2: Safe / Black`), pinpointing directed back-edge cycles in $\mathcal{O}(V + E)$ time and $\mathcal{O}(V)$ auxiliary space while memoizing safe components for instant reuse.

---

## 📺 1. Recommended Learning Video & Reference Sources

| Source | Focus | Timestamp / Chapter |
| :--- | :--- | :--- |
| **[NeetCode — Find Eventual Safe States](https://www.youtube.com/watch?v=Re_v080zTuE)** | 3-state DFS & cycle memoization | Visual walkthrough of visiting states and terminal sink pruning |
| **[William Fiset — Tarjan's & Cycle Finding in Directed Graphs](https://www.youtube.com/watch?v=wUgWX0Nc4NY)** | Call-stack recursion & back-edges | Theoretical foundation of tree edges, forward edges, and back-edges |
| **[The Rust Book — Iterators and Closures](https://doc.rust-lang.org/book/ch13-02-iterators.html)** | Zero-cost functional pipelines | Transforming state buffers into sorted results via `.enumerate().filter().map()` |

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### Production Engineering Hook
In garbage collectors (such as JVM or Python's cyclic GC), async runtime task schedulers (Tokio, Node.js event loop), and database lock managers, transactions or memory blocks can form deadlocks. A process is considered **eventually safe** if all possible execution paths lead to a successful terminal release. If a process can even theoretically branch into a circular wait chain, it is unsafe and must be quarantined. The 3-state DFS algorithm is the classical foundation used in static program analyzers to detect unresolvable livelocks and deadlocks without executing the runtime.

### The Physical Metaphor — The Mountain Ropes Expedition
- **The Ledges ($V$):** Mountain ledges connected by one-way sliding ropes ($u \to v$).
- **State 0 (Unvisited / White):** Unexplored territory. No climber has stepped here yet.
- **State 1 (Visiting / Gray — The Active Climbing Rope):** You step onto a ledge and tie a lifeline to your harness. As you rappel down through $u \to v \to w$, the rope stays attached to you, running straight back to base camp through all your ancestors.
  - **The Back-Edge (The Cycle):** If you take a downward rope and land on a ledge where **your own lifeline is already tied** (State 1), you have looped around in a circle! You are trapped in an endless loop.
- **State 2 (Safe / Black — The Certified Safe Camp):** If every path leading down from a ledge safely reaches an exit camp with no further drops (out-degree 0), you unclip your rope, hammer in a permanent green **"Certified Safe"** signpost (State 2), and climb back up.
  - **The Cross-Edge Memoization:** Any subsequent explorer from a completely different cliff who reaches this ledge sees the green signpost and knows in 1 microsecond: *"This path is 100% safe."* They do not need to re-climb the cliffs below!

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Dimension | Specification | Invariant Guarantee |
| :--- | :--- | :--- |
| **The Terminal Anchor** | `graph[i].is_empty()` | Any node with out-degree 0 trivially terminates all paths and is unconditionally safe. |
| **The Path-Safety Law** | $\forall v \in \text{adj}[u], v \text{ is safe}$ | A node is safe if and only if **all** of its outgoing neighbors lead to safe terminal states. |
| **Tri-State Tri-Coloring** | $0 \to 1 \to 2$ Lifecycle | `0` = Unvisited, `1` = Active on recursion stack, `2` = Confirmed safe & memoized. |
| **The Back-Edge Rule** | `state[v] == 1 \implies \text{Cycle}` | Encountering an active ancestor on the call stack proves the existence of a directed cycle. |
| **Ascending Order Invariant** | Linear scan over `0..n` | Evaluating or filtering nodes in natural integer index order guarantees sorted output without extra sorting. |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Identifier | Rust Type & Borrow Mode | Lifetime Scope | Why This Ownership Model |
| :--- | :--- | :--- | :--- |
| `graph` | `&[Vec<i32>]` (Borrowed Immutable) | Across all DFS calls | Read-only input topology. Borrowing prevents cloning nested heap vectors. |
| `visited_state_rope` | `&mut [usize]` (Borrowed Mutable) | Across recursive stack | Contiguous flat state arena. Directly indexed by node ID for $O(1)$ updates. |
| `node`, `neighbor` | Primitive `usize` (Copy) | Per stack frame | Zero-allocation integer identifiers passed by value. |
| `safe_nodes` | `Vec<i32>` (Collected Owned) | Output buffer | Result of functional iterator chain `.filter().map().collect()`. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: 3-State DFS Trace on 7-Node Graph with Embedded Cycle (0->1->3->0)
========================================================================================
Graph Topology:
   Node 0 ──► Node 1 ──► Node 3 ──► Node 0 (CYCLE!)
     │          │
     ▼          ▼
   Node 2     Node 2
     │
     ▼
   Node 5 (Terminal Sink)   Node 4 ──► Node 5     Node 6 (Terminal Sink)

Trace Steps:
┌──────┬───────┬────────────────────────────┬────────────────────────────┬─────────────┐
│ Step │ Node  │ Action Taken               │ State Transitions          │ Return Val  │
├──────┼───────┼────────────────────────────┼────────────────────────────┼─────────────┤
│ 1    │ DFS 0 │ Set State 1 (Visiting)     │ state[0] = 1               │ Pending     │
│ 2    │ DFS 1 │ Recurse from 0: set State 1│ state[1] = 1               │ Pending     │
│ 3    │ DFS 2 │ Recurse from 1: set State 1│ state[2] = 1               │ Pending     │
│ 4    │ DFS 5 │ Recurse from 2: graph[5]=[]│ state[5] = 1 ──► state[5]=2│ false (Safe)│
│ 5    │ Pop 2 │ All edges of 2 safe!       │ state[2] = 2               │ false (Safe)│
│ 6    │ Cont 1│ Next neighbor of 1 is 3    │ —                          │ —           │
│ 7    │ DFS 3 │ Recurse from 1: set State 1│ state[3] = 1               │ Pending     │
│ 8    │ Edge 0│ Neighbor of 3 is 0!        │ state[0] == 1 ──► BACK-EDGE│ true (Cycle)│
│ 9    │ Pop 3 │ Cycle detected!            │ state[3] stays 1 (Unsafe)  │ true (Cycle)│
│ 10   │ Pop 1 │ Child 3 returned cycle!    │ state[1] stays 1 (Unsafe)  │ true (Cycle)│
│ 11   │ Pop 0 │ Child 1 returned cycle!    │ state[0] stays 1 (Unsafe)  │ true (Cycle)│
│ 12   │ DFS 4 │ Recurse: neighbor 5 is St 2│ state[4] = 1 ──► state[4]=2│ false (Safe)│
│ 13   │ DFS 6 │ graph[6] == [] (Terminal)  │ state[6] = 1 ──► state[6]=2│ false (Safe)│
└──────┴───────┴────────────────────────────┴────────────────────────────┴─────────────┘
Final Safe State Filter (state == 2):
   Nodes with State 2: [2, 4, 5, 6] ──► Ascending Order: [2, 4, 5, 6]
========================================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
impl Solution {
    pub fn eventual_safe_nodes(graph: Vec<Vec<i32>>) -> Vec<i32> {
        let n = graph.len();
        // 0 = Unvisited, 1 = Visiting (in active stack), 2 = Safe
        let mut state: Vec<u8> = vec![0; n];

        for u in 0..n {
            if state[u] == 0 {
                Self::has_cycle(u, &graph, &mut state);
            }
        }

        // Functional filter directly extracts safe nodes in ascending order
        state
            .iter()
            .enumerate()
            .filter(|(_, &s)| s == 2)
            .map(|(node, _)| node as i32)
            .collect()
    }

    /// Returns true if a cycle is detected, false if the node is safe.
    fn has_cycle(node: usize, graph: &[Vec<i32>], state: &mut [u8]) -> bool {
        if state[node] == 1 {
            return true; // Hit an active ancestor on the call stack: Back-Edge!
        }
        if state[node] == 2 {
            return false; // Memoized safe branch: zero re-traversal!
        }

        state[node] = 1; // Mark as actively visiting

        for &neighbor in &graph[node] {
            if Self::has_cycle(neighbor as usize, graph, state) {
                return true; // If any path loops, this node is unsafe
            }
        }

        state[node] = 2; // All outgoing paths certified safe!
        false
    }
}
```

### The Plain-English Rust Mantras Unpacked:
1. **"Slice borrowing over Vector references:"** Pass `graph: &[Vec<i32>]` and `state: &mut [u8]` to eliminate pointer indirection and enable slice ergonomics.
2. **"Free ascending order via enumeration:"** Calling `.enumerate()` over the `0..n` state vector naturally iterates indices from $0$ to $n-1$, avoiding an explicit $\mathcal{O}(N \log N)$ sort.
3. **"State 2 is self-promoting:"** The callee marks itself as `2` upon clean return; the parent caller does not need to duplicate the assignment.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

- **Q1: Why does a standard binary `visited` set fail completely on directed graphs?**
  - **A:** The Diamond Convergence Problem. In an acyclic graph with paths $0 \to 1 \to 3$ and $0 \to 2 \to 3$, node $3$ is visited first via branch $1$. When branch $2$ explores node $3$, a binary `visited` set flags node $3$ as "already seen" and falsely concludes a cycle exists. Directed graphs require 3 states to differentiate between "currently being visited on my branch" (State 1) and "already finished on another branch" (State 2).
- **Q2: Does the outer loop need to store `has_cycle = res_u`?**
  - **A:** No! The purpose of calling `has_cycle` in the outer loop is solely to populate the `state` array with `1`s (unsafe/cyclic) or `2`s (safe). The return value of the top-level call can be discarded; the final answer is extracted directly by filtering all indices where `state[i] == 2`.
- **Q3: What happens to nodes in a cycle? Do they ever get marked State 2?**
  - **A:** Never. When the back-edge is hit (`state[v] == 1`), the function immediately returns `true` up the recursion chain. The line `state[node] = 2` is never reached for any node participating in or leading into the cycle; they remain permanently in State 1.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
1. **The Diamond False-Positive Cycle Trap:**  
   - *What Was Considered:* Using a single `HashSet` or boolean array to check if a node was visited.  
   - *Why It Failed:* Sinks with multiple parent nodes (like node 5 in Example 1, targeted by both 2 and 4) caused the second parent to panic and falsely report a cycle.  
   - *The Invariant Fix:* **"Only `State 1` (in-stack ancestor) is a cycle; `State 2` is a safe cross-edge."**

### Part B — Rust Ergonomic & Compiler Pitfalls
1. **Redundant Callee State Overwriting:**  
   - *What Was Tried:* Manually writing `visited_state[*neighbor as usize] = 2;` inside the loop after the recursive call returned `false`.  
   - *Why It's Redundant:* The recursive function `dfs_3_state_eval` already executes `visited_state[node] = 2` at the tail before returning `false`.  
   - *The 10-Second Mantra Fix:* **"Trust the callee guarantee: the child node promotes itself before returning."**
2. **Unused Component Return Variable:**  
   - *What Was Written:* `let mut has_cycle: bool = false; ... has_cycle = res_u;`.  
   - *Compiler Symptom:* `warning: value assigned to has_cycle is never read`.  
   - *The 10-Second Mantra Fix:* **"Side effects live in the mutable buffer: invoke for mutation without binding unused booleans."**

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **Time Complexity:** $\mathcal{O}(V + E)$  
  - Initializing `state` takes $\mathcal{O}(V)$.
  - Outer loop scans $V$ nodes.
  - Each node enters `State 1` at most once and transitions to `State 2` at most once.
  - Every outgoing directed edge is examined at most once during traversal.
  - Final functional filter scans $V$ elements.
  - Total Time: $\mathcal{O}(V + E)$.
- **Space Complexity:** $\mathcal{O}(V)$  
  - `state` buffer uses $V$ bytes: $\mathcal{O}(V)$.
  - The recursion stack can reach at most $V$ frames in the worst case (a linear graph): $\mathcal{O}(V)$.
  - Total Space: $\mathcal{O}(V)$.

### Benchmark Performance
In our test harness (`cargo run --bin 03_lc802_find_eventual_safe_states`), this solution verified all 8 test cases in **1 to 12 microseconds**:
- TC-01 (LeetCode Example 1 with Cycle 0->1->3->0): **12 µs**
- TC-02 (Self-Loop and Disconnected Cycle): **2 µs**
- TC-03 (Completely Acyclic Tree DAG): **2 µs**
- TC-04 (Completely Closed 3-Node Cycle): **1 µs**
- TC-05 (Disconnected Components with Self-Loop): **2 µs**
- TC-06 (Single Solitary Terminal Node): **1 µs**
- TC-07 (Single Node Self-Loop): **1 µs**
- TC-08 (Forked Path with One Safe and One Cycle Branch): **2 µs**

---

## 🔗 9. Related Variations & Next Frontier Links

- 📋 **Parent Domain Cheat Sheet:** [cheat_sheet.md](cheat_sheet.md)
- 🧭 **Umbrella Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md)
- ⏮️ **Sibling In-Degree Variations:**
  - **Course Schedule (LC #207):** [01_kahns_bfs_indegree_peeling.md](01_kahns_bfs_indegree_peeling.md) — Forward in-degree peeling.
  - **Course Schedule II (LC #210):** [02_kahns_sequence_reconstruction.md](02_kahns_sequence_reconstruction.md) — Linear sequence accumulation.
- ⏭️ **Direct Next Frontier Links:**
  - **Reverse Kahn's Alternative:** Solving LC #802 via reverse edge adjacency list and in-degree peeling starting from terminal nodes.
  - **Disjoint Set Union (Domain 4 / Engine 4A):** Near $\mathcal{O}(1)$ dynamic connectivity and undirected cycle detection.
