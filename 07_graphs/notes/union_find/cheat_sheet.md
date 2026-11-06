# 🤝 Union-Find (DSU) Master Cheat Sheet & 30-Second Invariants

> **Primary Objective:** Within 30 seconds of reading a dynamic connectivity or undirected cycle prompt, construct the complete, zero-allocation `UnionFind` struct with path compression and rank unioning, and execute set queries in $\mathcal{O}(\alpha(N))$ time.
> **Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md) · **Domain Index:** [README.md](README.md)

---

## 📺 1. Curated Learning Sources

| Source | Focus | Key Takeaway |
| :--- | :--- | :--- |
| **[William Fiset — Disjoint Set (Union-Find)](https://www.youtube.com/watch?v=ibjEGG7ylHk)** | Path compression & Union by Rank | Visual animation of tree flattening and root repointing. |
| **[NeetCode — Redundant Connection](https://www.youtube.com/watch?v=FXWRE67PLL0)** | Undirected cycle detection | Why checking `find(u) == find(v)` replaces DFS cycle checking. |
| **[Rust By Example — Struct Methods](https://doc.rust-lang.org/rust-by-example/fn/methods.html)** | `&mut self` ergonomics | Why mutating internal vectors during queries requires mutable self. |

---

## 🧭 2. 30-Second Archetype Decision Tree (Prompt ──► Exact Pattern + Rust Type)

```text
Title: Union-Find (DSU) Archetype Decision Tree
========================================================================================
Prompt asks about connected groups, redundant edges, or dynamic merges?
│
├─► 1. Does the problem ask to find a REDUNDANT EDGE that creates a cycle in an undirected graph?
│      └── YES ──► Archetype 02: DSU Cycle Check (`if !uf.union(u, v) -> redundant edge!`)
│
├─► 2. Does the problem ask to COUNT ISOLATED PROVINCES or CONNECTED COMPONENTS?
│      └── YES ──► Archetype 01: Canonical DSU (query `uf.components` count directly)
│
├─► 3. Does the problem dynamically ADD LAND CELLS to a 2D grid and track islands?
│      └── YES ──► Archetype 03: 2D Grid Flattening (`id = r * cols + c`) + DSU
│
└─► 4. Does the problem merge USERS, EMAILS, or ACCOUNTS based on shared identifiers?
       └── YES ──► Archetype 04: String-to-ID Hash Map + DSU Equivalence Merging
========================================================================================
```

---

## ⚖️ 3. Dual Invariant Matrix (Algorithmic Target Matrix + Rust Read/Write Borrow Matrix)

### 3.1 Algorithmic Target Matrix

| Operation | Invariant Condition | Result / Effect | Amortized Time Complexity |
| :--- | :--- | :--- | :--- |
| **`find(x)`** | `parent[root] == root` | Returns ultimate set representative; flattens parent pointers along search path to root. | $\mathcal{O}(\alpha(N)) \approx \mathcal{O}(1)$ |
| **`union(x, y)`** | Trees are disjoint if `root_x != root_y` | Attaches root of smaller rank under root of larger rank; decrements component count by 1. | $\mathcal{O}(\alpha(N)) \approx \mathcal{O}(1)$ |
| **`connected(x, y)`** | Shared equivalence class | Returns `true` if `find(x) == find(y)`. | $\mathcal{O}(\alpha(N)) \approx \mathcal{O}(1)$ |

### 3.2 Rust Ownership & Borrowing Matrix

| Struct Field / Method | Ownership & Borrow Mode | Why This Signature |
| :--- | :--- | :--- |
| `parent: Vec<usize>` | Owned vector | Maps each node index to its parent index; identity initialized `parent[i] = i`. |
| `rank: Vec<u32>` | Owned vector | Tracks upper bound of tree height to balance merges. |
| `count: usize` | Owned primitive | Tracks live number of disjoint components; decremented on successful union. |
| `fn find(&mut self, x: usize)` | `&mut self` | Path compression actively modifies `self.parent` elements during lookup. |
| `fn union(&mut self, x, y)` | `&mut self` | Updates `parent`, `rank`, and `count` fields in-place. |

---

## 🐍 4. CPython ↔ Rust & `DFS/BFS` ↔ `DSU` Bridge Delta (Why Bother When We Already Have BFS/DFS?)

> **Terminology Note:** **Disjoint Set (DSU)** and **Union-Find** are **two names for the exact same data structure**: *DSU* describes **what** it stores (non-overlapping sets), while *Union-Find* names **the two operations** (`find(x)` and `union(x, y)`).

### 4.1 `DFS / BFS + visited` vs. `Union-Find (DSU)` — Complete Engineering Contrast

| Dimension | `DFS / BFS + visited` (Graph Traversal) | `Union-Find / DSU` (Group Tracker Struct) | Winner |
|---|---|---|---|
| **What It Actually Is** | Graph **traversal algorithm** (walks roads step-by-step). | Standalone **data structure** (maintains equivalence groups). | Different tools! |
| **Memory Required** | **$\mathcal{O}(V + E)$** (`adj: Vec<Vec<usize>>` + `visited: Vec<bool>`). Must store every edge! | **Strictly $\mathcal{O}(V)$** (`parent: Vec<usize>`, `rank: Vec<u32>`). Never stores edges—even if $E = 10^8$! | **DSU** ($O(V)$ RAM) |
| **Static Map Components** (`#547`, `#200`) | Builds `adj` and walks once in $\mathcal{O}(V + E)$. | Streams edges without building `adj` in $\mathcal{O}(V + E \cdot \alpha(V))$ with less code. | Tie / **DSU** simpler |
| **Live Edge Stream + Queries** (`#684`, Kruskal) | **Disaster ($\mathcal{O}(E \cdot (V+E)) \implies$ TLE!):** Must re-walk graph after every new edge! | **$\approx \mathcal{O}(1)$ amortized per edge** (`uf.union(u, v)`); zero re-walks! | **DSU** ($1000\times$ faster) |
| **Shortest Path / Exact Route** (`#1091`, `#127`) | Preserves topology, hop counts, and exact node-to-node paths. | **Impossible!** DSU throws away real roads and collapses chains to depth $\le 1$. | **DFS / BFS** |
| **Directed Graphs / DAGs** (`#207`, `#802`) | Respects one-way arrows (`u -> v`) & detects back-edges. | **Broken!** Treats edges symmetrically (`u ≡ v`); turns diamonds ($A \to B \leftarrow C$) into false cycles. | **DFS / Kahn's** |

### 4.2 Why `parent: Vec<usize>` Is NOT an Edge List or Adjacency List

| Property | Adjacency List (`adj: Vec<Vec<usize>>`) | DSU `parent: Vec<usize>` |
|---|---|---|
| **Meaning of Stored Pointer** | **Real Topology:** *"A physical road exists between `u` and `v`."* | **Administrative Hierarchy:** *"Node `x` currently answers to Boss `parent[x]`."* |
| **Can It Invent Fake Shortcuts?** | **Never.** Edges remain untouched forever. | **YES — By Design!** Path Compression rewires `4 -> 3 -> 2 -> 1 -> 0` into `parent[4] = 0`, even though edge `(4, 0)` NEVER existed in the graph! |
| **Memory Growth With $E$ Edges** | Grows linearly with every edge ($\mathcal{O}(V + E)$). | Constant **$\mathcal{O}(V)$**—two edges or ten million edges take the exact same `V` slots! |

### 4.3 CPython ↔ Rust Mechanics Contrast

| Feature | Python DSU Implementation | Rust High-Performance DSU |
| :--- | :--- | :--- |
| **Parent Array** | `parent = list(range(n))` | `let parent: Vec<usize> = (0..n).collect();` |
| **Encapsulation** | Loose functions or `class UnionFind:` | Dedicated struct `struct UnionFind { parent: Vec<usize>, rank: Vec<u32>, count: usize }` |
| **Find Signature** | `def find(self, x):` (Python allows mutating `self.parent` silently) | `fn find(&mut self, mut x: usize) -> usize` (Rust enforces exclusive mutable borrow) |
| **Simultaneous Finds** | `if self.find(x) == self.find(y):` (Allowed) | Must evaluate sequentially: `let (rx, ry) = (uf.find(x), uf.find(y));` (Prevents `E0499` double `&mut self` borrow!) |

---

## 🧠 5. Physical Metaphor Register (1:1 Physical Analogy per Mechanism)

1. **Union-Find — The Tribal Alliance System:**
   Imagine ancient tribes. At the beginning, every warrior is their own tribal chief. When two warriors agree to ally, their tribes merge under whichever chief has the larger army. `find(x)` asks: "Who is your ultimate chieftain?"
2. **Path Compression — The Direct Hotline:**
   The first time warrior $X$ wants to know who the ultimate king is, they ask their captain, who asks the general, who asks the king. Having finally identified the king, warrior $X$ (and everyone along the chain) gets a direct radio hotline to the king. Future inquiries take exactly 1 hop ($O(1)$).
3. **Union by Rank — Merging Corporations:**
   When a small startup merges with Google, the startup becomes a subsidiary under Google's corporate hierarchy. Google's management depth does not increase. Only when two companies of identical size merge does the combined tree depth increase by 1.

---

## 🛠️ 6. Idiomatic Rust Syntax Bank (Runnable ≤25-line Templates with Invariant Comments)

### Template 1: Canonical Complete `UnionFind` Struct

```rust
pub struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<u32>,
    pub count: usize,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
            count: n,
        }
    }

    // Iterative find with path compression (zero recursion stack)
    pub fn find(&mut self, mut x: usize) -> usize {
        let mut root = x;
        while root != self.parent[root] {
            root = self.parent[root];
        }
        // Path compression: flatten path directly to root
        while x != root {
            let next = self.parent[x];
            self.parent[x] = root;
            x = next;
        }
        root
    }

    // Returns true if sets merged; false if already in same set (cycle!)
    pub fn union(&mut self, x: usize, y: usize) -> bool {
        let root_x = self.find(x);
        let root_y = self.find(y);
        if root_x == root_y {
            return false; // Invariant: cycle detected
        }
        // Union by rank: smaller tree points to larger tree
        if self.rank[root_x] < self.rank[root_y] {
            self.parent[root_x] = root_y;
        } else if self.rank[root_x] > self.rank[root_y] {
            self.parent[root_y] = root_x;
        } else {
            self.parent[root_y] = root_x;
            self.rank[root_x] += 1;
        }
        self.count -= 1;
        true
    }
}
```

---

## 🔬 7. Visual Memory Model (Fenced ASCII Stack/Heap/Guard Layout + State Table)

```text
Title: Path Compression Flattening & Rank Merge Visual
========================================================================================
1. BEFORE PATH COMPRESSION (Find node 3):
       0 (Root)
       │
       1
       │
       2
       │
       3  <-- Query: find(3) must climb 3 steps: 3 -> 2 -> 1 -> 0

2. AFTER PATH COMPRESSION:
       0 (Root)
     ┌─┼─┬─┐
     │ │ │ │
     1 2 3 4   <-- Next query for 1, 2, or 3 resolves in O(1) step!

3. UNION BY RANK (Merge Tree A of Rank 2 with Tree B of Rank 1):
       Root A (Rank 2)           Root B (Rank 1)
          │                         │
        Node A1                   Node B1
             ▼
       Root A (Rank 2)   <-- Root B attached under Root A!
       ┌─────┴─────┐         Height of combined tree remains Rank 2!
     Node A1     Root B
                   │
                 Node B1
========================================================================================
```

---

## 🛡️ 8. Compiler Diagnostics & Chakravyuh Decoder Table (`error[E0xxx]` ──► Why ──► Fix)

| Compiler Error | Root Cause | Plain-English Mantra & 10s Fix |
| :--- | :--- | :--- |
| `error[E0499]: cannot borrow *self as mutable more than once at a time` | Writing `if self.find(u) == self.find(v)` in a single statement. | **"Sequentialize mutable lookups."** Extract root variables: `let r1 = uf.find(u); let r2 = uf.find(v);`. |
| `error[E0596]: cannot borrow uf as mutable, as it is not declared as mutable` | Declared `let uf = UnionFind::new(n);` without `mut`. | **"Path compression demands `mut`."** Write `let mut uf = UnionFind::new(n);`. |
| `attempt to subtract with overflow` | Decrementing `self.count` below 0. | **"Guarded by union."** If `root_x == root_y`, early return `false` before decrementing `count`. |

---

## ⚠️ 9. Condensed Trap Archive (`What You Assumed` ──► `What Compiler/Runtime Saw` ──► `10s Mantra Fix`)

1. **Trap: Omitting Path Compression in `find()`**
   - *What You Assumed:* Simply traversing `while x != parent[x]` is fast enough.
   - *What Actually Happened:* Degenerate linear chains turn each operation into $O(N)$, causing $O(N^2)$ Time Limit Exceeded!
   - *10s Mantra Fix:* **"Always compress paths in find: point every ancestor directly to root."**
2. **Trap: Confusing Node IDs with 1-Indexed Inputs**
   - *What You Assumed:* Graph nodes are $0 \dots N-1$.
   - *What LeetCode Spec Actually Had:* Many problems use $1$-based indexing ($1 \dots N$).
   - *10s Mantra Fix:* **"Initialize with $N+1$ capacity or decrement to 0-index on ingest."**
3. **Trap: Using DSU for Directed Cycle Detection**
   - *What You Assumed:* DSU detects cycles in any graph.
   - *What Actually Happened:* DSU does not track directed edge flow. Two directed edges converging on a single node ($1 \to 3 \leftarrow 2$) do not form a cycle, but DSU would report them as connected!
   - *10s Mantra Fix:* **"DSU detects cycles in UNDIRECTED graphs only; use DFS 3-state for directed graphs."**

---

## 🏆 10. Solved Problem Library (Problem | Archetype | Key Rust Mantra | Code & Note Links)

| # | Problem | Difficulty | Archetype | Key Rust Mantra | Code Link | Note Link | Status |
|---|---|---|---|---|---|---|---|
| 01 | Build Union-Find (DSU) from Scratch | Medium | Scratch DSU Engine (`parent`, `rank`, `count`) | `(0..n)` init + recursive path compression + tie-only `rank += 1` + `count -= 1` guard | [`01_scratch_dsu.rs`](../../code/union_find/01_scratch_dsu.rs) | [`01_scratch_dsu_rank_compression.md`](01_scratch_dsu_rank_compression.md) | 🟢 Mastered |
| 02 | Number of Provinces (LC `#547`) | Medium | Symmetric Matrix Component Counting | `parent = (0..n).collect()` + path compression + `boss_of_u == boss_of_v` count guard (`0ms` LC) | [`02_lc547_number_of_provinces.rs`](../../code/union_find/02_lc547_number_of_provinces.rs) | [`02_provinces_matrix_dsu.md`](02_provinces_matrix_dsu.md) | 🟢 Mastered |
| 03 | Redundant Connection (LC `#684`) | Medium | Undirected Edge-Stream Cycle Detection | `(0..=n)` 1-indexed alloc + `union(u, v) -> bool` first `false` return + trailing `vec![]` fallback | [`03_lc684_redundant_connection.rs`](../../code/union_find/03_lc684_redundant_connection.rs) | [`03_undirected_cycle_detection_dsu.md`](03_undirected_cycle_detection_dsu.md) | 🟢 Mastered |

---

## ⏳ 11. Deferred Concepts (Manifest Boundary)

- **Persistent Union-Find:** Rollback support via operation stacks; useful in advanced offline queries and geometry, not standard SDE interviews.
- **Concurrent Lock-Free Union-Find:** Wait-free disjoint sets with atomic CAS; deferred to advanced systems concurrency.

---

## 📎 12. Tier 2 Variation Notes Directory & Mini Learning Progression

> *In accordance with AGENTS.md §4.3 & §14 (Write-Behind Lifecycle), dedicated Tier 2 variation notes are authored after solving each problem.*

- 🟢 [`01_scratch_dsu_rank_compression.md`](01_scratch_dsu_rank_compression.md) — Scratch `UnionFind` build, Path Compression, Union by Rank, and `count` tracking.
- 🟢 [`02_provinces_matrix_dsu.md`](02_provinces_matrix_dsu.md) — LC #547: Matrix ingestion into DSU and component counting (`0ms` LC Accepted).
- 🟢 [`03_undirected_cycle_detection_dsu.md`](03_undirected_cycle_detection_dsu.md) — LC #684: Redundant connection edge pruning (1-indexed `0..=n` + `bool` cycle return).
- ⏳ `04_grid_flattening_dsu.md` — LC #1319: 2D matrix dynamic connectivity.
- ⏳ `05_accounts_merge_string_equivalence.md` — LC #721: String hashing to integer DSU merging.
