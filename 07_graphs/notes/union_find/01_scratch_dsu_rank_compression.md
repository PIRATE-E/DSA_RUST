# 🎯 Scratch-Built Disjoint Set Union (Path Compression & Rank) — Deep-Dive & Write-Behind Certificate

> **Lab Anchor:** [01_scratch_dsu — UnionFind From First Principles](../../code/union_find/01_scratch_dsu.rs)  
> **Domain Sheet:** [Union-Find (DSU) Master Cheat Sheet](cheat_sheet.md) · **Topic Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **30-Second Takeaway:** Unlike `BinaryHeap`, Rust's `std` provides **no built-in `UnionFind`**. Building `struct UnionFind { parent, rank, count }` from scratch unlocks $\mathcal{O}(\alpha(N)) \approx \mathcal{O}(1)$ live undirected grouping and cycle detection using only $\mathcal{O}(N)$ flat memory—no adjacency lists, no edge storage, and no graph traversal. Combining **Path Compression** in `find(&mut self)` with **Union by Rank** keeps even $10,000$-node chains bounded to depth $\le 13$ while flattening hot queries directly to root.

---

## 📺 1. Recommended Learning Video & Reference Sources

| Source | Focus | Timestamp / Chapter |
| :--- | :--- | :--- |
| **[William Fiset — Disjoint Set (Union-Find)](https://www.youtube.com/watch?v=ibjEGG7ylHk)** | Path compression & Union by Rank | Visual proof of inverse Ackermann $\alpha(N) \le 4$ tree flattening |
| **[NeetCode — Redundant Connection](https://www.youtube.com/watch?v=FXWRE67PLL0)** | Undirected cycle detection via DSU | Why `find(u) == find(v)` catches loops without DFS |
| **[Rust By Example — Methods & `&mut self`](https://doc.rust-lang.org/rust-by-example/fn/methods.html)** | Exclusive mutable borrow rules | Why Path Compression forces `&mut self` on `find()` and sequential root calls |

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### Production Engineering Hook
In network routing controllers, distributed cluster membership managers, image pixel segmentation (connected-component labeling), and Kruskal's Minimum Spanning Tree builders, connections stream in one edge at a time. Re-running DFS/BFS after every new edge would cost $\mathcal{O}(E \cdot (V + E))$ quadratic time. A 40-line `UnionFind` struct handles each incoming link in near-constant amortized time while consuming strictly $\mathcal{O}(V)$ memory regardless of whether 100 or 100 million edges arrive.

### The Physical Metaphor — Tribal Alliances, Direct CEO Hotlines & Box Stacking
- **Identity Init (`new(n)`):** Every warrior begins as chief of their own 1-person tribe (`parent[i] = i`, `rank[i] = 0`, `count = n` separate tribes).
- **Components (`count`):** Total number of independent tribes remaining. Each successful merger reduces total tribes by `1` (`count -= 1`). Redundant handshakes inside the same tribe change nothing.
- **Path Compression (`find`):** When a soldier asks *"Who is our ultimate king?"*, they climb up through captains and generals to the king, then **install a direct hotline straight from themselves to the king** (`parent[x] = root`). Every future lookup resolves in 1 hop!
- **Union by Rank (Box Stacking):** Hang the shorter tree underneath the taller tree! Stacking a 1-ft box under a 3-ft box leaves the ceiling at 3 ft (`rank` unchanged). Total ceiling height only rises by `+1` when two **equal-height** trees merge!

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Operation / Field | Specification | Invariant Guarantee |
| :--- | :--- | :--- |
| **`new(n)`** | `parent = (0..n)`, `rank = [0; n]`, `count = n` | Every node is an isolated root (`parent[i] == i`) with rank `0`. |
| **Root Definition** | `self.parent[r] == r` | Self-loop marks the group representative; forest contains zero multi-node cycles. |
| **`find(&mut self, x)`** | Recursive/iterative climb + `parent[x] = root` | Every node on the queried path gets rewired straight to the ultimate root. |
| **`union(&mut self, x, y)`** | `if rx == ry { return false; }` | Cycles/duplicates return `false` **before** modifying `rank` or `count`. |
| **Rank Promotion** | `rank[winner] += 1` **only when `rank[rx] == rank[ry]`** | Caps worst-case tree depth to $\lfloor \log_2 N \rfloor$ ($\le 13$ for $N = 10,000$). |

### 3.2 Rust Ownership & Borrowing Matrix

| Member / Signature | Rust Type & Borrow Mode | Lifetime / Mutability Rule | Why This Ownership Model |
| :--- | :--- | :--- | :--- |
| `parent` | `Vec<usize>` (Owned) | Heap buffer of size $N$ | Stores flat CEO pointers ($\mathcal{O}(N)$ RAM regardless of edge count $E$). |
| `rank` | `Vec<u32>` (Owned) | Heap buffer of size $N$ | Small 32-bit height upper bounds; zero pointer overhead. |
| `count` | `usize` (Owned Scalar) | Read via `count(&self)` | $O(1)$ live province/island counter avoiding $O(N)$ root scans. |
| `find(&mut self, x)` | Mutable borrow `&mut self` | Exclusive access during query | Path Compression actively mutates `self.parent` shortcuts! |
| Sequential `union` roots | `let rx = self.find(x); let ry = self.find(y);` | Drops 1st `&mut self` loan before 2nd | Prevents `error[E0499]` double mutable borrow conflicts. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Rank-3 Tree Flattening & `count` Invariant Trace (Drills TC-04 & TC-05)
====================================================================================
PART A — PATH COMPRESSION (TC-05: 8-Node Rank-3 Tree):
  Before find(7):                         After uf.find(7) & uf.find(3):
         0 (Root, Rank 3)                        0 (Root, Rank 3)
       ┌─┴─┬───┐                            ┌──┬─┴─┬──┬──┐
       1   2   4                            1  2   3  4  7  <── parent[7]=0, parent[3]=0
           │   ├─┐                             │      ├─┐      (Fake shortcut wires node
           3   5 6                             ...    5 6       straight to root! Zero
                 │                                              edge (7,0) ever existed!)
                 7  (depth 3)

PART B — UNION BY RANK & `count` GUARD (TC-03 & TC-04):
  Start n=5:  count=5  | max_rank=0  | {0}, {1}, {2}, {3}, {4}
  union(0,1): count=4  | rank[0]=1   | {0,1}, {2}, {3}, {4}         (tie 0==0 -> rank 1)
  union(0,2): count=3  | max_rank=1  | {0,1,2}, {3}, {4}           (rank 0 < 1 -> NO bump!)
  union(0,2): count=3  | returns false! (boss 0 == 0 -> NO decrement to count!)
  union(3,4): count=2  | rank[3]=1   | {0,1,2}, {3,4}
  union(0,3): count=1  | rank[0]=2   | {0,1,2,3,4}                 (tie 1==1 -> rank 2!)
====================================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(), // Everyone begins as their own CEO
            rank: vec![0; n],
            count: n,                 // n isolated groups at t=0
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    // Takes `&mut self` because Path Compression rewires shortcuts into `self.parent`
    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] == x {
            return x;
        }
        let boss_of_x = self.find(self.parent[x]);
        self.parent[x] = boss_of_x; // Direct CEO hotline!
        boss_of_x
    }

    pub fn union(&mut self, x: usize, y: usize) -> bool {
        // Sequential borrows avoid E0499 (`&mut self` used one at a time)
        let boss_of_x = self.find(x);
        let boss_of_y = self.find(y);

        if boss_of_x == boss_of_y {
            return false; // Cycle / same group: NEVER touch rank or count!
        }

        // Smaller tree hangs under taller tree; rank grows ONLY on equal-height tie!
        if self.rank[boss_of_x] > self.rank[boss_of_y] {
            self.parent[boss_of_y] = boss_of_x;
        } else if self.rank[boss_of_y] > self.rank[boss_of_x] {
            self.parent[boss_of_x] = boss_of_y;
        } else {
            self.parent[boss_of_y] = boss_of_x;
            self.rank[boss_of_x] += 1;
        }
        self.count -= 1;
        true
    }

    pub fn connected(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y) // NLL drops LHS `&mut self` before RHS runs!
    }
}
```

### The Plain-English Rust Mantras Unpacked:
1. **"Path Compression forces `&mut self` on `find()`:"** Querying mutates `self.parent` shortcuts, so lookups take `&mut self` and callers declare `let mut uf`.
2. **"Sequentialize root lookups (`let rx = ...; let ry = ...;`):"** Avoids `error[E0499]` double mutable borrow conflicts when manipulating multiple roots.
3. **"Rank grows ONLY on equal ties (`rank[winner] += 1`):"** Attaching a smaller tree never increases the taller tree's ceiling.
4. **"No merge = no decrement (`if rx == ry { return false; }`):"** Cycle/duplicate checks exit early before touching `self.count -= 1`.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

- **Q1: What does `component` mean, and why add `count: usize` if `parent` + `rank` already track groups?**
  - **A:** A *component* is 1 isolated cluster/island of connected nodes (e.g., 1 province in LC #547). While `parent` and `rank` hold all cluster memberships, scanning `0..n` for roots (`parent[i] == i`) at the end takes $O(N)$ time. Tracking `count` (starting at `n`, decrementing by `1` strictly when two *different* roots merge) gives the live number of disjoint components in **$O(1)$** time.
- **Q2: If DSU stores `parent: Vec<usize>`, how is that NOT equivalent to an Edge List or Adjacency List?**
  - **A:** `adj: Vec<Vec<usize>>` preserves **true physical roads** and grows with $E$ ($\mathcal{O}(V+E)$ RAM). `parent` is fixed at $\mathcal{O}(V)$ slots—even if 100 million edges arrive—and **Path Compression intentionally invents fake CEO shortcuts** (`parent[7] = 0` even when edge `(7, 0)` never existed!), trading path/distance memory for $\approx O(1)$ group checks.
- **Q3: Why didn't recursive `find()` overflow the call stack on `TC-07` (`10,000` chain merges), and why did `self.find(x) == self.find(y)` compile without `E0499`?**
  - **A:** Union by Rank caps max tree depth at $\lfloor \log_2(10,000) \rfloor = 13$ frames, making recursion completely stack-safe as long as rank/size balancing is present! And in `self.find(x) == self.find(y)`, Rust's NLL evaluates the LHS `self.find(x)` to a `usize` copy and drops its `&mut self` borrow *before* calling the RHS `self.find(y)`.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
1. **The Missing Prerequisite Anchor (`count` Confusion):**  
   - *Dialogue Scar:* Initial mental summary only listed `parent` + `rank`; introducing `count: usize` without explaining `count = n` $\to$ `count -= 1` per real merge caused temporary confusion until grounded as *"starting with $N$ islands, subtracting 1 per real handshake"*.  
   - *The Invariant Fix:* **`count` = live root count (`if rx != ry { count -= 1 }`).**
2. **Never Use Recursive `find()` Without Rank/Size:**  
   - *Engineering Guard:* Recursive Path Compression is concise and stack-safe ($\le 20$ frames) **only because** Union by Rank guarantees balanced depth; without Rank, a linear chain overflows the call stack on $N = 10^5$.

### Part B — Rust Ergonomic & Compiler Pitfalls
1. **Unused `mut` & Redundant Third `else if` Branch:**  
   - *Observation:* In recursive `find(&mut self, mut x: usize)`, `mut` on `x` is only needed for iterative two-pass loops; and in `union`, `else { ... }` covers equality automatically after `>` and `<`. *(Zero compiler warnings with `cargo clippy`!)*

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **Time Complexity:** $\mathcal{O}(\alpha(N))$ amortized per `find` / `union` / `connected`, where $\alpha(N) \le 4$ for every practical input size ($N \le 10^{80}$). Initializing `new(n)` takes $\mathcal{O}(N)$.
- **Space Complexity:** $\mathcal{O}(N)$ contiguous flat memory (`parent`, `rank`, `count`) — zero adjacency lists, zero `HashMap`/`HashSet` overhead.

### Benchmark Performance
In [`cargo run --bin 01_scratch_dsu`](../../code/union_find/01_scratch_dsu.rs), all **7/7 drills passed** on the first run with **0 Clippy warnings**:
- TC-01 (Identity Init, $n=5$): **11 µs**
- TC-02 (Basic Merges & Transitivity): **2 µs**
- TC-03 (Cycle Rejection & Count Guard): **2 µs**
- TC-04 (Union by Rank Height Preservation): **2 µs**
- TC-05 (Depth-3 Path Compression Proof): **2 µs**
- TC-06 (Boundary $n=0$ & $n=1$): **3 µs**
- TC-07 (10,000 Sequential Chain Merges): **480 µs**

---

## 🔗 9. Related Variations & Next Frontier Links

- 📋 **Parent Domain Cheat Sheet:** [cheat_sheet.md](cheat_sheet.md)
- 🧭 **Umbrella Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md)
- ⏭️ **Immediate Domain 4 Targets:**
  - **Number of Provinces (LC #547):** Apply `UnionFind` to an $N \times N$ symmetric adjacency matrix and return `uf.count()`.
  - **Redundant Connection (LC #684):** Stream 1-indexed undirected edges and return the first edge where `!uf.union(u, v)`.
  - **Accounts Merge (LC #721):** String equivalence grouping via DSU.
- ⏭️ **Upcoming Weighted World:**
  - **Domain 3 (`shortest_path`):** Dijkstra's Min-Heap (`LC #743 Network Delay Time`).
  - **Domain 5 (`mst_advanced`):** Kruskal's MST (`Sort + UnionFind` — `LC #1584 Min Cost to Connect All Points`).
