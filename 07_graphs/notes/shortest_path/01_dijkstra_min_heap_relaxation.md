# 🎯 Single-Source Shortest Path (Dijkstra) — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LC #743 Network Delay Time](../../code/shortest_path/01_lc743_network_delay_time.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md)  
> **30-Second Takeaway:** On a directed graph with non-negative edge weights (`w >= 0`), replace BFS's FIFO `VecDeque` + `visited[bool]` with `BinaryHeap<Reverse<(cost, node)>>` + `dist: Vec<i32>` initialized to `i32::MAX`, guard stale heap entries with `if curr_time > dist[u] { continue; }`, and take `max` across `dist[1..]` (`1..=n`).

---

## 📺 1. Recommended Learning Video & Reference Sources

1. **NeetCode — Network Delay Time (LC #743):** Step-by-step trace showing why directed broadcast delay equals the **maximum** shortest arrival time across all `n` nodes.
2. **William Fiset — Dijkstra's Shortest Path Algorithm:** Visual proof of greedy node settlement on non-negative weights and lazy deletion with priority queues.
3. **Rust `std::cmp::Reverse` & `BinaryHeap` Docs:** [doc.rust-lang.org/std/cmp/struct.Reverse.html](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) — Zero-cost ordering inversion leveraging lexicographical tuple comparison (`cost` first, `node` second).

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

- **Production Systems Hook:** Multi-region microservice gossip / CDN config propagation and GPS routing — when Server `k` pushes a config update across directed one-way network links with latency `w` ms, packets race down all paths concurrently; global convergence completes at the **slowest reachable server (`max`)**, or fails (`-1`) if any server is partitioned.
- **Physical Metaphor — Expanding Oil Slick:** Imagine pouring oil at intersection `k`. Thick or long roads take more minutes to cross than short fast roads. Unlike BFS (which only counts how many traffic lights you pass), the oil reaches nodes in exact chronological arrival order — the first moment oil touches node `u` when popped from the Min-Heap is permanently the fastest possible route to `u`.

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Invariant / Phase | Exact Mathematical Condition | Boundary & Cycle Behavior |
|---|---|---|
| **Directed Weighted Edges** | `adj[u].push((v, w))` (`u -> v` ONLY) | Never mirror into `adj[v]` (`TC-03` dead-end returns `-1`) |
| **Non-Negative Weight Law** | `0 <= w <= 100` (all `w >= 0`) | Strictly `<` relaxation (`curr + w < dist[v]`) handles `w == 0` & directed cycles (`TC-06`) without infinite looping |
| **Greedy Pop Settlement** | When `(cost, u)` pops with `cost == dist[u]`, `dist[u]` is optimal forever | Lazy deletion guard `if cost > dist[u] { continue; }` throws away stale higher-cost heap duplicates |
| **Broadcast Finish Time** | `max(dist[1..=n])`, or `-1` if any `dist[i] == i32::MAX` (`i in 1..=n`) | `n = 1`, empty `times` $\implies$ `dist[k] = 0` $\implies$ returns `0` (`TC-04`) |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Binding | Ownership / Borrow Type | Guard / Mutation Scope | Why This Layout Works |
|---|---|---|---|
| `adj_vec` | `Vec<Vec<(usize, i32)>>` (len `n + 1`) | Built once from `&times`, read immutably (`&adj_vec[u]`) in loop | Flat contiguous index arena — zero `Rc<RefCell<Node>>` pointers |
| `score_dist` | `Vec<i32>` (len `n + 1`, `score_dist[0]` unused!) | Mutated inside `if next < score_dist[v]`; sliced `&score_dist[1..]` at end | Replaces `bool` visited set so cheaper detours can lower `score_dist[v]` before settlement |
| `scheduler_min_heap` | `BinaryHeap<Reverse<(i32, usize)>>` | Local priority frontier; stores `cost` first for lexicographical ordering | Reuses Topic 06 Min-Heap inversion idiom without custom `Ord` structs |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Why Unweighted BFS Breaks vs. How Dijkstra + Lazy Guard Solves TC-05

Network (`n = 4`, `k = 1`):   1 ──(1)──► 2 ──(2)──► 3 ──(1)──► 4
                              └──────────(10)─────► 3

1. BFS FAILS: Stamping `visited[3] = true` on push sees 1->3 (1 hop, cost 10) first
   and blocks 1->2->3 (cost 3)!

2. DIJKSTRA + LAZY GUARD SUCCEEDS:
   Init: score_dist = [UNUSED(INF), 1:0, 2:INF, 3:INF, 4:INF]
         pq         = [Reverse((0, 1))]

   Pop (0, 1): 0 <= dist[1] ✅
     • 1->2 (w=1): 1 < INF   ─► dist[2]=1,  push (1, 2)
     • 1->3 (w=10): 10 < INF ─► dist[3]=10, push (10, 3)

   Pop (1, 2): 1 <= dist[2] ✅  (pops BEFORE (10, 3)!)
     • 2->3 (w=2): 3 < dist[3] (10) ─► RELAX! dist[3]=3, push (3, 3)
                                       (old (10, 3) sits harmlessly in heap)

   Pop (3, 3): 3 <= dist[3] ✅  ──► 3->4 (w=1): dist[4]=4, push (4, 4)
   Pop (4, 4): dist[4]=4 settled!
   Pop (10, 3): 10 > dist[3] (3) ──► CONTINUE! (Stale receipt discarded!)

   Slice `score_dist.iter().skip(1)` = [0, 1, 3, 4] ─► max = 4 ✅
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
use std::{cmp::Reverse, collections::BinaryHeap};

pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
    let n_usize = n as usize;
    let mut adj = vec![Vec::<(usize, i32)>::new(); n_usize + 1];
    for edge in &times {
        adj[edge[0] as usize].push((edge[1] as usize, edge[2])); // Directed 1-way!
    }

    let mut dist = vec![i32::MAX; n_usize + 1];
    dist[k as usize] = 0;

    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0, k as usize))); // Cost FIRST!

    while let Some(Reverse((curr_time, u))) = pq.pop() {
        if curr_time > dist[u] {
            continue; // Stale receipt lazy deletion guard
        }
        for &(v, w) in &adj[u] {
            let next_time = curr_time + w;
            if next_time < dist[v] {
                dist[v] = next_time;
                pq.push(Reverse((next_time, v)));
            }
        }
    }

    let max_delay = *dist[1..].iter().max().unwrap(); // MUST skip dist[0]!
    if max_delay == i32::MAX { -1 } else { max_delay }
}
```

- **Mantra — `"Cost FIRST in Reverse<(cost, node)>"`:** Rust compares tuple elements left-to-right; `(node, cost)` orders by node ID instead of cheapest path!
- **Mantra — `"Never lock on push — relax on dist[], discard stale on pop"`:** Replacing `visited[bool]` with `dist[i32]` lets cheaper detours update the ledger before settlement.
- **Mantra — `"Skip dist[0] on 1-indexed arrays"`:** `*score_dist.iter().skip(1).max().unwrap()` (or `&dist[1..]`) prevents unused `dist[0] = i32::MAX` from falsely triggering `-1`.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

1. **Q: Are "Weighted Graph" and "Dijkstra" the same thing, and is Dijkstra just BFS with cost added?**
   - *Answer:* Weighted Graph is the **map/data** (edges carry numeric costs), while Dijkstra is the **engine** (specifically for weights $w \ge 0$). Plain `VecDeque` BFS cannot simply add edge costs because fewer hops no longer implies lower total cost; Dijkstra swaps `VecDeque` for a **Min-Heap** and replaces `visited[bool]` with `dist[]`. All 3 graph shapes (explicit `adj`, implicit 2D weighted grids, and state-space tuples) carry straight over from Part I.
2. **Q: Does Dijkstra run in the same $O(V + E)$ time and $O(V)$ space as BFS?**
   - *Answer:* No! Switching from $O(1)$ `VecDeque` ring operations to `BinaryHeap` sift-up/sift-down adds a $\log$ factor $\implies$ **$O((V + E) \log V)$ time**. Moreover, because Rust's `BinaryHeap` lacks in-place `decrease_key`, multiple relaxations of a node leave duplicate stale tuples in the heap until popped, bumping worst-case heap space from BFS's $O(V)$ to **$O(V + E)$**.
3. **Q: Why can `w = 0` edges and directed cycles exist without infinite loops?**
   - *Answer:* Because relaxation requires strictly `<` (`next_time < dist[v]`). Walking a `0`-weight edge back to an already-settled node satisfies `0 < 0` (`false`), so nothing is pushed and cycles terminate cleanly.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls

| What Was Guarded / Trap Spotlight | Why It Breaks Dijkstra | The Invariant Fix |
|---|---|---|
| Marking `visited[v] = true` on `push` (BFS reflex) | Locks out cheaper detours discovered later (`TC-05`: `1->2->3 = 3` beaten by `1->3 = 10`) | Use `dist: Vec<i32>` (`i32::MAX`) + strict `if next < dist[v]` relaxation |
| Running `.iter().max()` on `dist[0..=n]` without `.skip(1)` | Unused `dist[0]` stays `i32::MAX`, returning `-1` on every test | Explicitly slice `&dist[1..]` / `.iter().skip(1)` before taking `.max()` |
| Pushing two-way `adj[v].push((u, w))` on directed inputs | Breaks reachability asymmetry (`TC-03` returns `1` instead of `-1`) | Read constraints carefully: `times[i] = [u, v, w]` is 1-way `u -> v` only |

### Part B — Rust Ergonomic & Compiler Pitfalls

| Code Pattern / Friction Observed | Why a Reviewer Flags It | The 10-Second Rust Mantra Fix |
|---|---|---|
| `(1..=n as usize + 1).map(\|_\| i32::MAX).collect()` | Coincidentally produces length `n + 1`, but looks confusing next to `1..=n` bounds | Use direct slice fill: `vec![i32::MAX; n as usize + 1]` |
| `while !pq.is_empty() { let x = pq.pop().unwrap().0; ... }` + `.0`/`.1` | Unnecessary `.unwrap()` + repeated `cheapest_u.0 + neib_v.1` + tuple-field noise | Destructure with `while let Some(Reverse((curr, u))) = pq.pop()` and `for &(v, w) in &adj[u]` |
| `let mut time_taken = -1;` overwritten later + `use` import outside Section 3 | May warn `unused_assignments` on LeetCode; forgetting top-level `use std::{cmp::Reverse, collections::BinaryHeap};` fails LC compile | Bind `let time_taken = ...` directly and include `use std::{cmp::Reverse, collections::BinaryHeap};` when submitting |

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

- **Time Complexity:** $\mathcal{O}((V + E) \log V)$ (every edge relaxes at most once into the heap; $\log(E) = \mathcal{O}(\log V)$).
- **Space Complexity:** $\mathcal{O}(V + E)$ for the weighted adjacency arena (`Vec<Vec<(usize, i32)>>`) and lazy-deletion `BinaryHeap`, plus $\mathcal{O}(V)$ for `dist`.
- **CPython vs. Rust Reality:** In CPython, `adj[u]` stores lists of heap-allocated `(int, int)` tuples of boxed `PyLongObject` pointers; in Rust, `(usize, i32)` is packed inline inside `adj[u]`'s contiguous `Vec` buffer (`16` bytes/edge with zero per-edge heap allocations or refcounts!).
- **Verified Local Benchmark Suite (`cargo run --bin 01_lc743_network_delay_time` — 7/7 Passed, 0 Clippy Warnings):**
  - `TC-01` (LC Ex 1): **5 µs** · `TC-02` (LC Ex 2): **2 µs** · `TC-03` (Unreachable `-1`): **2 µs** · `TC-04` (`n=1` min): **1 µs**
  - `TC-05` (Detour & stale guard): **3 µs** · `TC-06` (`w=0` + cycle): **3 µs** · `TC-07` (`N=100` ~390 edges stress): **115 µs**
  - **LeetCode Submission:** Accepted!

---

## 🔗 9. Related Variations & Next Frontier Links

- **Domain Cheat Sheet:** [`cheat_sheet.md`](cheat_sheet.md) · **Domain Index:** [`README.md`](README.md)
- **Sibling Weighted Variations (Domain 3 Optional Reps):**
  - **2D Implicit Weighted Grid Dijkstra:** LC `#1631` Path With Minimum Effort (`abs(height_diff)` step cost)
  - **0-1 Binary-Weight Deque (`O(V+E)`):** LC `#1368` Minimum Cost to Make at Least One Valid Path
  - **Bounded Stops / Negative Weights (`Bellman-Ford`):** LC `#787` Cheapest Flights Within K Stops
- **Chapter 4C Capstone Boss (Fuses DSU + Weighted Edges!):** [Domain 5: MST — Kruskal's & Prim's](../mst_advanced/cheat_sheet.md) (`LC #1584 Min Cost to Connect All Points`)
