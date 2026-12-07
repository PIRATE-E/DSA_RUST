# 🎯 Multi-Source BFS & Level-by-Level Wave Timer — Deep-Dive & Write-Behind Certificate

> **Problem Anchor:** [LeetCode #994 — Rotting Oranges](../../code/graph_traversal/03_lc994_rotting_oranges.rs)  
> **Domain Sheet:** [Graph Traversal Master Cheat Sheet](cheat_sheet.md) · **Topic Guide:** [Graphs Umbrella Master Guide](../graphs_umbrella_master_guide.md)  
> **30-Second Takeaway:** When multiple contamination sources or starting epicenters expand simultaneously at a uniform speed, seed a single `VecDeque<(usize, usize)>` with all sources at $t=0$; by capturing `wave_size = queue.len()` at each discrete step, all frontier nodes at time $t$ expand in parallel to time $t+1$, mutating fresh nodes in-place at enqueue time to guarantee strictly $\mathcal{O}(M \times N)$ runtime and $\mathcal{O}(M \times N)$ space without duplicate queue bloat.

---

## 📺 1. Recommended Learning Video & Reference Sources

| Source | Focus | Timestamp / Chapter |
| :--- | :--- | :--- |
| **[NeetCode — Rotting Oranges](https://www.youtube.com/watch?v=y704cgRx0aw)** | Multi-source BFS queuing & queue snapshot mechanics | Full problem derivation comparing single vs. multi-source |
| **[William Fiset — Breadth First Search (BFS)](https://www.youtube.com/watch?v=oDqjPvD54Ss)** | FIFO queue mechanics & level-order wave expansion | Step-by-step queue visual & shortest distance guarantee |
| **[Rust Standard Library — `std::collections::VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)** | Ring buffer internal layout and $O(1)$ amortized push/pop | Contiguous memory allocation vs. linked list overhead |

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### Production Engineering Hook
In geographic information systems (GIS), cellular network tower coverage maps, and epidemiological epidemic modeling (such as COVID-19 contact tracing), researchers calculate distance fields from multiple initial contagion hot-spots simultaneously. Instead of calculating distances from each hotspot independently in $\mathcal{O}(K \times M \times N)$ time, the algorithm computes a unified Voronoi distance field using Multi-Source BFS in a single $\mathcal{O}(M \times N)$ pass.

### The Physical Metaphor — The Multi-Point Wildfire & The Minute-by-Minute Wave
- **The Forest Grid (`grid`):** An orchard where dry trees (`1`) are vulnerable, firebreaks/rocks (`0`) block flames, and multiple lightning strikes (`2`) ignite simultaneously.
- **The Simultaneous Spark ($t = 0$):** Lightning strikes at three different corners at the exact same instant. All three burning trees are placed into the dispatcher's queue simultaneously at $t = 0$.
- **The Minute-by-Minute Clock (`wave_size = queue.len()`):** The wind blows the fire exactly one step in all orthogonal directions every 60 seconds. To know when 1 minute has elapsed, the dispatcher counts how many fires are currently burning (`wave_size`), and processes all of them as one atomic batch before advancing the clock (`time_line += 1`).
- **The Hospital Wristband (Enqueue-Time Mutation):** When a tree catches fire, it is marked burning (`grid[r][c] = 2`) immediately before entering the queue. Because it is marked instantly, no other adjacent burning tree can enqueue it a second time.

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Dimension | Specification | Invariant Guarantee |
| :--- | :--- | :--- |
| **Simultaneous Ignition Invariant** | Queue primed at $t=0$ with all $2$s | All sources expand outwards synchronously at speed $v = 1\text{ cell/minute}$. |
| **The Wave Timer Invariant** | `for _ in 0..wave_size` snapshot | All nodes at distance $d$ are completely dequeued and expanded before the clock ticks to $d+1$. |
| **Enqueue-Time Contamination** | In-place mutation upon push | A cell is marked `2` immediately upon being pushed to `VecDeque`. Prevents duplicate queue insertions. |
| **Fresh Counter Accounting** | Decrement `fresh -= 1` on rot | If `fresh == 0` at $t=0$, answer is `0`. If queue empties while `fresh > 0`, return `-1` (unreachable). |
| **Wave Boundary Guard** | Short-circuit `while fresh > 0` | The simulation terminates the exact minute the final orange rots, preventing phantom trailing clock ticks. |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Identifier | Rust Type & Borrow Mode | Lifetime Scope | Why This Ownership Model |
| :--- | :--- | :--- | :--- |
| `wave_queue` | `VecDeque<(usize, usize)>` (Owned) | Local to `oranges_rotting` | Flat contiguous circular ring buffer; eliminates pointer chasing and heap fragmentation. |
| `grid` | `Vec<Vec<i32>>` (Owned Mutable) | Local to `oranges_rotting` | In-place mutation (`grid[r][c] = 2`) eliminates secondary boolean visited matrix. |
| `r`, `c` | Primitive `isize` (Copy) | Temporary per stack frame | Signed integers allow safe evaluation of $0 - 1 = -1$ without triggering arithmetic underflow. |
| `valid_r`, `valid_c` | Primitive `usize` (Copy) | Temporary per iteration | Converted back to `usize` strictly after validating $0 \le r < M$ and $0 \le c < N$. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Multi-Source Synchronous Wavefront Collision on LeetCode #994 TC-04
========================================================================================
INITIAL STATE (3x3 Warehouse):
         c0            c1            c2
   r0  │ [2 ROTTEN]    [1 FRESH ]    [1 FRESH ]
   r1  │ [1 FRESH ]    [1 FRESH ]    [1 FRESH ]
   r2  │   · EMPTY     [1 FRESH ]    [2 ROTTEN]

Total Fresh Oranges = 6.
Initial Queue at t = 0: [ (0, 0), (2, 2) ]  <─── MULTI-SOURCE PRIMING!
time_line = 0.

----------------------------------------------------------------------------------------
MINUTE 1 (Wave 1):
  wave_size = wave_queue.len() = 2   <─── Snapshot frozen!
  1. Pop (0, 0): Rots (0, 1) and (1, 0). fresh drops 6 -> 4.
     Enqueues: (0, 1), (1, 0).
  2. Pop (2, 2): Rots (2, 1) and (1, 2). fresh drops 4 -> 2.
     Enqueues: (2, 1), (1, 2).
  Wave 1 completed! ──► time_line += 1 (time_line = 1).
  Queue for Minute 2: [ (0, 1), (1, 0), (2, 1), (1, 2) ]

----------------------------------------------------------------------------------------
MINUTE 2 (Wave 2):
  wave_size = wave_queue.len() = 4   <─── Snapshot frozen!
  All 4 rotten oranges from Wave 1 converge on the solitary center orange at (1, 1):
  1. Pop (0, 1): Rots center (1, 1). fresh drops 2 -> 0! Enqueues (1, 1).
  2. Pop (1, 0): Sees center (1, 1) is already '2' ──► SKIP!
  3. Pop (2, 1): Sees center (1, 1) is already '2' ──► SKIP!
  4. Pop (1, 2): Sees center (1, 1) is already '2' ──► SKIP!
  Wave 2 completed! ──► time_line += 1 (time_line = 2).

----------------------------------------------------------------------------------------
TERMINATION:
  fresh == 0 ──► Loop terminates cleanly!
  Final evaluation: fresh > 0 is FALSE ──► Return time_line = 2 minutes! 🎯
========================================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
        let mut wave_queue: VecDeque<(usize, usize)> = VecDeque::new();
        let mut fresh = 0;
        let mut time_line = 0;

        // Mantra 1: Multi-Source Priming & Fresh Inventory
        // Gather all simultaneous infection epicenters before starting the simulation
        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                if grid[row][col] == 1 {
                    fresh += 1;
                } else if grid[row][col] == 2 {
                    wave_queue.push_back((row, col));
                }
            }
        }

        // Mantra 2: Trivial Short-Circuit
        if fresh == 0 {
            return 0;
        }

        // Mantra 3: The Synchronous Wavefront Loop
        // Only run while there are active spreaders AND fresh targets left to rot
        while !wave_queue.is_empty() && fresh > 0 {
            let wave_size = wave_queue.len();

            // Mantra 4: The Frozen Generation Snapshot
            // Exhaust all nodes belonging to the current minute in parallel
            for _ in 0..wave_size {
                let (row, col) = wave_queue.pop_front().unwrap();

                // Mantra 5: The isize Offset Bridge
                // Prevents usize arithmetic underflow on (row - 1) when row == 0
                let r = row as isize;
                let c = col as isize;
                let four_directions: [(isize, isize); 4] = [
                    (r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1),
                ];

                for (nr, nc) in four_directions {
                    // Mantra 6: Flipped Guard Clauses
                    if nr < 0
                        || nr >= grid.len() as isize
                        || nc < 0
                        || nc >= grid[0].len() as isize
                    {
                        continue;
                    }

                    let valid_r = nr as usize;
                    let valid_c = nc as usize;

                    if grid[valid_r][valid_c] != 1 {
                        continue;
                    }

                    // Mantra 7: Enqueue-Time Mutation
                    // Mark '2' immediately upon enqueue to prevent duplicate insertions
                    grid[valid_r][valid_c] = 2;
                    fresh -= 1;
                    wave_queue.push_back((valid_r, valid_c));
                }
            }
            // Mantra 8: Discrete Per-Wave Clock Tick
            // Exactly one minute elapses when the entire wave finishes
            time_line += 1;
        }

        if fresh > 0 { -1 } else { time_line }
    }
}
```

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

- **Q1: Why did `time_line += 1` inside the `for` loop cause TC-01 and TC-04 to return 6 instead of 4 and 2?**
  - **A:** Placed inside the `for _ in 0..wave_size` loop, `time_line += 1` was incrementing for **every single orange popped from the queue**, counting total processed nodes rather than elapsed time. Since both test cases had 6 total fresh oranges that rotted, the counter reached 6. Moving `time_line += 1` outside the `for` loop ensures the clock ticks only once per concentric wave (once per minute).
- **Q2: Why did `(row - 1, col)` crash with `attempt to subtract with overflow`?**
  - **A:** `row` was declared as `usize`. In Rust, unsigned integers cannot be negative. Evaluating `0usize - 1` triggers a runtime integer overflow panic in debug builds at the call site before the vector is even created. Casting to `isize` allows $(-1, c)$ to evaluate safely.
- **Q3: Why must we mark cells rotten (`grid[r][c] = 2`) at enqueue time instead of dequeue time?**
  - **A:** If you wait until an orange is popped to mark it rotten, multiple adjacent oranges popped during the same wave will all look at that fresh orange, see it as `'1'`, and push duplicate copies of it into `wave_queue`. This leads to exponential $O(2^N)$ queue memory explosion! Marking at enqueue time guarantees each coordinate is pushed to the queue at most once.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
1. **The Node Counter vs. Wave Timer Bug:**  
   - *What Was Tried:* Incrementing `time_line += 1;` right after processing each individual orange inside the `for _ in 0..wave_size` loop.  
   - *Why It Failed:* It measured vertex cardinality instead of topological distance, reporting 6 minutes instead of 4 and 2.  
   - *The Invariant Fix:* Advance the clock strictly after the frozen generation loop completes: `for _ in 0..wave_size { ... } time_line += 1;`.

### Part B — Rust Ergonomic & Compiler Pitfalls
1. **Panic: `attempt to subtract with overflow` on `usize` tuple construction:**  
   - *Exact Error:* `fatal runtime error: attempt to subtract with overflow` when evaluating `(row - 1, col)` where `row == 0`.  
   - *Why the Compiler/Runtime Panicked:* Python permits signed integer tuples `[(-1, 0), ...]`, but Rust `usize` cannot hold negative numbers.  
   - *The 10-Second Mantra Fix:* **"Bridge grid coordinates to `isize` before subtracting, and cast back to `usize` only after validating boundaries."**
2. **Boolean `&&` vs. `||` Boundary Gate Trap:**  
   - *What Was Tried:* Writing `if (r < 0 || r >= R) && (c < 0 || c >= C)` to continue.  
   - *Why It Failed:* Using `&&` meant a cell was only skipped if both row and column were out of bounds simultaneously; if only one was invalid, execution proceeded and indexed out-of-bounds.  
   - *The 10-Second Mantra Fix:* Use `||` for exclusion gates: **"Skip if row out-of-bounds OR col out-of-bounds OR cell is not fresh."**

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **Time Complexity:** $\mathcal{O}(M \times N)$  
  - Initial grid scan visits all $M \times N$ cells: $\mathcal{O}(M \times N)$.
  - Each cell enters `wave_queue` at most once because of enqueue-time mutation.
  - Each dequeued cell inspects 4 orthogonal neighbors: $4 \times \mathcal{O}(M \times N) = \mathcal{O}(M \times N)$.
  - Total Time: $\mathcal{O}(M \times N)$.
- **Space Complexity:** $\mathcal{O}(M \times N)$  
  - The queue holds at most the perimeter of the warehouse: $\mathcal{O}(M \times N)$.
  - Because visited states are tracked in-place directly on `grid`, zero secondary boolean allocation is required.

### Benchmark Performance
In our test harness (`cargo run --bin 03_lc994_rotting_oranges`), this solution verified all 7 test cases in **2 to 6 microseconds**:
- TC-01 (Standard Asymmetric Grid 3x3): **6 µs**
- TC-02 (Trapped Fresh Orange 3x3): **5 µs**
- TC-03 (Trivial Zero Minutes 1x2): **3 µs**
- TC-04 (Dual Rotten Seeds Colliding 3x3): **4 µs**
- TC-05 (Solitary Fresh Orange 1x1): **2 µs**
- TC-06 (Solitary Rotten Orange 1x1): **3 µs**
- TC-07 (Pure Empty Warehouse 2x2): **3 µs**

---

## 🔗 9. Related Variations & Next Frontier Links

- 🌊 **Parent Domain Cheat Sheet:** [cheat_sheet.md](cheat_sheet.md)
- 🧭 **Umbrella Master Guide:** [../graphs_umbrella_master_guide.md](../graphs_umbrella_master_guide.md)
- 🌐 **Foundational Primer:** [../graph_explained_cheat_sheet_note.md](../graph_explained_cheat_sheet_note.md)
- ⏭️ **Direct Archetype Relatives:**
  - **01 Matrix (LC #542):** Multi-source BFS starting from all `'0'` cells to compute distance transforms.
  - **As Far from Land as Possible (LC #1162):** Multi-source BFS expanding outward from all land cells.
  - **Shortest Path in Binary Matrix (LC #1091):** Single-source 8-directional BFS wavefront with level counting.
