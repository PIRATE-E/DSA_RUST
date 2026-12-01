# 🎯 Undirected Cycle Detection in Edge Streams — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LC #684 Redundant Connection](../../code/union_find/03_lc684_redundant_connection.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md)  
> **30-Second Takeaway:** On an undirected graph of `n` nodes labeled `1..=n` with `n` edges (tree + 1 extra loop-closing edge), initialize `parent` and `rank` with `n + 1` slots (`(0..=n).collect()`), stream `for bucket in edges`, and move-return the first `bucket` where `union(u, v)` returns `false` (followed by `vec![]` to satisfy `rustc`'s exhaustive return check).

---

## 📺 1. Recommended Learning Video & Reference Sources

1. **NeetCode — Redundant Connection (LC #684):** Clear side-by-side comparison showing why Union-Find drops $O(N^2)$ repeated DFS cycle checks down to a single $O(N \cdot \alpha(N))$ linear scan.
2. **Rust Reference — Never Type (`!`) vs Fallback Value:** [doc.rust-lang.org/std/primitive.never.html](https://doc.rust-lang.org/std/primitive.never.html) — Understanding why a `for` loop evaluates to `()` and requires `vec![]` or `unreachable!()` afterward.
3. **Previous Variation Notes:** [`01_scratch_dsu_rank_compression.md`](01_scratch_dsu_rank_compression.md) · [`02_provinces_matrix_dsu.md`](02_provinces_matrix_dsu.md)

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

- **Production Systems Hook:** Spanning Tree Protocol (STP) in Ethernet switches & distributed cluster overlay links — as switch links come online one by one, any new cable linking two switches that *already* share an active broadcast group creates a lethal packet-storm loop and must immediately be blocked (`union(u, v) == false`).
- **Physical Metaphor — Workers Laying Roads One-by-One:** Picture `n` towns starting completely isolated, and construction crews building roads in exact list order (`edges[0], edges[1], ...`). As long as a new road connects two separate territories, the map stays loop-free. The **instant** a crew builds a road between two towns that can *already* drive to each other, **that exact road snaps the closed loop shut**.

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Invariant / Phase | Exact Mathematical Condition | Boundary & Cycle Behavior |
|---|---|---|
| **Tree + 1 Edge Law** | Connected tree on `n` nodes has strictly `n - 1` edges; `edges.len() == n` | Guarantees **exact 1 redundant cycle** edge somewhere in the stream |
| **1-Indexed Domain** | Node IDs lie in `1..=n` (`1 <= ai < bi <= edges.len()`) | Allocate `n + 1` slots (`(0..=n).collect()`); index `0` sits unused |
| **First-Closer = Last-Edge Law** | Walking left-to-right, the **first** `(u, v)` with `find(u) == find(v)` | All earlier edges of that cycle are already present, so this MUST be the cycle edge occurring **last** in input |
| **Rank Safety (`N <= 1000`)** | Tie-only `rank[boss_of_x] += 1` + Path Compression `parent[x] = boss_of_x` | Prevents `O(N)` skewed chains on 1,000-node paths (`137 µs` on `TC-06`) |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Binding | Ownership / Borrow Type | Guard / Mutation Scope | Why This Layout Works |
|---|---|---|---|
| `edges` / `bucket` | `Vec<Vec<i32>>` consumed by `for bucket in edges` | Owned `bucket: Vec<i32>` moved straight into `return bucket;` | **Zero `.clone()` heap allocation** when returning the cycle-closing edge! |
| `parent` | `Vec<usize>` (`len = n + 1`) | Sequential `&mut` borrows in `find(u, ...)` then `find(v, ...)` | Avoids `E0499` double `&mut` borrow and avoids `- 1` index math |
| `rank` | `Vec<usize>` (`len = n + 1`) | Mutated only on `rank[boss_of_x] == rank[boss_of_y]` ties | Keeps max recursion depth of `find` bounded to $\le \log_2(1000) < 11$ |
| `vec![]` fallback | `Vec<i32>` (0-byte heap alloc) | Placed after `for` loop (`L481`) | Satisfies `rustc` exhaustive return proof without allocating heap memory |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: LC Example 2 (`[[1,2], [2,3], [3,4], [1,4], [1,5]]`) — First False Return Wins

Initial: parent = [_, 1, 2, 3, 4, 5],  rank = [_, 0, 0, 0, 0, 0]   (index 0 unused!)

  Step 1: [1, 2] -> find(1)=1 != find(2)=2 -> parent[2]=1, rank[1]=1   ──► true  (1──2)
  Step 2: [2, 3] -> find(2)=1 != find(3)=3 -> parent[3]=1              ──► true  (1──2──3)
  Step 3: [3, 4] -> find(3)=1 != find(4)=4 -> parent[4]=1              ──► true  (1──2──3──4)

  Step 4: [1, 4] -> find(1)=1 == find(4)=1  🚨 CYCLE CLOSED!
                    Loop {1, 2, 3, 4} already exists; [1, 4] is the LAST
                    edge of that cycle in input! Move-return `bucket` = [1, 4]!

  (Step 5: [1, 5] is NEVER reached — and is just a tree branch off 1, not part of any cycle!)
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
pub fn find(x: usize, parent: &mut [usize]) -> usize {
    if parent[x] == x {
        return x;
    }
    let boss_of_x = find(parent[x], parent);
    parent[x] = boss_of_x; // Path compression
    boss_of_x
}

pub fn union(u: usize, v: usize, parent: &mut [usize], rank: &mut [usize]) -> bool {
    let boss_of_x = find(u, parent);
    let boss_of_y = find(v, parent);
    if boss_of_x == boss_of_y {
        return false; // Same root => cycle detected!
    }
    if rank[boss_of_x] > rank[boss_of_y] {
        parent[boss_of_y] = boss_of_x;
    } else if rank[boss_of_y] > rank[boss_of_x] {
        parent[boss_of_x] = boss_of_y;
    } else {
        parent[boss_of_y] = boss_of_x;
        rank[boss_of_x] += 1;
    }
    true
}

// Inside Solution::find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32>:
//   let mut parent: Vec<usize> = (0..=edges.len()).collect();
//   let mut rank = vec![0usize; edges.len() + 1];
//   for bucket in edges {
//       if !union(bucket[0] as usize, bucket[1] as usize, &mut parent, &mut rank) {
//           return bucket; // Zero-copy move!
//       }
//   }
//   vec![] // Exhaustive return proof for rustc (0 heap allocation)
```

- **Mantra — `"1..=n nodes => n + 1 capacity"`:** `(0..=edges.len()).collect()` keeps labels `1..=n` literal with zero `- 1` index drift.
- **Mantra — `"Return the moved bucket, satisfy rustc with vec![]"`:** Moving `bucket` out of `for bucket in edges` avoids `.clone()`, while trailing `vec![]` resolves `error[E0308]` cleanly at zero runtime cost.
- **Mantra — `"Slices &mut [usize] beat &mut Vec<usize>"`:** Avoids `clippy::ptr_arg` and accepts both `&mut Vec<usize>` and arbitrary mutable slices.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

1. **Q: Why use DSU here instead of Graph BFS/DFS?**
   - *Answer:* With BFS/DFS, testing each incoming edge `[u, v]` dynamically requires walking the growing adjacency list from `u` to see if `v` is already reachable ($O(N^2)$ overall). DSU maintains dynamic connectivity incrementally in $O(\alpha(N))$ per edge with zero adjacency list and zero queue/stack — `union(u, v) -> bool` *is* the cycle detector!
2. **Q: Why isn't `count` needed here like on `#547`?**
   - *Answer:* On `#547`, the question asks *"how many disjoint groups remain?"* (output = `uf.count()`). On `#684`, the question asks *"which single edge first connects two already-united nodes?"* — the boolean return of `union(u, v)` answers that directly.
3. **Q: Why did `rustc` refuse to compile (`error[E0308]: expected Vec<i32>, found ()`), and what should I return if no cycles exist?**
   - *Answer:* Even though LeetCode guarantees a cycle exists in `n` edges over `n` nodes, `rustc` proves return types syntactically rather than by graph math. Since a `for` loop evaluates to `()`, falling off the loop fails type-checking. Return `vec![]` (0 heap allocation, safe defensive LeetCode fallback) or `unreachable!("...")` (`!` never type).

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls

| What Was Tried / Assumed | Why It Could Fail Without Guarding | The Invariant Fix |
|---|---|---|
| Initializing `(0..edges.len()).collect()` out of `#547` habit | Would panic (`index out of bounds`) on node `n` since nodes are `1..=n` | Caught immediately with `(0..=edges.len()).collect()` and `vec![0usize; n + 1]` |
| Thinking `[1, 5]` (last edge in `edges` in Ex 2) might be returned | `[1, 5]` is a tail branch, NOT part of the cycle `{1, 2, 3, 4}`! | Return on the **first** `union(u, v) == false`, not the final loop item |

### Part B — Rust Ergonomic & Compiler Pitfalls

| Exact `rustc` / `clippy` Diagnostic | Why the Compiler Complained | The 10-Second Rust Mantra Fix |
|---|---|---|
| `error[E0308]: expected struct Vec<i32>, found ()` on `for bucket in edges { ... }` | `for` loops evaluate to `()`; `rustc` demands an explicit return path after the loop | Place `vec![]` (zero heap alloc) or `unreachable!()` right after the `for` loop |
| `clippy::ptr_arg`: `writing &mut Vec<usize> instead of &mut [_]` on `rank` | Helpers never resize `parent` or `rank` | Accept `&mut [usize]` in helper signatures instead of `&mut Vec<usize>` |

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

- **Time Complexity:** $\mathcal{O}(N \cdot \alpha(N)) \approx \mathcal{O}(N)$ single left-to-right scan (vs. $\mathcal{O}(N^2)$ naive incremental DFS reachability).
- **Space Complexity:** $\mathcal{O}(N)$ for flat `parent` and `rank` buffers (`8N * 2` bytes; no `Vec<Vec<usize>>` adjacency list).
- **Verified Local Benchmark Suite (`cargo run --bin 03_lc684_redundant_connection` — 6/6 Passed):**
  - `TC-01` (LC Ex 1 triangle): **10 µs** · `TC-02` (LC Ex 2 `[1,4]` before `[1,5]`): **2 µs** · `TC-03` (Reordered min $N=3$): **2 µs**
  - `TC-04` (Two disjoint chains merging): **2 µs** · `TC-05` (Middle cycle + tail): **2 µs** · `TC-06` ($N=1000$ chain + `[1,1000]` closer): **137 µs**
  - **LeetCode Submission:** Accepted!

---

## 🔗 9. Related Variations & Next Frontier Links

- **Previous Note:** [`02_provinces_matrix_dsu.md`](02_provinces_matrix_dsu.md) — LC `#547` Matrix Component Counting (`count()`)
- **Domain Cheat Sheet:** [`cheat_sheet.md`](cheat_sheet.md) · **Domain Index:** [`README.md`](README.md)
- **Next Topic 07 Engine (Chapter 4B — Weighted Graphs):** [Domain 3: Shortest Path — Dijkstra (`BinaryHeap<Reverse>`)](../shortest_path/cheat_sheet.md) (`LC #743 Network Delay Time`)
- **Chapter 4C Boss (Fuses DSU + Weighted Edges!):** [Domain 5: MST — Kruskal's & Prim's](../mst_advanced/cheat_sheet.md) (`LC #1584 Min Cost to Connect All Points`)
