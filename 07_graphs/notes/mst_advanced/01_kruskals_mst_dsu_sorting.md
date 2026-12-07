# 🎯 Kruskal's Minimum Spanning Tree (Sort + DSU) — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LC #1584 Min Cost to Connect All Points](../../code/mst_advanced/01_lc1584_min_cost_connect_points.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md)  
> **30-Second Takeaway:** On an implicit complete graph of $N$ 2D coordinates (`n*(n-1)/2` edges, `~500k` at `N=1000`), generate upper-triangle `(manhattan_cost, i, j)` tuples, sort in-place with `edges.sort_unstable_by_key(|e| e.0)`, accumulate from `total_min_cost = 0` (`NEVER -1!`) while filtering cycles via `UnionFind::union(u, v)`, and break at `total_edge_used == n - 1` (`0` when `n == 1`).

---

## 📺 1. Recommended Learning Video & Reference Sources

1. **NeetCode — Min Cost to Connect All Points (LC #1584):** Side-by-side breakdown contrasting Kruskal's `O(N^2 log N)` edge sort + DSU against Prim's dense `O(N^2)` / `O(N^2 log N)` cut frontier.
2. **William Fiset — Kruskal's MST Algorithm:** Visual proof of the Cycle & Cut Properties guaranteeing greedy cheapest non-cyclic edge selection always produces a globally optimal spanning tree.
3. **Rust Slice Docs (`sort_unstable_by_key`):** [doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable_by_key](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable_by_key) — In-place zero-allocation pattern-defeating Quicksort (`pdqsort`).

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

- **Production Systems Hook:** Telecom & datacenter fiber backbone provisioning — given $N$ server racks or regional POPs on a coordinate grid, what is the **minimum total copper/fiber length** needed so every rack can reach every other rack without paying for redundant cyclic loops? Unlike Dijkstra (routing latency from 1 root), MST minimizes **total physical cable purchased**.
- **Physical Metaphor — The Cheapest Non-Looping Bid Contractor:** Sort every possible pairwise wire bid from cheapest to priciest. Approve bids one-by-one using your **Engine 4A `UnionFind` inspector** (`#684` rule!): if two racks are still disconnected (`union == true`), lay the wire and add its cost; if they are *already* linked indirectly (`union == false`), reject the redundant bid. Stop the instant `N - 1` wires are laid!

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Invariant / Phase | Exact Mathematical Condition | Boundary & Cycle Behavior |
|---|---|---|
| **Handshake Edge Count** | Upper triangle `j > i` generates strictly `n * (n - 1) / 2` edges (`499,500` at `n = 1000`) | Skips self-loops `(i, i)` and symmetric mirrors `(j, i)` |
| **Manhattan Weight** | `\|x_j - x_i\| + \|y_j - y_i\|` (`<= 4 * 10^6` fits `i32`) | Non-negative; strictly **city-block**, NOT Euclidean `dx^2 + dy^2` |
| **Zero-Accumulator & Tree Size Law** | Start `total_min_cost = 0`, break when `total_edge_used == n - 1` | For `n = 1`, `edges` is empty $\implies$ loop runs `0` times and returns `0` (`TC-03`) |
| **MST $\neq$ Dijkstra (`TC-04`)** | Greedy picks cheapest **single wire**, NOT cheapest path from root `P0` | Connects `P0(0,0), P1(10,0), P2(9,0)` for `9 + 1 = 10` instead of Dijkstra's `19` |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Binding | Ownership / Borrow Type | Guard / Mutation Scope | Why This Layout Works |
|---|---|---|---|
| `edges` | `Vec<(i32, i32, i32)>` (`24` bytes? `12` bytes/tuple contiguous!) | Built once, sorted in-place via `sort_unstable_by_key`, read via `&edges` | Flat `(cost, u, v)` tuples pack inline with zero heap indirection per edge (`~6 MB` at `500k` edges!) |
| `cycle_detector` | Owned `UnionFind` (`parent: Vec<i32>`, `rank: Vec<usize>`, `count`) | Mutated per candidate edge via `.union(edge.1, edge.2)` | Reuses Engine 4A DSU verbatim; Path Compression + Rank keep cycle check $\sim O(1)$ |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Handshake Formula n*(n-1)/2 + Kruskal Execution on TC-01 (`N = 5` -> `10` Pairs -> `4` Wires)

1. WHY N POINTS GENERATES N * (N - 1) / 2 EDGES:
          P0     P1     P2     P3     P4
   P0 │   \    [4]    [13]   [7]    [7]     (4 pairs)
   P1 │   dup   \     [9]    [3]    [7]     (3 pairs)    4 + 3 + 2 + 1 = 10 = 5 * 4 / 2
   P2 │   dup   dup    \     [10]   [14]    (2 pairs)    At N = 1000: 1000 * 999 / 2 = 499,500!
   P3 │   dup   dup   dup     \     [4]     (1 pair)

2. SORTED EDGES & KRUSKAL ACCEPTANCE (`total_min_cost = 0`):
   Sorted: (3, P1,P3) -> (4, P0,P1) -> (4, P3,P4) -> (7, P0,P3) -> (7, P0,P4) -> (7, P1,P4) -> (9, P1,P2) ...
   • (3, P1,P3):  union(1,3) = true  ✅  cost = 0 + 3 = 3,   edges = 1
   • (4, P0,P1):  union(0,1) = true  ✅  cost = 3 + 4 = 7,   edges = 2
   • (4, P3,P4):  union(3,4) = true  ✅  cost = 7 + 4 = 11,  edges = 3
   • (7, P0,P3):  find(0)==find(3)   ❌  cycle! skipped!
   • (7, P0,P4):  find(0)==find(4)   ❌  cycle! skipped!
   • (7, P1,P4):  find(1)==find(4)   ❌  cycle! skipped!
   • (9, P1,P2):  union(1,2) = true  ✅  cost = 11 + 9 = 20, edges = 4 == N - 1 -> BREAK! 🏆
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
// Inside Solution::min_cost_connect_points(points: Vec<Vec<i32>>) -> i32:
let n = points.len();
if n <= 1 {
    return 0;
}
let mut edges = Vec::with_capacity(n * (n - 1) / 2); // Careful: parentheses! Never `n * n - 1 / 2`!
for i in 0..n {
    for j in (i + 1)..n {
        let cost = (points[j][0] - points[i][0]).abs() + (points[j][1] - points[i][1]).abs();
        edges.push((cost, i, j));
    }
}
edges.sort_unstable_by_key(|&(cost, _, _)| cost);

let mut uf = UnionFind::new(n);
let (mut total_cost, mut edges_used) = (0, 0);
for (cost, u, v) in edges {
    if uf.union(u, v) {
        total_cost += cost;
        edges_used += 1;
        if edges_used == n - 1 {
            break;
        }
    }
}
total_cost
```

- **Mantra — `"Sentinel = -1, Sum Accumulator = 0"`:** Never initialize an additive MST sum to `-1`; `-1 + 20 = 19`, and `n = 1` must return `0`.
- **Mantra — `"Parenthesize before dividing: n * (n - 1) / 2"`:** Without parens, `n * n - 1 / 2` evaluates `1 / 2 == 0` (`clippy::identity_op`) and allocates `n * n` instead of `n * (n - 1) / 2`!
- **Mantra — `"Dense graphs favor Prim (O(N) space); Sparse graphs favor Kruskal"`:** Sorting `499,500` edges works on `N = 1000`, taking `~187 ms` unoptimized locally vs `< 1 ms` with Prim's `O(N^2)` cut array!

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

1. **Q: How did Senior AI get `n * (n - 1) / 2 ≈ 5,00,000` edges for `N = 1,000`?**
   - *Answer:* Each of the `n` points can wire to `n - 1` other points (`n * (n - 1)` directed pairings). Because wires are two-way (`P0-P1` == `P1-P0`), dividing by `2` removes mirror copies, giving the exact upper-triangle staircase sum `999 + 998 + ... + 1 = 1000 * 999 / 2 = 499,500 ≈ 5,00,000`.
2. **Q: How does Engine 4C-1 (MST) differ from Engine 4B (Dijkstra) and Engine 4C-2 (Bipartite)?**
   - *Answer:* **Dijkstra** (`4B`) minimizes *individual cumulative distance* (`curr + w`) from 1 root; **MST** (`4C-1`) minimizes *total cable sum* (`N - 1` loop-free edges across all nodes — Kruskal reuses Engine `4A` DSU + sort, Prim reuses Engine `4B` Min-Heap on single edge weight `w`); **Bipartite** (`4C-2`) is an unweighted BFS/DFS 2-coloring check (`Uncolored/Red/Blue`).

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls

| Real Bug Caught During Session | Why All Tests Failed (`-1`) / Errored | The Invariant Fix |
|---|---|---|
| `let boss_of_v = self.find(u);` (`L466` in initial draft) | Passed `u` twice $\implies$ `boss_of_u == boss_of_v` always `true` $\implies$ `union` rejected EVERY edge! | Double-check both parameters: `find(u)` then `find(v)` |
| `let mut total_min_cost: i32 = -1;` (`L498` in initial draft) | Leftover sentinel habit from `#743`/`#787`! Using `+=` shifts every answer by `-1` and breaks `n = 1` | Sum accumulators MUST start at `0` |
| `let y = points[j][1] - points[j][1];` (`L531` caught by `clippy::eq_op`) | Subtracted `j` from `j`, forcing `y == 0` everywhere | Always write `(points[j][1] - points[i][1]).abs()` |
| `self.rank[boss_of_u] < self.rank[v]` (`L472` in initial draft) | Compared root rank against child `v`'s rank instead of `boss_of_v`'s rank | Rank lookups ALWAYS index by root IDs (`boss_of_u`, `boss_of_v`) |

### Part B — Rust Ergonomic & Compiler Pitfalls

| Exact `clippy` / Precedence Diagnostic | What Actually Happened | The 10-Second Rust Mantra Fix |
|---|---|---|
| `clippy::eq_op`: `equal expressions as operands to -` (`L531`) | Instant static catch for `points[j][1] - points[j][1]` copy-paste typo! | Run `cargo clippy` early — static lints catch symmetry typos before tests even run! |
| `clippy::identity_op` on `n * n - 1 / 2` (`L508`) | Operator precedence parses as `(n * n) - (1 / 2) = n * n - 0` (allocates `1,000,000` instead of `499,500`!), and `n * ((n - 1) / 2)` truncates for even `n`! | Write `n * (n - 1) / 2` cleanly (multiplies BEFORE dividing by `2`) |

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

- **Time Complexity (Kruskal):** $\mathcal{O}(N^2 \log(N^2)) = \mathcal{O}(N^2 \log N)$ due to generating & sorting $\frac{N(N-1)}{2}$ edges.
- **Space Complexity (Kruskal):** $\mathcal{O}(N^2)$ (`edges: Vec<(i32, i32, i32)>` = `~6 MB` at `499,500` tuples, zero per-edge object headers unlike Python `list` of `PyObject` tuples!).
- **Verified Local Benchmark Suite (`cargo run --bin 01_lc1584_min_cost_connect_points` — 7/7 Passed):**
  - `TC-01` (LC Ex 1): **12 µs** · `TC-02` (LC Ex 2): **2 µs** · `TC-03` (`N=1` boundary): **1 µs**
  - `TC-04` (Dijkstra vs MST trap): **2 µs** · `TC-05` (Unit square): **3 µs** · `TC-06` (`±10^6` bridge): **2 µs**
  - `TC-07` (`N=1000`, `499,500` edges in unoptimized debug): **186,892 µs (`~187 ms`)** *(showing why Prim's $O(N^2)$ `O(N)`-space cut array is a cool optional speed contrast!)*
  - **LeetCode Submission:** Accepted!

---

## 🔗 9. Related Variations & Next Frontier Links

- **Domain Cheat Sheet:** [`cheat_sheet.md`](cheat_sheet.md) · **Domain Index:** [`README.md`](README.md)
- **Dense Alternative Note Slot:** `02_prims_mst_heap_cut.md` (Prim's $O(N^2)$ / `BinaryHeap<Reverse>` cut frontier on `#1584`)
- **Engine 4C-2 Next Variation:** `03_bipartite_two_coloring.md` (**LC `#785` Is Graph Bipartite?**)
- **Domain 3 Optional Weighted Grid:** `LC #1631` Path With Minimum Effort
