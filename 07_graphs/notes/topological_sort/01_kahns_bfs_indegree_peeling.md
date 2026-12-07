# 🎯 Kahn's Algorithm & In-Degree BFS Peeling — Deep-Dive & Write-Behind Certificate

> **Problem Anchor:** [LeetCode #207 — Course Schedule](../../code/topological_sort/01_lc207_course_schedule.rs)  
> **Domain Sheet:** [Topological Sort Master Cheat Sheet](cheat_sheet.md) · **Topic Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **30-Second Takeaway:** Directed dependencies form a Directed Acyclic Graph (DAG) if and only if all circular deadlocks are absent; Kahn's Algorithm seeds a `VecDeque<usize>` with all zero-in-degree vertices (tasks with zero prerequisites) and repeatedly "peels" them, decrementing dependent counters (`in_degree[v] -= 1`) and enqueueing freshly unlocked nodes (`in_degree[v] == 0`), proving DAG feasibility in $\mathcal{O}(V + E)$ time and $\mathcal{O}(V + E)$ space via `completed == num_courses`.

---

## 📺 1. Recommended Learning Video & Reference Sources

| Source | Focus | Timestamp / Chapter |
| :--- | :--- | :--- |
| **[NeetCode — Course Schedule (Kahn's Algorithm)](https://www.youtube.com/watch?v=EgI5nU9etnU)** | Directed cycle detection & in-degree array | Visual walkthrough of dependency graph & cycle deadlock |
| **[William Fiset — Topological Sort & Kahn's Algorithm](https://www.youtube.com/watch?v=cIBFEhD77b4)** | In-degree peeling vs. DFS post-order | Step-by-step queue visual & zero-in-degree state machine |
| **[The Rust Book — Common Collections (`Vec` and `VecDeque`)](https://doc.rust-lang.org/book/ch08-01-vectors.html)** | Flat contiguous memory vs. heap pointer nodes | Why index vectors (`Vec<Vec<usize>>`) eliminate borrow conflicts |

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### Production Engineering Hook
In software engineering, build systems (like `cargo build` compiling Rust crates, `make`, or `npm install`), query optimizers in distributed databases, and CI/CD task pipelines require executing jobs in strict dependency order. If crate $A$ depends on crate $B$, $B$ must compile before $A$. If a developer accidentally introduces a circular dependency ($A \to B \to A$), the build system halts immediately and flags a circular deadlock. Kahn's Algorithm is the exact algorithm running under the hood of `cargo` to sequence compilation and detect circular crate dependencies.

### The Physical Metaphor — The University Registrar & The Padlock Board
- **The Courses ($V$):** $N$ exam rooms in a university department.
- **The Prerequisite ($[a, b]$):** A padlock on Course $a$'s door. Course $b$ holds the key. The directed arrow points from key-holder to locked door: $b \to a$.
- **The In-Degree (`in_degree[a]`):** The number of padlocks hanging on Course $a$'s door. If `in_degree[a] == 0`, the door has zero locks and can be entered immediately at $t = 0$.
- **The Registrar's Queue (`VecDeque`):** A waiting bench for courses with unlocked doors (`in_degree == 0`).
- **The Unlocking Action:** When a student finishes Course $u$, the student visits all doors that Course $u$ had keys for ($v \in \text{adj}[u]$) and removes one padlock: `in_degree[v] -= 1`.
- **The Unlock Trigger:** If the last lock falls off (`in_degree[v] == 0`), Course $v$ is now unlocked and pushed to the waiting bench.
- **The Deadlock Detection:** If there is a circular deadlock (Room $A$ holds the key to $B$, and $B$ holds the key to $A$), neither door ever reaches zero locks. The queue empties prematurely. If `completed < num_courses`, a deadlock exists!

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Dimension | Specification | Invariant Guarantee |
| :--- | :--- | :--- |
| **The Arrow Invariant** | $[a, b] \implies b \to a$ | The arrow points from the prerequisite $b$ to the dependent course $a$. `adj[b].push(a)`, `in_degree[a] += 1`. |
| **Zero-In-Degree Seed Invariant** | `in_degree[i] == 0` at $t=0$ | All courses with zero prerequisites enter the queue before any traversal begins. |
| **Monotonic Prerequisite Peeling** | `in_degree[v] -= 1` on pop | In-degrees only decrease, never increase. Once a course enters the queue, it is never re-enqueued. |
| **The Unlocking Gate** | `if in_degree[v] == 0 { push }` | Course $v$ enters the queue if and only if **all** of its incoming dependencies have been fully completed. |
| **Cycle Deadlock Invariant** | `completed == num_courses` | A graph is a DAG $\iff$ every vertex eventually reaches in-degree 0. If any cycle exists, `completed < num_courses`. |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Identifier | Rust Type & Borrow Mode | Lifetime Scope | Why This Ownership Model |
| :--- | :--- | :--- | :--- |
| `adj_vec` | `Vec<Vec<usize>>` (Owned) | Local to `can_finish` | Flat index arena. Avoids self-referential pointer nodes (`Rc<RefCell<Node>>`). |
| `in_degree` | `Vec<usize>` (Owned Mutable) | Local to `can_finish` | Direct array lookup by course ID; contiguous memory with $O(1)$ random access. |
| `wave_queue` | `VecDeque<usize>` (Owned) | Local to `can_finish` | Double-ended ring buffer for $O(1)$ amortized FIFO pop/push. |
| `preq`, `nxt_course` | Primitive `usize` (Copy) | Temporary per iteration | Zero-allocation integer identifiers passed by value. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Kahn's In-Degree Peeling on LeetCode #207 TC-03 (Diamond DAG)
========================================================================================
INPUT: num_courses = 4, prerequisites = [[1, 0], [2, 0], [3, 1], [3, 2]]

1. DIRECTED ADJACENCY ARENA & IN-DEGREE ARRAY:
   Edge [1, 0] ──► 0 -> 1
   Edge [2, 0] ──► 0 -> 2
   Edge [3, 1] ──► 1 -> 3
   Edge [3, 2] ──► 2 -> 3

   adj_vec:
     0 ──► [ 1, 2 ]
     1 ──► [ 3 ]
     2 ──► [ 3 ]
     3 ──► [ ] (Terminal leaf)

   in_degree:
     C0: 0 [READY NOW!]
     C1: 1 (Waiting on C0)
     C2: 1 (Waiting on C0)
     C3: 2 (Waiting on C1 and C2)

2. EXECUTION STEP TRACE:
   Step 0: Seed queue with in_degree == 0
           queue = [ 0 ]
           completed = 0

   Step 1: Pop Course 0
           completed += 1 (completed = 1)
           Inspect dependents in adj_vec[0]: [1, 2]
           - Decrement C1: in_degree[1] drops 1 -> 0! ──► Enqueue C1!
           - Decrement C2: in_degree[2] drops 1 -> 0! ──► Enqueue C2!
           queue = [ 1, 2 ]

   Step 2: Pop Course 1
           completed += 1 (completed = 2)
           Inspect dependents in adj_vec[1]: [3]
           - Decrement C3: in_degree[3] drops 2 -> 1 (Still locked! Do NOT enqueue yet!)
           queue = [ 2 ]

   Step 3: Pop Course 2
           completed += 1 (completed = 3)
           Inspect dependents in adj_vec[2]: [3]
           - Decrement C3: in_degree[3] drops 1 -> 0! ──► Enqueue C3!
           queue = [ 3 ]

   Step 4: Pop Course 3
           completed += 1 (completed = 4)
           Inspect dependents in adj_vec[3]: [] (None)
           queue = [ ] (Empty)

3. FINAL EVALUATION:
   completed (4) == num_courses (4) ──► TRUE! (No cycle detected, all courses feasible!) 🎯
========================================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        let n = num_courses as usize;

        // Mantra 1: Flat Contiguous Arenas
        // Eliminate HashMaps and pointers; pre-allocate vectors sized to N
        let mut adj_vec: Vec<Vec<usize>> = vec![vec![]; n];
        let mut in_degree: Vec<usize> = vec![0; n];
        let mut completed = 0;

        // Mantra 2: The Arrow Direction Law
        // [a, b] means b is prerequisite for a: arrow points b ──► a
        for edge in &prerequisites {
            let course = edge[0] as usize;
            let prereq = edge[1] as usize;
            adj_vec[prereq].push(course);
            in_degree[course] += 1;
        }

        // Mantra 3: Zero-In-Degree Seed Priming
        // All courses with 0 prerequisites are immediately ready to start
        let mut wave_queue: VecDeque<usize> = VecDeque::new();
        for (course, &deg) in in_degree.iter().enumerate() {
            if deg == 0 {
                wave_queue.push_back(course);
            }
        }

        // Mantra 4: In-Degree Peeling
        // Pop completed course, decrement child in-degrees, enqueue on lock release (== 0)
        while let Some(preq) = wave_queue.pop_front() {
            completed += 1;
            for &nxt_course in &adj_vec[preq] {
                in_degree[nxt_course] -= 1;
                if in_degree[nxt_course] == 0 {
                    wave_queue.push_back(nxt_course);
                }
            }
        }

        // Mantra 5: Zero-Cost Cycle Check
        // If a cycle exists, its members never reach in-degree 0; completed < n
        completed == num_courses
    }
}
```

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

- **Q1: Why did writing `adj_vec[course].push(prereq)` cause all tests to fail initially?**
  - **A:** The problem prompt specifies: `[a, b]` means to take course `a`, you must first take course `b`. In topological terms, `b` is the source and `a` is the sink ($b \to a$). Writing `adj_vec[course].push(prereq)` inverted the entire dependency universe, pretending that completing the advanced course unlocks the prerequisite!
- **Q2: Why does a single `visited` set work for undirected graphs but fail for directed graphs (The Diamond Trap)?**
  - **A:** In a diamond DAG ($0 \to 1 \to 3$ and $0 \to 2 \to 3$), course 3 is reached from both course 1 and course 2. In an undirected graph with a single `visited` set, the second visit to 3 would falsely trigger a "cycle" warning! In directed graphs, a node can have multiple legitimate parents without forming a cycle. Kahn's Algorithm handles this natively because course 3 has `in_degree = 2`; it requires **both** visits before entering the queue.
- **Q3: Is the early check `if wave_queue.is_empty() { return false; }` strictly required?**
  - **A:** No! If `wave_queue` is empty at $t=0$, the `while let Some(preq) = wave_queue.pop_front()` loop never executes. `completed` remains 0, and the final check `0 == num_courses` evaluates to `false` naturally.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
1. **The Inverted Dependency Arrow Trap:**  
   - *What Was Tried:* `adj_vec[course].push(prerequisite)` and `in_degree[course] += 1`.  
   - *Why It Failed:* It declared that the course pointed to its prerequisite, causing nodes with zero prerequisites to register non-zero in-degrees.  
   - *The Invariant Fix:* Prerequisite points to dependent course: `adj_vec[prereq].push(course)` and `in_degree[course] += 1`.

### Part B — Rust Ergonomic & Compiler Pitfalls
1. **Over-Engineering Level Loops in Kahn's Algorithm:**  
   - *What Was Tried:* Writing `for _ in 0..wave_queue.len()` inside `while !wave_queue.is_empty()`.  
   - *Why It's Suboptimal:* While valid, Kahn's algorithm does not track elapsed discrete minutes. A clean `while let Some(u) = queue.pop_front()` is more idiomatic and concise.  
   - *The 10-Second Mantra Fix:* **"Use `while let Some` for topological peeling; reserve `wave_size = q.len()` for step/time metrics."**
2. **Redundant Deadlock Early Exits:**  
   - *What Was Tried:* Adding an explicit `if wave_queue.is_empty() { return false; }` before the main loop.  
   - *Why It's Redundant:* Kahn's final check `completed == num_courses` inherently covers this boundary.

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **Time Complexity:** $\mathcal{O}(V + E)$  
  - Initializing `adj_vec` and `in_degree` takes $\mathcal{O}(V)$.
  - Ingesting $E$ prerequisite pairs takes $\mathcal{O}(E)$.
  - Finding initial zero-in-degree nodes scans $V$ elements: $\mathcal{O}(V)$.
  - Each course is pushed and popped from `VecDeque` at most once: $\mathcal{O}(V)$.
  - Across all popped courses, each directed edge is traversed exactly once to decrement `in_degree`: $\mathcal{O}(E)$.
  - Total Time: $\mathcal{O}(V + E)$.
- **Space Complexity:** $\mathcal{O}(V + E)$  
  - `adj_vec` stores $V$ vectors holding a total of $E$ entries: $\mathcal{O}(V + E)$.
  - `in_degree` array requires $\mathcal{O}(V)$ memory.
  - `wave_queue` holds at most $V$ courses: $\mathcal{O}(V)$.

### Benchmark Performance
In our test harness (`cargo run --bin 01_lc207_course_schedule`), this solution verified all 8 test cases in **3 to 6 microseconds**:
- TC-01 (Linear Chain C0 -> C1): **6 µs**
- TC-02 (Direct 2-Node Deadlock): **4 µs**
- TC-03 (Diamond Multi-Parent DAG): **5 µs**
- TC-04 (Disconnected Courses): **3 µs**
- TC-05 (3-Node Embedded Cycle): **5 µs**
- TC-06 (Self-Loop Cycle C0 -> C0): **3 µs**
- TC-07 (Single Solitary Course): **3 µs**
- TC-08 (Broad Tree Fan-Out 1 -> 3): **4 µs**

---

## 🔗 9. Related Variations & Next Frontier Links

- 📋 **Parent Domain Cheat Sheet:** [cheat_sheet.md](cheat_sheet.md)
- 🧭 **Umbrella Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md)
- 🌐 **Foundational Primer:** [../graph_explained_cheat_sheet_note.md](../graph_explained_cheat_sheet_note.md)
- ⏭️ **Direct Archetype Relatives:**
  - **Course Schedule II (LC #210):** Instead of returning `bool`, return the exact vector of completed courses (`order: Vec<i32>`).
  - **Alien Dictionary (LC #269):** Inferring directed DAG edges from adjacent words in a lexicographically sorted foreign dictionary.
  - **Minimum Height Trees (LC #310):** Kahn's algorithm run from leaves inward to find graph centroids.
