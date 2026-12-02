# 🎯 Stop-Bounded Shortest Path (K-Stops Dijkstra vs. Bellman-Ford) — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LC #787 Cheapest Flights Within K Stops](../../code/shortest_path/02_lc787_cheapest_flights_within_k_stops.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md)  
> **30-Second Takeaway:** On `#787`, **Price** and **Stops** are competing currencies (`k` intermediate stops = `k + 1` edges). Plain 1D `dist[node]` Dijkstra breaks (`TC-04`); solving it with **Stops-Pruned Cost-First Dijkstra (`BinaryHeap<Reverse<(cost, edges, node)>>` + `min_edges[node]`)** keeps minimum cost on top while only pruning arrivals that are both pricier AND use $\ge$ edges, whereas **Snapshotted Bellman-Ford** runs `0..=k` frozen `prev_dist -> next_dist` rounds with zero adjacency list!

---

## 📺 1. Recommended Learning Video & Reference Sources

1. **NeetCode — Cheapest Flights Within K Stops (LC #787):** Contrasts `k + 1`-pass Bellman-Ford (`prev` snapshot discipline) against BFS-by-stops and Dijkstra edge-pruning.
2. **Rust `std::collections::BinaryHeap` & Tuple Ordering:** [doc.rust-lang.org/std/collections/struct.BinaryHeap.html](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) — Ordering 3-element tuples `Reverse<(cost, edges_used, node)>`.
3. **Previous Domain 3 Note:** [`01_dijkstra_min_heap_relaxation.md`](01_dijkstra_min_heap_relaxation.md) — Core 1D Dijkstra (`LC #743`) contrast baseline.

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

- **Production Systems Hook:** Multi-hop network QoS & airline fare routing — packets/itineraries must minimize latency or ticket cost subject to a hard TTL / max-hop SLA (`<= k + 1` hops). A slightly cheaper path with too many relays expires its TTL mid-flight and must NOT block a slightly costlier path with fewer hops used.
- **Physical Metaphor — Two-Currency Layover Voucher:** Suppose you carry **both** Money (`$`) AND a **Max-2-Layover Voucher** (`k = 2`). Arriving at hub City `1` for `$4` after burning `1` layover (`0->3->1`) does NOT strictly dominate arriving at City `1` for `$5` with `0` layovers (`0->1`), because that extra layover saved can unlock the final leg to City `2`!

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix (Your Winning Stops-Pruned Dijkstra)

| Invariant / Phase | Exact Mathematical Condition | Why It Is Airtight on `#787` |
|---|---|---|
| **0-Indexed Cities & Stop Bound** | Cities `0..n`; `k` stops $\implies$ max `k + 1` edges | Start at `src` with `edges_used = 0`; each flight adds `+1` edge |
| **Dominance Pruning Law** | Heap pops in ascending `cost`; keep `min_edges[u]`. Prune iff `edges >= min_edges[u]` | Since earlier pop of `u` already had `cost_1 <= cost_2`, any later arrival with `edges_2 >= edges_1` is strictly worse in BOTH currencies! Conversely, `edges_2 < edges_1` survives (`TC-04`)! |
| **Safe `dst` Early Exit Ordering** | Check `if u == dst { return cost; }` **BEFORE** `if edges > k { continue; }` | Only parents with `edges <= k` expand neighbors, so `dst` can ONLY ever be pushed with `edges <= k + 1`! First pop of `dst` is valid AND optimal! |
| **Alternative: Bellman-Ford Snapshot** | Loop `0..=k`: read `prev[u]` (`!= i32::MAX`), write `next[v]` | Blocks single-round multi-stop cascading (`TC-05`) and overflow panics |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Binding | Ownership / Borrow Type | Guard / Mutation Scope | Why This Layout Works |
|---|---|---|---|
| `adj_vec` | `Vec<Vec<(usize, i32)>>` (len `n`) | Built once from `&flights`, borrowed `&adj_vec[u]` | Exact `n` size (`0..n`); 1-way directed weighted flights |
| `cheap_flight_min_heap` | `BinaryHeap<Reverse<(i32, usize, usize)>>` | Local priority frontier `(cost, edges_used, node)` | Pops lowest `cost` first; `usize` holds non-negative `edges_used` |
| `score_stop_min_count_tracker` | `Vec<usize>` (len `n`, init `usize::MAX`) | Updated monotonically downward ONLY when `edges < tracker[u]` | Guarantees at most `k + 1` pops per city even in dense cyclic graphs (`TC-01`, `TC-07`) |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: How Stops-Pruned Dijkstra Defeats TC-04 (`0 -> 2`, `k = 2`, `<= 3` edges)

Network:
  [0] ──($5)──────────────► [1] ──($1)──► [4] ──($1)──► [2 🎯]   (2 stops, $7 ✅)
   │                         ▲             ▲
   └──($2)──► [3] ──($2)─────┘             └── (0->3->1->4->2 = 3 stops > k=2 ❌)

Heap Pops (`Reverse<(cost, edges_used, u)>`) & `tracker` (initialized `[MAX; 5]`):
  Pop (0, 0, 0):  tracker[0] = 0 -> push (5, 1, 1), (2, 1, 3)
  Pop (2, 1, 3):  tracker[3] = 1 -> push (4, 2, 1)
  Pop (4, 2, 1):  tracker[1] = 2 -> push (5, 3, 4), (9, 3, 2 🎯)
  Pop (5, 1, 1):  CRITICAL CHECK! `1 < tracker[1] (2)` is TRUE! 🏆
                  Even though $5 > $4, it used FEWER edges (1 < 2)!
                  Updates tracker[1] = 1 -> pushes (6, 2, 4)!
  Pop (5, 3, 4):  `3 > k (2)` -> `continue!` (3 edges at non-dst `4` cannot fly further!) ❌
  Pop (6, 2, 4):  `2 <= k` & `2 < tracker[4] (MAX)` -> tracker[4] = 2 -> pushes (7, 3, 2 🎯)!
  Pop (7, 3, 2 🎯): `u == dst` FIRST! Returns 7 BEFORE checking `3 > 2`! 🏆 (Beats (9, 3, 2)!)
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

Your accepted LeetCode solution (annotated cleanly with pattern-matched tuple destructuring for readability):

```rust
use std::{cmp::Reverse, collections::BinaryHeap};

pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
    let n_usize = n as usize;
    let mut adj = vec![Vec::<(usize, i32)>::new(); n_usize];
    for f in &flights {
        adj[f[0] as usize].push((f[1] as usize, f[2]));
    }

    let mut pq: BinaryHeap<Reverse<(i32, usize, usize)>> = BinaryHeap::new();
    let mut min_edges = vec![usize::MAX; n_usize];
    pq.push(Reverse((0, 0, src as usize)));

    while let Some(Reverse((cost, edges_used, u))) = pq.pop() {
        if u == dst as usize {
            return cost; // Guaranteed edges_used <= k + 1 because parents had edges <= k!
        }
        if edges_used > k as usize || edges_used >= min_edges[u] {
            continue; // Out of stops OR strictly dominated by cheaper + fewer/equal-edge arrival
        }
        min_edges[u] = edges_used;

        for &(v, price) in &adj[u] {
            if edges_used + 1 < min_edges[v] {
                pq.push(Reverse((cost + price, edges_used + 1, v)));
            }
        }
    }
    -1
}
```

- **Mantra — `"Dominate only on (cost, edges), never cost alone"`:** When `pq` orders by `cost` first, tracking `min_edges[u]` replaces `#743`'s 1D `dist[u]` so fewer-stop detours still pass!
- **Mantra — `"Check dst BEFORE edges > k"`:** Because non-`dst` parents stop expanding once `edges > k`, `dst` arrives cleanly up to `k + 1` edges (`k` intermediate stops).
- **Mantra — `"Bellman-Ford alternative: prev snapshot + != i32::MAX"`:** If solving via `0..=k` edge passes instead of a heap, ALWAYS freeze `let prev = dist.clone();` and skip `prev[u] == i32::MAX` before adding `price`.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

1. **Q: How does the mental model shift from LC `#743` (Network Delay Time) to LC `#787`?**
   - *Answer:* `#743` has **1 budget** (Cost), so `dist[u]` alone can discard any costlier arrival at `u`. `#787` has **2 budgets** (Cost + Max `k` stops = `k + 1` edges). Either track `min_edges[u]` inside Cost-First Dijkstra so fewer-edge arrivals survive, OR run `k + 1` snapshotted Bellman-Ford passes.
2. **Q: Why can `dst` be returned before checking `edges_used > k` when `k = 0` (`TC-03`)?**
   - *Answer:* Because `edges_used` counts **flight legs**, not intermediate stops! On `k = 0`, `src` (`edges = 0 <= 0`) expands its direct flight `src -> dst` (`edges = 1`), then stops expanding any intermediate city (`edges = 1 > 0`). Thus `dst` can never be pushed with `edges > k + 1`.
3. **Q: Why did Bellman-Ford need `prev != i32::MAX` and `clone()`, whereas `#787` Stops-Dijkstra didn't?**
   - *Answer:* Stops-Dijkstra only pushes reachable neighbors from finite-cost popped nodes; Bellman-Ford sweeps ALL flights blindly every wave, including disconnected nodes sitting at `i32::MAX` (`i32::MAX + price` panics in debug Rust!).

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls

| What Could Break / Subtle Risk | Why It Matters | The Invariant Fix |
|---|---|---|
| Swapping the order of `if u == dst` and `if edges > k` | When `dst` arrives on exact `k + 1` edges (`k` intermediate stops, like `k = 0` in `TC-03`), `edges > k` would wrongly skip `dst`! | Keep `if u == dst { return cost; }` **above** `if edges_used > k as usize` (or track `k + 1` explicitly as `max_edges`) |
| Mutating 1 `dist` array in place during Bellman-Ford (`TC-05`) | Cascading updates jump `0->1->2->3` in 1 loop pass | Always clone `prev_dist -> next_dist` per wave when using Bellman-Ford |

### Part B — Rust Ergonomic & Compiler Pitfalls

| Code Pattern Observed | Why a Reviewer Flags It | The 10-Second Rust Mantra Fix |
|---|---|---|
| `let mut cheapest_flight_cost = -1;` (`L454`) never mutated | Emits `unused_mut` warning outside `#![allow(unused)]` (such as LeetCode without lint suppression) | Return `-1` directly at function tail instead of holding an unused `mut` local |
| Tuple indexing (`cheapest_u.0`, `.1`, `.2`) + `use` import outside Section 3 (`L73`) | Harder to tell `edges_used` from `stops`; forgetting top-level `use` fails LeetCode compile | Destructure `while let Some(Reverse((cost, edges, u)))` and copy `use std::{cmp::Reverse, collections::BinaryHeap};` to LeetCode |

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

- **Time Complexity (Stops-Pruned Dijkstra):** $\mathcal{O}((V + E) \cdot K \log(V \cdot K))$ worst-case (each node is expanded at most $K + 1$ times as `min_edges[u]` strictly drops from `k` down toward `0`, and `TC-07` solves $N=100$ in `31 µs`!). *(Snapshotted Bellman-Ford alternative runs in $\mathcal{O}(K \cdot E)$ time, $\mathcal{O}(V)$ space.)*
- **Space Complexity:** $\mathcal{O}(V + E)$ for `adj_vec` + heap (`min_edges` is $\mathcal{O}(V)$).
- **Verified Local Benchmark Suite (`cargo run --bin 02_lc787_cheapest_flights_within_k_stops` — 7/7 Passed, 0 Clippy Warnings):**
  - `TC-01` (LC Ex 1): **22 µs** · `TC-02` (LC Ex 2): **3 µs** · `TC-03` (`k=0` boundary): **3 µs** · `TC-04` (Dijkstra Killer): **4 µs**
  - `TC-05` (Bellman-Ford Cascade Trap): **3 µs** · `TC-06` (Disconnected `-1`): **2 µs** · `TC-07` (`N=100`, `k=5` hub stress): **31 µs**
  - **LeetCode Submission:** Accepted!

---

## 🔗 9. Related Variations & Next Frontier Links

- **Previous Note:** [`01_dijkstra_min_heap_relaxation.md`](01_dijkstra_min_heap_relaxation.md) — LC `#743` Classic 1D Dijkstra
- **Domain Cheat Sheet:** [`cheat_sheet.md`](cheat_sheet.md) · **Domain Index:** [`README.md`](README.md)
- **Sibling Weighted Grid Variant (Optional):** LC `#1631` Path With Minimum Effort (`2D` implicit grid Dijkstra)
- **Next Major Milestone — Engine 4C Final Boss:** [Domain 5: MST — Kruskal's & Prim's](../mst_advanced/cheat_sheet.md) (`LC #1584 Min Cost to Connect All Points`)
