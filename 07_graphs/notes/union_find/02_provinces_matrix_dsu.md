# 🎯 Matrix Component Counting (Union-Find) — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LC #547 Number of Provinces](../../code/union_find/02_lc547_number_of_provinces.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md)  
> **30-Second Takeaway:** An `n x n` connectivity matrix represents $N$ cities (not $N \times N$ grid tiles): scan edges cleanly, merge disjoint provinces in `parent: Vec<usize>` via Path Compression while guarding `boss_of_u == boss_of_v`, and read `distinct_groups` directly at `0ms` on LeetCode.

---

## 📺 1. Recommended Learning Video & Reference Sources

1. **NeetCode — Number of Provinces (LC #547):** Classic visual walk-through contrasting DFS component counting against Union-Find (`parent` array merging).
2. **Rust `std::slice::Iter::skip` & `enumerate` Docs:** [doc.rust-lang.org/std/iter/trait.Iterator.html#method.skip](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.skip) — Bounds-safe upper-triangle matrix iteration without manual index guards.
3. **Upstream Foundation Lab:** [`01_scratch_dsu_rank_compression.md`](01_scratch_dsu_rank_compression.md) — Core `UnionFind` (`parent`, `rank`, `count`) mechanics built from scratch before solving `#547`.

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

- **Production Systems Hook:** Microservice cluster discovery & VPC peering tables — given an $N \times N$ reachability matrix between $N$ servers (`ping[i][j] == 1`), operations teams immediately need to know how many isolated network partitions remain without allocating heavyweight graph adjacency lists.
- **Physical Metaphor — Highway Distance Chart:** Think of the distance chart on the back of a road atlas listing `N` cities along **both** the rows and columns. If City `0` connects to City `1`, then `"Row 0, Col 1"` says `1` and `"Row 1, Col 0"` says `1` (the exact same highway seen from the opposite end!). Start with `N` independent territories (`distinct_groups = N`); each genuine cross-territory road merges two territories into one (`distinct_groups -= 1`).

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Invariant / Phase | Exact Mathematical Condition | Boundary & Cycle Behavior |
|---|---|---|
| **Graph Model** | $V = \{0 \dots N - 1\}$ ($N$ cities, NOT $N^2$ grid cells) | $N = 1 \implies [[1]] \implies 1$ province (`1 <= count <= N`) |
| **Symmetric Matrix Law** | `is_connected[i][j] == is_connected[j][i]` and `is_connected[i][i] == 1` | Diagonal `i == j` is a self-loop (`continue`); lower triangle (`j < i`) mirrors upper triangle (`j > i`) |
| **Cycle Guard Invariant** | `if boss_of_u == boss_of_v { return; }` | Dense rings (e.g. `0-1-2-3-0`) leave `distinct_groups` untouched instead of subtracting down to `0` |
| **Termination State** | Return `distinct_groups` (`uf.count()`) | Total clusters left after scanning all active `1` edges |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Binding | Ownership / Borrow Type | Guard / Mutation Scope | Why This Layout Works |
|---|---|---|---|
| `is_connected` | `Vec<Vec<i32>>` borrowed via `.iter()` | Read-only shared slices `&[i32]` | Zero `Vec<Vec<usize>>` adjacency-list copy — inspects matrix in place |
| `parent` | `Vec<usize>` (`&mut Vec<usize>` / `&mut [usize]`) | Mutated sequentially inside `find` and `union` | Flat `8N`-byte contiguous buffer; zero `Rc<RefCell<...>>` heap nodes |
| `distinct_groups` | `i32` (`&mut i32` in helper) | Decremented by `1` strictly on `boss_of_u != boss_of_v` | Single scalar avoids counting `parent[i] == i` roots at the end |
| `boss_of_u`, `boss_of_v` | `usize` locals | Sequential `find` calls on separate statements | Prevents `E0499` double `&mut parent` borrow in a single expression |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Symmetric Matrix "Upper Triangle" vs Full Scan & DSU Parent Compression

1. MATRIX GEOMETRY (N = 4 Cities):
             Col 0      Col 1      Col 2      Col 3
           ┌──────────┬──────────┬──────────┬──────────┐
    Row 0  │ \ SELF   │ ★ CHECK  │ ★ CHECK  │ ★ CHECK  │ ◄── .skip(0 + 1) -> 3 cells
           ├──────────┼──────────┼──────────┼──────────┤
    Row 1  │  mirror  │ \ SELF   │ ★ CHECK  │ ★ CHECK  │ ◄── .skip(1 + 1) -> 2 cells
           ├──────────┼──────────┼──────────┼──────────┤
    Row 2  │  mirror  │  mirror  │ \ SELF   │ ★ CHECK  │ ◄── .skip(2 + 1) -> 1 cell
           ├──────────┼──────────┼──────────┼──────────┤
    Row 3  │  mirror  │  mirror  │  mirror  │ \ SELF   │ ◄── .skip(3 + 1) -> 0 cells
           └──────────┴──────────┴──────────┴──────────┘
   ★ CHECK cells shrink 3 -> 2 -> 1 -> 0: literally a right triangle in the top-right corner!

2. TRACE ON TC-01: is_connected = [[1,1,0], [1,1,0], [0,0,1]]
   Initial:  parent = [0, 1, 2],  distinct_groups = 3
   (0, 0) -> diagonal self-loop -> skip
   (0, 1) -> value == 1 -> find(0)=0, find(1)=1 -> 0 != 1 -> parent[1] = 0, groups = 2
             parent = [0, 0, 2]
   (1, 0) -> [if scanning lower triangle] value == 1 -> find(1)=0 == find(0)=0 -> cycle guard returns!
   Result:  distinct_groups == 2  ({0, 1} and {2})
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

Your accepted **0ms LeetCode solution** uses lean Path-Compression helpers tuned for $N \le 200$ (followed by the optional `.skip(node + 1)` & slice polish from our post-audit):

```rust
pub fn find(x: usize, parent: &mut [usize]) -> usize {
    if parent[x] == x {
        return x;
    }
    let boss_of_x = find(parent[x], parent); // Climb to root, flatten on unwind
    parent[x] = boss_of_x;                   // Path compression
    boss_of_x
}

pub fn union(u: usize, v: usize, parent: &mut [usize], counts: &mut i32) {
    let boss_of_u = find(u, parent);
    let boss_of_v = find(v, parent);
    if boss_of_u == boss_of_v {
        return; // Cycle / mirror edge guard: never double-decrement count
    }
    parent[boss_of_v] = boss_of_u;
    *counts -= 1;
}

// Inside Solution::find_circle_num:
for (node, row) in is_connected.iter().enumerate() {
    for (nbr, &connected) in row.iter().enumerate().skip(node + 1) {
        if connected == 1 {
            union(node, nbr, &mut parent, &mut distinct_groups);
        }
    }
}
```

- **Mantra — `"Grid map = r * cols + c; City matrix = N nodes, scan j > i"`:** An adjacency matrix already indexes nodes `0..N` directly.
- **Mantra — `"Mutate on slice &mut [usize]"`:** Prefer `&mut [usize]` over `&mut Vec<usize>` when resizing is never needed (`Vec` coerces automatically via `DerefMut`).
- **Mantra — `"Rank omission tradeoff"`:** Skipping `rank` is pragmatically clean when $N \le 200$ (`O(N log N)` worst-case without rank), while $N \ge 10^4$ should re-enable `Union by Rank` + iterative `find`.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

1. **Q: Why use Union-Find here instead of Graph BFS/DFS?**
   - *Answer:* BFS/DFS **can** also solve LC #547 in $O(N^2)$ time / $O(N)$ space (loop `0..n`, launch DFS/BFS on unvisited cities). Union-Find fits cleanly here because the matrix feeds direct pairwise connections `(u, v)` with no neighbor-list reconstruction, requires zero traversal queue/stack, updates incrementally in $O(\alpha(N))$ if edges stream dynamically, and exposes `count()` directly as the answer.
2. **Q: Why is `is_connected` NOT treated like a 2D map (`Number of Islands` `#200`)?**
   - *Answer:* In LC #200, each cell `(r, c)` is a distinct piece of land (`R * C` nodes) connected to 4 compass neighbors. In LC #547, both row `i` and column `j` label **cities** (`N` total nodes), and `1` at `[i][j]` means a direct highway between City `i` and City `j`—even if `i = 0` and `j = 5` are far apart in the table!
3. **Q: What does "upper triangle" mean visually, and how does `.skip(node + 1)` help?**
   - *Answer:* Cutting the square table along its `\` diagonal (`i == j`) leaves a top-right staircase of counts `3 -> 2 -> 1 -> 0` (for $N = 4$). Skipping `node + 1` columns on each row jumps over both the diagonal self-loop AND all previously checked bottom-left mirror cells without changing correctness.
4. **Q: Is omitting `rank` safe here?**
   - *Answer:* Yes for LC #547's tight constraint ($1 \le N \le 200$, verified at `0ms` on LeetCode and `464 µs` on `TC-06`), because Path Compression keeps 200-node trees tiny. For $N \ge 10^4$ (like `#1319` or `#1584` MST), restore `rank` + iterative `find`.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls

| What Was Tried / Assumed | Why It Failed / Suboptimal Outcome | The Invariant Fix |
|---|---|---|
| Treating `n x n` input like a 2D land grid (`4-dir` DFS) | Wrong graph topology — fails completely on non-adjacent edges like `(0, 4)` in `TC-05` | Distinguish **Grid Map** ($R \times C$ cells) from **Adjacency Matrix** ($N$ city IDs) |
| Skipping only `i == j` (`continue`) instead of `j <= i` | Correctly passes via `boss_of_u == boss_of_v` cycle guard, but inspects every road twice (`(u, v)` and `(v, u)`) | Use `.enumerate().skip(node + 1)` to visit only strict upper-triangle pairs `j > i` |

### Part B — Rust Ergonomic & Compiler Pitfalls

| Rust Friction Observed | Why It Cluttered the Code | The 10-Second Rust Mantra Fix |
|---|---|---|
| Passing `node as i32` into `fn union(u: i32, v: i32, ...)` then casting `u as usize` | 4 redundant integer casts per union call | Keep internal graph IDs natively `usize`; cast to `i32` only at the final return boundary |
| Tuple-access `.0` / `*connection_nodes.1` inside nested `enumerate()` | Harder to scan (`connection_nodes.0`, `*connection_nodes.1`) | Destructure immediately: `for (nbr, &connected) in row.iter().enumerate().skip(node + 1)` |

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

- **Time Complexity:** $\mathcal{O}(N^2 \cdot \alpha(N))$ with Rank + Path Compression (or $\mathcal{O}(N^2 \log N)$ worst-case with Path Compression only), well inside $N \le 200$.
- **Space Complexity:** $\mathcal{O}(N)$ auxiliary space (`parent: Vec<usize>` = `1.6 KB` at $N = 200$) — zero `Vec<Vec<usize>>` adjacency list allocation.
- **CPython vs. Rust Reality:** In CPython, `parent = list(range(n))` stores `n` boxed `PyLongObject` pointers (`28+` bytes per object + `8`-byte pointer slot); in Rust, `Vec<usize>` packs contiguous machine words inline on the heap for cache-hot `0ms` execution.
- **Verified Local Benchmark Suite (`cargo run --bin 02_lc547_number_of_provinces` — 6/6 Passed, 0 Clippy Warnings):**
  - `TC-01` (LC Ex 1, $N=3$): **10 µs** · `TC-02` (All isolated, $N=3$): **1 µs** · `TC-03` (Min $N=1$): **1 µs**
  - `TC-04` (4-city ring cycle guard): **2 µs** · `TC-05` (Interleaved clusters $N=6$): **2 µs** · `TC-06` ($N=200$ 4-ring stress): **464 µs**
  - **LeetCode Submission:** Accepted at **0ms runtime**.

---

## 🔗 9. Related Variations & Next Frontier Links

- **Previous Note:** [`01_scratch_dsu_rank_compression.md`](01_scratch_dsu_rank_compression.md) — Scratch `UnionFind` (`parent`, `rank`, `count`) Foundation Lab
- **Domain Cheat Sheet:** [`cheat_sheet.md`](cheat_sheet.md) · **Domain Index:** [`README.md`](README.md)
- **Next Unweighted DSU Practice (Optional):** LC `#684` Redundant Connection (`union(u, v) == false` live cycle pruning)
- **Next Topic 07 Engine (Chapter 4B):** [Domain 3: Shortest Path — Dijkstra (`BinaryHeap<Reverse>`)](../shortest_path/cheat_sheet.md) (`LC #743 Network Delay Time`)
