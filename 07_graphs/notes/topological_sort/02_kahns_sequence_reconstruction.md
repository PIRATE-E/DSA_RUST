# 🎯 Kahn's Sequence Reconstruction — Deep-Dive & Write-Behind Certificate

> **Problem Anchor:** [LeetCode #210 — Course Schedule II](../../code/topological_sort/02_lc210_course_schedule_ii.rs)  
> **Domain Sheet:** [Topological Sort Master Cheat Sheet](cheat_sheet.md) · **Topic Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **30-Second Takeaway:** Topological sequence reconstruction extends Kahn's cycle test by recording each zero-in-degree vertex as it is popped into an output buffer `topological_order: Vec<i32>`; the critical invariant is the **All-or-Nothing Completeness Gate** (`if completed == num_courses { topological_order } else { vec![] }`), which ensures embedded sub-graph cycles do not emit partial or corrupt sequences in $\mathcal{O}(V + E)$ time and $\mathcal{O}(V + E)$ auxiliary space.

---

## 📺 1. Recommended Learning Video & Reference Sources

| Source | Focus | Timestamp / Chapter |
| :--- | :--- | :--- |
| **[NeetCode — Course Schedule II](https://www.youtube.com/watch?v=Akt3glAwyfY)** | Topological ordering & cycle recovery | Full walkthrough of output buffer accumulation and cycle empty return |
| **[William Fiset — Topological Sort Algorithm](https://www.youtube.com/watch?v=eL-KzMXODXX)** | Kahn's BFS vs. DFS Post-Order | Comparing sequence generation via in-degree reduction vs. finish-time reversal |
| **[The Rust Book — Vectors (`Vec`)](https://doc.rust-lang.org/book/ch08-01-vectors.html)** | Pre-allocating capacity via `Vec::with_capacity` | Eliminating dynamic re-allocations during sequence accumulation |

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### Production Engineering Hook
In package managers like Cargo (`cargo build`), compiler toolchains (`rustc`, LLVM), and build orchestrators (Bazel, Make), determining *if* dependencies can compile is only half the battle. The compiler must produce the **exact linear sequence of compilation steps** executed across threads. If crate $D$ requires $B$ and $C$, and both require $A$, the build graph must emit a valid build plan such as $[A, B, C, D]$ or $[A, C, B, D]$. If any circularity is embedded anywhere within the dependency graph (even if only 2 out of 1,000 packages form a cycle), the build orchestrator must abort completely and return an empty execution plan—never execute an incomplete, corrupted subset.

### The Physical Metaphor — The University Graduation Audit
- **The Degree Audit:** A student must complete all $N$ courses to graduate.
- **The Prerequisite Board ($b \to a$):** Course $b$ is a prerequisite for Course $a$.
- **The Transcript Ledger (`topological_order`):** As courses are unlocked and completed, the registrar records each course onto the student's official transcript.
- **The Embedded Trap:** Suppose Courses 4 and 3 are independent ($4 \to 3$), but Courses 0, 1, and 2 form a closed circular deadlock ($0 \to 1 \to 2 \to 0$). The student finishes Course 4, then Course 3. But they are permanently blocked on Courses 0, 1, and 2.
- **The All-or-Nothing Rule:** The university cannot grant a degree with only 2 out of 5 courses completed! If `completed < num_courses`, the transcript is marked invalid and shredded: return an empty list `[]`.

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Dimension | Specification | Invariant Guarantee |
| :--- | :--- | :--- |
| **The Arrow Invariant** | $[a, b] \implies b \to a$ | Directed edge from prerequisite $b$ to target $a$: `adj_vec[b].push(a)`, `in_degree[a] += 1`. |
| **Zero-In-Degree Seed Invariant** | `in_degree[i] == 0` at $t=0$ | All immediately accessible root courses enter `VecDeque` initially. |
| **Monotonic Order Ledger** | `topological_order.push(curr as i32)` | Popping from the queue is equivalent to taking the course; appended strictly in valid dependency order. |
| **Dynamic Prerequisite Peeling** | `in_degree[v] -= 1` | When course $u$ is finished, every dependent course $v$ has one prerequisite satisfied. |
| **The All-or-Nothing Completeness Gate** | `if completed == num_courses { order } else { vec![] }` | If any embedded cycle exists, fewer than $N$ courses are peeled. Any partial array is discarded. |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Identifier | Rust Type & Borrow Mode | Lifetime Scope | Why This Ownership Model |
| :--- | :--- | :--- | :--- |
| `adj_vec` | `Vec<Vec<usize>>` (Owned) | Local to `find_order` | Flat index arena. Eliminates pointer-chasing and borrow-checker conflicts. |
| `in_degree` | `Vec<usize>` (Owned Mutable) | Local to `find_order` | Contiguous array lookup by course ID; $O(1)$ random-access mutations. |
| `wave_queue` | `VecDeque<usize>` (Owned) | Local to `find_order` | High-performance double-ended ring buffer for $O(1)$ amortized FIFO operations. |
| `topological_order` | `Vec<i32>` (Owned Mutable) | Local to `find_order` | Pre-allocated capacity buffer `Vec::with_capacity(num_courses as usize)` for zero re-allocations. |
| `course as i32` | Cast primitive (`usize` to `i32`) | Ephemeral per push | Conforms internal zero-cost indexing (`usize`) to LeetCode's signed interface (`i32`). |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Kahn's Sequence Reconstruction on Diamond DAG with Disconnected Roots
========================================================================================
Graph Topology:
   Course 0 ──► Course 1 ──► Course 3
      │                         ▲
      └───────► Course 2 ───────┘

Initial In-Degrees:
   in_degree[0] = 0 (Seed)
   in_degree[1] = 1 (Depends on 0)
   in_degree[2] = 1 (Depends on 0)
   in_degree[3] = 2 (Depends on 1, 2)

Trace Table:
┌──────┬────────────┬─────────────┬────────────────────────┬──────────────────────┬───────────┐
│ Step │ Pop (curr) │ Action Taken│ in_degree State        │ wave_queue           │ order     │
├──────┼────────────┼─────────────┼────────────────────────┼──────────────────────┼───────────┤
│ Init │    —       │ Seed q with │ [0: 0, 1: 1, 2: 1, 3:2]│ [0]                  │ []        │
│      │            │ in_deg == 0 │                        │                      │           │
│ 1    │ 0          │ push order, │ [0: 0, 1: 0, 2: 0, 3:2]│ [1, 2]               │ [0]       │
│      │            │ peel 1 & 2  │ 1 & 2 unlock (deg=0)   │                      │           │
│ 2    │ 1          │ push order, │ [0: 0, 1: 0, 2: 0, 3:1]│ [2]                  │ [0, 1]    │
│      │            │ peel 3      │ 3 deg becomes 1        │                      │           │
│ 3    │ 2          │ push order, │ [0: 0, 1: 0, 2: 0, 3:0]│ [3]                  │ [0, 1, 2] │
│      │            │ peel 3      │ 3 unlocks (deg=0)      │                      │           │
│ 4    │ 3          │ push order  │ [0: 0, 1: 0, 2: 0, 3:0]│ []                   │ [0, 1, 2, │
│      │            │ sink node   │                        │                      │  3]       │
└──────┴────────────┴─────────────┴────────────────────────┴──────────────────────┴───────────┘
Termination Check:
   completed == 4 == num_courses ──► VALID! Return [0, 1, 2, 3] (or [0, 2, 1, 3]).
========================================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
use std::collections::VecDeque;

impl Solution {
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        let n = num_courses as usize;
        let mut adj_vec: Vec<Vec<usize>> = vec![vec![]; n];
        let mut in_degree: Vec<usize> = vec![0; n];

        // 1. Ingestion: Arrow flows from prerequisite to dependent course
        for pair in prerequisites {
            let course = pair[0] as usize;
            let prereq = pair[1] as usize;
            adj_vec[prereq].push(course);
            in_degree[course] += 1;
        }

        // 2. Queue Priming: Seed all zero-in-degree nodes
        let mut wave_queue: VecDeque<usize> = VecDeque::new();
        for i in 0..n {
            if in_degree[i] == 0 {
                wave_queue.push_back(i);
            }
        }

        // 3. Sequence Accumulation Buffer
        let mut topological_order: Vec<i32> = Vec::with_capacity(n);
        let mut completed = 0;

        // 4. In-Degree Peeling Loop
        while let Some(preq) = wave_queue.pop_front() {
            completed += 1;
            topological_order.push(preq as i32);

            for &nxt_course in &adj_vec[preq] {
                in_degree[nxt_course] -= 1;
                if in_degree[nxt_course] == 0 {
                    wave_queue.push_back(nxt_course);
                }
            }
        }

        // 5. All-or-Nothing Completeness Gate
        if completed == num_courses {
            topological_order
        } else {
            vec![]
        }
    }
}
```

### The Plain-English Rust Mantras Unpacked:
1. **"Pre-allocate the order vector:"** `Vec::with_capacity(n)` guarantees that pushing all $N$ course identifiers performs zero heap re-allocations.
2. **"Cast once at boundaries:"** Use `usize` everywhere internally for vector indexing; cast to `i32` only when pushing to `topological_order` or comparing against `num_courses`.
3. **"The All-or-Nothing Gate:"** An embedded cycle halts in-degree peeling prematurely. Returning `topological_order` directly without checking `completed == num_courses` returns an incomplete, invalid sequence.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

- **Q1: Why did Test Case 5 fail with `[4, 3]` when returning `topological_order` directly?**
  - **A:** Test Case 5 had disconnected components: courses 4 and 3 formed an acyclic chain ($4 \to 3$), while courses 0, 1, and 2 formed an isolated cycle ($0 \to 1 \to 2 \to 0$). The queue processed course 4, then course 3, adding both to `topological_order`. The cycle nodes never reached in-degree 0. Without the completeness check, the function returned `[4, 3]`, which is an incomplete plan for 5 courses! LeetCode requires returning `[]` if *any* courses cannot be finished.
- **Q2: Does Kahn's Algorithm guarantee a unique topological ordering?**
  - **A:** No! Whenever the queue contains more than one element (e.g., both Course 1 and Course 2 have in-degree 0 simultaneously), either course can be popped first. Both $[0, 1, 2, 3]$ and $[0, 2, 1, 3]$ are mathematically valid topological sorts. Any valid permutation satisfies the LeetCode specification.
- **Q3: What if we needed a deterministic or lexicographically smallest ordering?**
  - **A:** Simply swap `VecDeque<usize>` for `BinaryHeap<Reverse<usize>>`! By popping from a Min-Heap instead of a FIFO queue, zero-in-degree nodes are always processed in ascending order of their IDs.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
1. **The Partial Embedded Cycle Return Trap:**  
   - *What Was Tried:* Returning `topological_order` unconditionally at the end of the function.  
   - *Why It Failed on TC-05:* In graphs with both acyclic components and embedded cycles, the acyclic components successfully peel into `topological_order` (e.g. `[4, 3]`), while the cyclic nodes stall. Returning `topological_order` outputs 2 courses instead of failing.  
   - *The Invariant Fix:* **"Verify `completed == num_courses` before returning the sequence; otherwise return `vec![]`."**

### Part B — Rust Ergonomic & Compiler Pitfalls
1. **Integer Type Mismatch on Push:**  
   - *What Was Tried:* `topological_order.push(preq)`, where `preq: usize` and `topological_order: Vec<i32>`.  
   - *Why the Compiler Complained (`E0308`):* Rust strictly forbids implicit numeric casts between pointer-width `usize` and 32-bit signed integer `i32`.  
   - *The 10-Second Mantra Fix:* **"Explicitly cast: `topological_order.push(preq as i32)`."**

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **Time Complexity:** $\mathcal{O}(V + E)$  
  - Initializing `adj_vec`, `in_degree`, and pre-allocated `topological_order` takes $\mathcal{O}(V)$.
  - Ingesting $E$ prerequisite edges takes $\mathcal{O}(E)$.
  - Queue priming scans $V$ nodes: $\mathcal{O}(V)$.
  - Each node is pushed to and popped from `VecDeque` exactly once: $\mathcal{O}(V)$.
  - Each directed edge is traversed exactly once: $\mathcal{O}(E)$.
  - Final completeness check is $\mathcal{O}(1)$.
  - Total Time: $\mathcal{O}(V + E)$.
- **Space Complexity:** $\mathcal{O}(V + E)$  
  - `adj_vec` stores $V$ vectors containing $E$ edge targets: $\mathcal{O}(V + E)$.
  - `in_degree` requires $\mathcal{O}(V)$ space.
  - `wave_queue` holds at most $V$ nodes: $\mathcal{O}(V)$.
  - `topological_order` holds at most $V$ integers: $\mathcal{O}(V)$.

### Benchmark Performance
In our test harness (`cargo run --bin 02_lc210_course_schedule_ii`), this solution verified all 8 test cases in **3 to 5 microseconds**:
- TC-01 (Linear Chain C0 -> C1): **5 µs**
- TC-02 (Classic Diamond Multi-Parent DAG): **4 µs**
- TC-03 (Direct 2-Node Deadlock Cycle): **3 µs**
- TC-04 (Disconnected Nodes with Zero Edges): **3 µs**
- TC-05 (Partial Embedded Cycle with Acyclic Tail): **3 µs**
- TC-06 (Self-Loop Cycle C0 -> C0): **3 µs**
- TC-07 (Single Solitary Course): **3 µs**
- TC-08 (Broad Tree Fan-Out 1 -> 3): **4 µs**

---

## 🔗 9. Related Variations & Next Frontier Links

- 📋 **Parent Domain Cheat Sheet:** [cheat_sheet.md](cheat_sheet.md)
- 🧭 **Umbrella Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md)
- ⏮️ **Sibling Archetype:** [01_kahns_bfs_indegree_peeling.md](01_kahns_bfs_indegree_peeling.md) — Course Schedule (LC #207)
- ⏭️ **Direct Archetype Relatives:**
  - **Course Schedule IV (LC #1462):** Querying reachability on DAGs using Floyd-Warshall or BFS reachability bitsets.
  - **Alien Dictionary (LC #269):** Inferring directed DAG edges from adjacent words in a sorted dictionary.
  - **Minimum Height Trees (LC #310):** Kahn's algorithm run in reverse (peeling degree-1 leaves inward to find tree centroids).
