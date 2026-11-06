# 🛣️ Shortest Path Master Cheat Sheet & 30-Second Invariants

> **Primary Objective:** Within 30 seconds of reading a weighted shortest-path prompt, identify whether Dijkstra, 0-1 BFS, or Bellman-Ford applies, set up `BinaryHeap<Reverse<...>>`, and implement edge relaxation without integer overflows or stale-entry thrashing.
> **Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md) · **Domain Index:** [README.md](README.md)

---

## 📺 1. Curated Learning Sources

| Source | Focus | Key Takeaway |
| :--- | :--- | :--- |
| **[William Fiset — Dijkstra's Algorithm](https://www.youtube.com/watch?v=pSqmAO-m7Lk)** | Priority Queue relaxation | Detailed visual on why non-negative weights guarantee greedy settlement. |
| **[NeetCode — Network Delay Time](https://www.youtube.com/watch?v=EaphyqKU4PQ)** | LeetCode Dijkstra pattern | Minimal, clean template using min-heaps and distance arrays. |
| **[Rust Std Docs — `std::cmp::Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)** | Inverting `Ord` | Zero-cost newtype wrapper turning Max-Heap into Min-Heap without custom structs. |

---

## 🧭 2. 30-Second Archetype Decision Tree (Prompt ──► Exact Pattern + Rust Type)

```text
Title: Shortest Path Archetype Decision Tree
========================================================================================
Prompt asks for minimum travel time, lowest toll cost, or shortest weighted path?
│
├─► 1. Are all edge weights strictly EQUAL (e.g., all 1 step)?
│      └── YES ──► Unweighted BFS (`VecDeque<usize>`) from Domain 1 in $O(V + E)$
│
├─► 2. Are all edge weights strictly BINARY (only 0 or 1)?
│      └── YES ──► Archetype 02: 0-1 BFS (`VecDeque<usize>`) in $O(V + E)$
│                  - Weight 0 edge ──► `queue.push_front(neighbor)`
│                  - Weight 1 edge ──► `queue.push_back(neighbor)`
│
├─► 3. Are all edge weights NON-NEGATIVE (≥ 0)?
│      └── YES ──► Archetype 01: Dijkstra's Algorithm in $O((V + E) \log V)$
│                  - Container: `BinaryHeap<Reverse<(u64, usize)>>`
│                  - Filter: `if cost > dist[u] { continue; }`
│
├─► 4. Can edge weights be NEGATIVE, or does the problem cap path length at K STOPS?
│      └── YES ──► Archetype 03: Bellman-Ford / SPFA in $O(V \cdot E)$ or $O(K \cdot E)$
│
└─► 5. Does the problem ask for all-pairs distances on a very small graph (V ≤ 400)?
       └── YES ──► Floyd-Warshall 3-nested loop DP in $O(V^3)$
========================================================================================
```

---

## ⚖️ 3. Dual Invariant Matrix (Algorithmic Target Matrix + Rust Read/Write Borrow Matrix)

### 3.1 Algorithmic Target Matrix

| Algorithm | Edge Weights Allowed | Core Invariant | Complexity |
| :--- | :--- | :--- | :--- |
| **Dijkstra** | Non-negative ($w \ge 0$) | When node $u$ is popped from the Min-Heap, `dist[u]` is permanently settled and will never decrease. | Time: $O((V + E) \log V)$<br>Space: $O(V + E)$ |
| **0-1 BFS** | Binary ($w \in \{0, 1\}$) | Deque monotonic ordering: items in deque never differ by more than 1 in cost. | Time: $O(V + E)$<br>Space: $O(V)$ |
| **Bellman-Ford** | Arbitrary ($w \in \mathbb{R}$) | After $k$ relaxation rounds over all edges, all shortest paths using at most $k$ edges are solved. | Time: $O(V \times E)$<br>Space: $O(V)$ |

### 3.2 Rust Ownership & Borrowing Matrix

| Structure / Variable | Ownership & Borrow Mode | Lifetime Scope | Why This Model |
| :--- | :--- | :--- | :--- |
| `graph` | Immutable borrow `&[Vec<(usize, u64)>]` | Traversal duration | Weighted adjacency list: `(neighbor_id, edge_weight)`. |
| `dist` | Mutable owned `Vec<u64>` | Entire function | Tracks current best-known shortest distance from source. |
| `heap` (`BinaryHeap`) | Owned `BinaryHeap<Reverse<(u64, usize)>>` | Local | Active exploration frontier; pops minimum cost `(dist, node)`. |

---

## 🐍 4. CPython ↔ Rust Bridge Delta (Family-Specific Memory & Runtime Contrast)

| Feature | Python Approach (`heapq`) | Rust High-Performance Approach (`BinaryHeap<Reverse<...>>`) |
| :--- | :--- | :--- |
| **Priority Queue** | `heapq.heappush(pq, (cost, u))` (Min-Heap by default). | `heap.push(Reverse((cost, u)))` (Inverted Max-Heap). |
| **Infinity Value** | `float('inf')` | `u64::MAX` or `usize::MAX` (prevents floating point inaccuracies). |
| **Stale Entry Guard**| `if cost > dist[u]: continue` | `if cost > dist[u] { continue; }` (Lazy deletion idiom). |
| **Overflow Protection**| Python automatically promotes integers to arbitrary precision. | Rust panics in debug mode on integer overflow! Must verify `dist[u] != u64::MAX`. |

---

## 🧠 5. Physical Metaphor Register (1:1 Physical Analogy per Mechanism)

1. **Dijkstra's Algorithm — GPS Navigation & Expanding Oil Slick:**
   Imagine pouring thick molasses at your starting city. It flows outward along all connected highways at a constant speed proportional to highway quality. The moment the molasses front touches any intersection, that is guaranteed to be the fastest route to that intersection, because any other route would take longer through roads not yet reached.
2. **0-1 BFS — The VIP Fast Lane:**
   Imagine a toll booth. Cars with an EZ-Pass (cost 0) skip directly to the **front of the queue** (`push_front`), while cars that must pay cash (cost 1) enter the **back of the line** (`push_back`). This maintains sorted arrival order without requiring an expensive priority queue sorting step.
3. **Bellman-Ford — The Daily Town Gossip Relay:**
   Every morning, town criers travel across every single road in the kingdom and broadcast the lowest prices they have heard. After 1 day, news travels 1 hop. After 2 days, 2 hops. After $V-1$ days, everyone in the kingdom knows the true minimum price from the capital. If prices are still dropping on day $V$, there is a counterfeit coin ring running in circles (a negative cycle).

---

## 🛠️ 6. Idiomatic Rust Syntax Bank (Runnable ≤25-line Templates with Invariant Comments)

### Template 1: Canonical Dijkstra's Algorithm (`BinaryHeap<Reverse<...>>`)

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn dijkstra(n: usize, graph: &[Vec<(usize, u64)>], start: usize) -> Vec<u64> {
    let mut dist = vec![u64::MAX; n];
    let mut pq = BinaryHeap::new();

    // Invariant: Distance to start is 0; push inverted for Min-Heap
    dist[start] = 0;
    pq.push(Reverse((0u64, start)));

    while let Some(Reverse((cost, curr))) = pq.pop() {
        // Stale entry guard: lazily skip obsolete frontier entries
        if cost > dist[curr] {
            continue;
        }

        for &(neighbor, weight) in &graph[curr] {
            let next_cost = cost + weight;
            if next_cost < dist[neighbor] {
                dist[neighbor] = next_cost; // Invariant: monotonic relaxation
                pq.push(Reverse((next_cost, neighbor)));
            }
        }
    }
    dist
}
```

### Template 2: Canonical 0-1 BFS (`VecDeque`)

```rust
use std::collections::VecDeque;

pub fn zero_one_bfs(n: usize, graph: &[Vec<(usize, u32)>], start: usize) -> Vec<u32> {
    let mut dist = vec![u32::MAX; n];
    let mut queue = VecDeque::new();

    dist[start] = 0;
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        let curr_cost = dist[curr];
        for &(neighbor, weight) in &graph[curr] {
            let next_cost = curr_cost + weight;
            if next_cost < dist[neighbor] {
                dist[neighbor] = next_cost;
                // 0-cost edge goes to front; 1-cost edge goes to back
                if weight == 0 {
                    queue.push_front(neighbor);
                } else {
                    queue.push_back(neighbor);
                }
            }
        }
    }
    dist
}
```

---

## 🔬 7. Visual Memory Model (Fenced ASCII Stack/Heap/Guard Layout + State Table)

```text
Title: Dijkstra Priority Queue Frontier & Stale Entry Lazy Deletion
========================================================================================
Graph: 0 -> 1 (w=4), 0 -> 2 (w=1), 2 -> 1 (w=2)
Target: Shortest distance from 0 to 1.

Step 0: Start at 0
  dist: [ 0: 0, 1: inf, 2: inf ]
  PQ:   [ (0, node 0) ]

Step 1: Pop (0, node 0)
  Relax 0 -> 1: dist[1] = 4, PQ.push(4, node 1)
  Relax 0 -> 2: dist[2] = 1, PQ.push(1, node 2)
  dist: [ 0: 0, 1: 4, 2: 1 ]
  PQ:   [ (1, node 2), (4, node 1) ]

Step 2: Pop (1, node 2)
  Relax 2 -> 1: new_cost = 1 + 2 = 3 < dist[1] (4)
  dist[1] updated to 3!
  PQ.push(3, node 1)
  dist: [ 0: 0, 1: 3, 2: 1 ]
  PQ:   [ (3, node 1), (4, node 1) ]   <-- Notice TWO entries for node 1!

Step 3: Pop (3, node 1)
  Settled! Node 1 optimal distance is 3.

Step 4: Pop (4, node 1)
  Lazy Guard check: cost (4) > dist[1] (3) ==> STALE ENTRY DISCARDED! Zero cost.
========================================================================================
```

---

## 🛡️ 8. Compiler Diagnostics & Chakravyuh Decoder Table (`error[E0xxx]` ──► Why ──► Fix)

| Compiler Error | Root Cause | Plain-English Mantra & 10s Fix |
| :--- | :--- | :--- |
| `the trait Ord is not implemented for Reverse<(f64, usize)>` | Attempted to store floating point costs in `BinaryHeap`. Floats only implement `PartialOrd` due to `NaN`. | **"Heaps require total order."** Use integer costs (`u64`/`u32`) or implement custom wrapper with `ordered_float`. |
| `attempt to add with overflow` | Executing `cost + weight` where `cost == u64::MAX`. | **"Check infinity before adding."** Guard: `if dist[curr] == u64::MAX { continue; }`. |
| `BinaryHeap` yields maximum cost first | Forgot to wrap tuple in `std::cmp::Reverse`. | **"Reverse inverts default Max-Heap."** Use `Reverse((cost, node))`. |

---

## ⚠️ 9. Condensed Trap Archive (`What You Assumed` ──► `What Compiler/Runtime Saw` ──► `10s Mantra Fix`)

1. **Trap: Running Dijkstra on Negative Edge Weights**
   - *What You Assumed:* Dijkstra works on any graph.
   - *What Actually Happened:* Negative weights violate the greedy invariant. Dijkstra can enter an infinite loop or give wrong distances because once a node is popped, it is never revisited.
   - *10s Mantra Fix:* **"Negative weights demand Bellman-Ford, never Dijkstra."**
2. **Trap: Forgetting the Stale Entry Filter in Dijkstra**
   - *What You Assumed:* The heap only contains the latest best distance for each node.
   - *What Actually Happened:* Because Rust's `BinaryHeap` does not support $O(\log N)$ decrease-key, old higher-cost entries remain in the heap. Without the check, work is repeated exponentially!
   - *10s Mantra Fix:* **"Filter stale entries immediately: `if cost > dist[curr] { continue; }`."**
3. **Trap: Using `usize::MAX` in 32-bit vs 64-bit Systems**
   - *What You Assumed:* `usize::MAX` is uniform across platforms.
   - *What Actually Happened:* On 32-bit platforms, `usize::MAX` is $2^{32}-1 \approx 4 \times 10^9$, which can overflow in accumulated path problems.
   - *10s Mantra Fix:* **"Use explicit `u64` for distance costs: `u64::MAX`."**

---

## 🏆 10. Solved Problem Library (Problem | Archetype | Key Rust Mantra | Code & Note Links)

| # | Problem | Difficulty | Archetype | Key Rust Mantra | Code Link | Note Link | Status |
|---|---|---|---|---|---|---|---|
| 01 | Network Delay Time (LC `#743`) | Medium | Dijkstra (`BinaryHeap<Reverse>`, Weighted Directed Graph) | Cost FIRST in `Reverse((cost, node))` + lazy stale guard `if cost > dist[u]` + `.skip(1)` over `1..=n` | [`01_lc743_network_delay_time.rs`](../../code/shortest_path/01_lc743_network_delay_time.rs) | [`01_dijkstra_min_heap_relaxation.md`](01_dijkstra_min_heap_relaxation.md) | 🟢 Mastered |
| 02 | Cheapest Flights Within K Stops (LC `#787`) | Medium | Stop-Bounded Shortest Path (Stops-Pruned Dijkstra / K-Round BF) | `Reverse((cost, edges, u))` + prune iff `edges >= min_edges[u]`; check `u == dst` BEFORE `edges > k` | [`02_lc787_cheapest_flights_within_k_stops.rs`](../../code/shortest_path/02_lc787_cheapest_flights_within_k_stops.rs) | [`03_bellman_ford_k_stops.md`](03_bellman_ford_k_stops.md) | 🟢 Mastered |

---

## ⏳ 11. Deferred Concepts (Manifest Boundary)

- **Fibonacci Heap / Addressable Priority Queue:** Theoretical $O(1)$ decrease-key; constant factors make it slower than `BinaryHeap` with lazy deletion in practice.
- **Johnson's Algorithm:** All-pairs shortest path reweighting on sparse graphs; deferred to advanced algorithmic research.

---

## 📎 12. Tier 2 Variation Notes Directory & Mini Learning Progression

> *In accordance with AGENTS.md §4.3 & §14 (Write-Behind Lifecycle), dedicated Tier 2 variation notes are authored after solving each problem.*

- 🟢 [`01_dijkstra_min_heap_relaxation.md`](01_dijkstra_min_heap_relaxation.md) — LC #743: Single-source weighted shortest path (`BinaryHeap<Reverse>`) & lazy deletion (`7/7`, LC Accepted).
- ⏳ `02_zero_one_bfs_deque.md` — Double-ended queue for binary-weighted edges.
- 🟢 [`03_bellman_ford_k_stops.md`](03_bellman_ford_k_stops.md) — LC #787: Stop-bounded shortest path (Stops-Pruned Dijkstra `(cost, edges, u)` & K-pass Bellman-Ford contrast, `7/7`, LC Accepted).
- ⏳ `04_multisource_dijkstra.md` — Multi-frontier shortest path expansion.
