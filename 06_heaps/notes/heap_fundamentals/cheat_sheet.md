# 🧮 Heap Fundamentals & Scheduling Master Cheat Sheet — SDE Interview Taxonomy & 30s Decision Tree

> **Primary Objective:** Within 30 seconds of reading any Heap Fundamentals or Greedy Scheduling prompt, identify the exact
> archetype, state its invariant and "way", and execute the clean, zero-allocation $\mathcal{O}(N \log N)$ Rust implementation from memory.

---

## 🧠 1. Core Mental Paradigm of the Domain

A Binary Heap is a **self-organizing tournament ladder flattened into a contiguous 1D array (`Vec<T>`)** where the highest-priority item automatically sits at index `0`, and completed or cooling-down tasks wait in a side holding pen (`VecDeque`) until they are ready to re-enter the tournament. Imagine an airport runway control tower: planes constantly arrive with different fuel emergencies (priorities), the tower always clears the single most urgent plane at `runway[0]` in $\mathcal{O}(1)$ time, and whenever two planes interact or a plane finishes a mandatory cooldown lap, it is reinserted into the ladder in $\mathcal{O}(\log N)$ swaps.

Formally, this domain governs problems where the dataset is **mutating dynamically**—elements are smashed together, re-queued after a cooldown timer $t + n$, or allocated to reutilizable rooms based on earliest completion time.

---

## ⚙️ 2. Primitive Operations & Complexity Contract

Every operation in Rust's `std::collections::BinaryHeap<T>` relies on complete binary tree index arithmetic inside a contiguous `Vec<T>`.

| Operation | Formal Name | What It Does | Complexity Target | Rust Standard API | Python Contrast |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Peek Root** | `find-max` | Borrows global maximum at index `0` in $\mathcal{O}(1)$ without moving. | $\mathcal{O}(1)$ | `heap.peek()` $\to$ `Option<&T>` | `heap[0]` (Min-Heap default) |
| **Insert** | `sift-up` | Appends element at tail and bubbles upward with parent `(i - 1) / 2`. | $\mathcal{O}(\log N)$ | `heap.push(val)` | `heapq.heappush(heap, val)` |
| **Extract Root** | `sift-down` | Swaps root with tail, pops, and sifts new root down to largest child. | $\mathcal{O}(\log N)$ | `heap.pop()` $\to$ `Option<T>` | `heapq.heappop(heap)` |
| **Min-Heap Adapter**| `Reverse<T>` | Transparent zero-cost tuple struct inverting `Ord` for Min-Heap semantics. | $\mathcal{O}(1)$ | `BinaryHeap<Reverse<T>>` | Negate with `-x` |
| **Bulk Build** | `floyd-heapify` | Converts an arbitrary `Vec<T>` into a valid heap in-place bottom-up. | $\mathcal{O}(N)$ | `BinaryHeap::from(vec)` | `heapq.heapify(nums)` |

---

## 📈 3. Archetype Difficulty & Progression

This domain progresses from raw array index sifting to destructive pair-smash simulations, resource room allocation, and dual-structure cooldown state machines.

```text
Title: Domain 1 (Heap Fundamentals & Scheduling) Archetype Progression
========================================================================================
Complexity
  ▲
  │                                                      [Archetype 4: Cooldown State Machine]
  │                                                      Max-Heap + FIFO Cooldown Queue
  │                                                      (LC #621, LC #767) ── ⏳ Active
  │                                                    ▲
  │                              [Archetype 3: Interval Room Allocator]
  │                              Sort Start + Min-Heap of End Times
  │                              (LC #2406, LC #253) ── ✅ Mastered
  │                            ▲
  │      [Archetype 2: Smash / Reduction Simulation]
  │      Extract Top 2, Collide, Push Remainder
  │      (LC #1046, LC #2208) ── ✅ Mastered
  │    ▲
  │ [Archetype 1: Raw Sift & Floyd Build]
  │ Array Index Math (2i+1, 2i+2), Floyd Heapify
  │ (Custom MaxHeap / Sift) ── ✅ Mastered
  └────┴───────────────────────┴───────────────────────┴───────────────────────────────►
    Phase 1                 Phase 2                 Phase 3                 Phase 4
  (Array Math)            (Smash Loop)           (Sweep + Heap)         (Heap + Queue)
     Gentle                  Gentle                 Moderate             Steep / Boss
========================================================================================
```

- **Phase 1 — Archetype 1 (Raw Sift & Floyd Build):** Build muscle memory for parent/child index math (`(i-1)/2`, `2i+1`, `2i+2`) and Floyd's $\mathcal{O}(N)$ bottom-up `sift_down` loop.
- **Phase 2 — Archetype 2 (Smash / Reduction Simulation):** Use native `BinaryHeap<i32>` (Max-Heap) to pop two heaviest elements, collide them, and push non-zero remainders back.
- **Phase 3 — Archetype 3 (Interval Room Allocator):** Combine chronological sorting (by start time) with a Min-Heap (`Reverse<T>`) tracking the earliest-freeing resource (by end time).
- **Phase 4 — Archetype 4 (Cooldown State Machine):** Synchronize a Max-Heap (most frequent available task) with a FIFO `VecDeque` (cooling-down tasks waiting for clock tick $t$).

---

## 🧭 4. 30-Second Decision Tree

```text
Title: Heap Fundamentals & Scheduling — Prompt-to-Archetype Decision Tree
========================================================================================
What is the core mutation mechanic in the prompt?
│
├─► 1. Asked to implement a Priority Queue / Heap class from scratch without std collections?
│      └── YES ──► Archetype 1: Raw Array Sift-Up & Sift-Down (Custom MaxHeap / Floyd Build)
│
├─► 2. Repeatedly pick the 1 or 2 largest items, smash/halve/merge them,
│      and push the non-zero remainder back into the pool?
│      └── YES ──► Archetype 2: Iterative Smash & Reduction Loop (LC #1046, LC #2208)
│
├─► 3. Given intervals [start, end] and asked for minimum rooms/groups/chairs needed,
│      or which room handles the most meetings?
│      └── YES ──► Archetype 3: Chronological Sort + Min-Heap of End Times (LC #2406, LC #253)
│
└─► 4. Given items with frequencies and a mandatory cooldown gap n (or no two adjacent
       identical items), asking for minimum CPU cycles or valid rearrangement?
       └── YES ──► Archetype 4: Max-Heap + FIFO Cooldown Queue / Hold-Back (LC #621, LC #767)
========================================================================================
```

---

## ⚡ 5. Archetype Matrix

| Archetype | Trigger Keywords | Core Invariant & Mechanism | Requirement (Heap Type & Structure) | Anchor Problems | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1. Raw Array Sift & Build** | "Implement priority queue", "build heap in $\mathcal{O}(N)$", "sift up / sift down". | Complete binary tree in flat array: $Parent(i) = (i-1)/2, Left = 2i+1$. | Custom `Vec<T>` heap; `self.data.swap()`; `while idx > 0`. | Custom MaxHeap | ✅ Mastered |
| **2. Iterative Smash & Reduction** | "Smash two heaviest stones", "halve array sum", "connect sticks with minimum cost". | Pop top 1–2 extrema per step, compute residual $y - x$, push back if $> 0$. | Native `BinaryHeap<i32>` (Max-Heap); `pop().unwrap_or(0)` fallback. | LC #1046, LC #2208 | ✅ Mastered |
| **3. Interval Room Allocator** | "Minimum meeting rooms", "minimum groups", "earliest available server". | Sort intervals by `start`; Min-Heap root always holds earliest `end` time. | `BinaryHeap<Reverse<i32>>`; reuse room if `earliest_end < start` (or $\le$ if exclusive). | LC #2406, LC #253 | ✅ Mastered |
| **4. Cooldown State Machine** | "Cooling interval $n$", "least CPU cycles", "no two adjacent characters same". | Greedily execute highest remaining frequency; hold in FIFO queue until $t + n$. | `BinaryHeap<i32>` (Max-Heap) + `VecDeque<(i32, usize)>` (FIFO cooldown). | LC #621, LC #767 | ✅ Mastered |

---

## 📐 6. Formula & Invariant Bank (The "Way")

### Archetype 1: Raw Array Sift & Floyd's $\mathcal{O}(N)$ Build
To navigate a 0-indexed flat vector as a Complete Binary Tree without pointer indirection:

$$\text{Parent}(i) = \left\lfloor \frac{i - 1}{2} \right\rfloor \quad (\text{guard with } i > 0), \quad \text{Left}(i) = 2i + 1, \quad \text{Right}(i) = 2i + 2$$

All leaf nodes (indices $\lfloor N/2 \rfloor$ through $N-1$) are trivially valid 1-node heaps. Sift down internal nodes backward to root:

$$\text{for } i \text{ in } (0 \dots \lfloor N/2 \rfloor - 1).\text{rev}() \implies \mathcal{O}(N) \text{ total swaps}$$

### Archetype 2: Iterative Smash & Reduction Loop
In Rust, `BinaryHeap<T>` is natively a Max-Heap. No sign-negation tricks required:

$$\text{let mut heap} = \text{BinaryHeap::from}(\text{stones}); \quad \text{first} = \text{heap.pop}(), \quad \text{second} = \text{heap.pop}()$$

If $\text{first} > \text{second}$, push $(\text{first} - \text{second})$ back. When loop exits, return `heap.pop().unwrap_or(0)`.

### Archetype 3: Interval Room Allocator (Chronological Sweep + End-Time Min-Heap)
To find the minimum number of concurrent groups/rooms for intervals $[S_i, E_i]$:
1. Sort intervals by start time $S_i$ using `.sort_unstable_by_key(|x| x[0])`.
2. Wrap end times in `std::cmp::Reverse` for a zero-cost Min-Heap:

$$\text{If } \text{earliest\_end} < S_{curr}: \quad \text{min\_heap.pop}(); \quad \text{// Reuse room!}$$

$$\text{min\_heap.push}(\text{Reverse}(E_{curr})); \quad \text{// Record new departure}$$

Invariant: At termination, `min_heap.len()` equals the peak number of concurrent rooms required.

### Archetype 4: Cooldown State Machine (Max-Heap + FIFO Wait Queue)
To schedule tasks with frequency $c$ and mandatory cooldown gap $n$:
1. Populate Max-Heap with task frequencies: `let mut max_heap: BinaryHeap<i32> = counts.into_values().collect();`
2. Maintain FIFO cooling rack: `let mut wait_q: VecDeque<(i32, usize)> = VecDeque::new();`
3. Advance clock $t += 1$. If `max_heap` has a task, execute it and send `(count - 1, t + n)` to `wait_q`.
4. If `wait_q.front().ready_time <= t`, pop from queue and push back into `max_heap`.

---

## 🦀 7. Rust Code Templates

### Template 1: Custom Max-Heap Sift-Up & Sift-Down (Archetype 1)
```rust
pub struct MaxHeap<T> {
    pub data: Vec<T>,
}

impl<T: Ord> MaxHeap<T> {
    pub fn sift_up(&mut self, mut idx: usize) {
        while idx > 0 {
            let parent = (idx - 1) / 2;
            if self.data[parent] < self.data[idx] {
                self.data.swap(parent, idx);
                idx = parent;
            } else {
                break;
            }
        }
    }

    pub fn sift_down(&mut self, mut idx: usize) {
        let n = self.data.len();
        while 2 * idx + 1 < n {
            let left = 2 * idx + 1;
            let right = 2 * idx + 2;
            let mut largest = idx;

            if left < n && self.data[left] > self.data[largest] {
                largest = left;
            }
            if right < n && self.data[right] > self.data[largest] {
                largest = right;
            }
            if largest != idx {
                self.data.swap(idx, largest);
                idx = largest;
            } else {
                break;
            }
        }
    }

    pub fn from_vec(mut vec: Vec<T>) -> Self {
        let mut heap = Self { data: vec };
        let n = heap.data.len();
        for i in (0..n / 2).rev() {
            heap.sift_down(i);
        }
        heap
    }
}
```

### Template 2: Max-Heap Smash Simulation (Archetype 2)
```rust
use std::collections::BinaryHeap;

pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
    let mut heap = BinaryHeap::from(stones);

    while heap.len() >= 2 {
        let y = heap.pop().unwrap();
        let x = heap.pop().unwrap();
        if y != x {
            heap.push(y - x);
        }
    }

    heap.pop().unwrap_or(0)
}
```

### Template 3: Interval Room Allocator (Archetype 3)
```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn min_groups(mut intervals: Vec<Vec<i32>>) -> i32 {
    // Invariant 1: Chronological sweep by start time
    intervals.sort_unstable_by_key(|interval| interval[0]);

    // Invariant 2: Min-Heap tracks earliest freed room
    let mut min_heap = BinaryHeap::<Reverse<i32>>::new();

    for interval in intervals {
        let start = interval[0];
        let end = interval[1];

        if let Some(&Reverse(earliest_end)) = min_heap.peek() {
            // Note: '<' for inclusive intervals [start, end]; '<=' for half-open [start, end)
            if earliest_end < start {
                min_heap.pop(); // Reuse room!
            }
        }
        min_heap.push(Reverse(end));
    }

    min_heap.len() as i32
}
```

### Template 4: Cooldown State Machine — Heap + Queue (Archetype 4)
```rust
use std::collections::{BinaryHeap, HashMap, VecDeque};

pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
    let mut counts = HashMap::new();
    for &ch in &tasks {
        *counts.entry(ch).or_insert(0) += 1;
    }

    let mut max_heap: BinaryHeap<i32> = counts.into_values().collect();
    let mut wait_q: VecDeque<(i32, usize)> = VecDeque::new(); // (remaining_count, ready_time)
    let mut time = 0;

    while !max_heap.is_empty() || !wait_q.is_empty() {
        time += 1;

        if let Some(cnt) = max_heap.pop() {
            if cnt - 1 > 0 {
                wait_q.push_back((cnt - 1, time + n as usize));
            }
        }

        if let Some(&(cnt, ready_time)) = wait_q.front() {
            if ready_time <= time {
                wait_q.pop_front();
                max_heap.push(cnt);
            }
        }
    }

    time as i32
}
```

---

## 🔬 8. Rust Systems Realities & Memory Layout

In Rust, `BinaryHeap<T>` is stored as a contiguous buffer on the heap via an inner `Vec<T>`.

```text
Title: Rust Contiguous Vec<T> Memory Layout (Cache Prefetch Friendly)
========================================================================================
Stack Frame (BinaryHeap<T>):           Heap Buffer (Contiguous, L1/L2 Cache Hot):
┌─────────────────────────┐          ┌──────┬──────┬──────┬──────┬──────┬──────┐
│ ptr  ─────────────────────────────►│ A[0] │ A[1] │ A[2] │ A[3] │ A[4] │ A[5] │
│ cap: usize              │          └──────┴──────┴──────┴──────┴──────┴──────┘
│ len: usize              │
└─────────────────────────┘
Swapping elements: arr.swap(i, j) swaps inline memory directly without heap reallocation.
========================================================================================
```

- **Zero Pointer Chasing:** In contrast to Python's list of `PyObject*` pointers (which triggers CPU cache misses jumping between heap blocks), Rust primitives (`i32`, `usize`) live inline in the vector buffer.
- **`std::cmp::Reverse<T>` Zero Runtime Overhead:** `Reverse` is a `#[repr(transparent)]` single-field tuple struct. Wrapping and unwrapping has literally zero runtime cost—the compiler generates identical machine code to an inverted comparator.
- **In-Place Floyd Heapify:** `BinaryHeap::from(vec)` consumes the vector and executes bottom-up `sift_down` in-place, taking $\mathcal{O}(N)$ time with zero additional heap allocations.

---

## ⚠️ 9. Rust Trap Archive

- **Trap 1: Over-Constraining Loop Boundaries in Sift-Up**
  - **Mistake:** Writing `while idx > 0 && idx < self.data.len() - 1`.
  - **Why it fails:** Newly pushed elements are placed at index `len - 1`. The condition `idx < len - 1` evaluates to `(len - 1) < (len - 1) == false`, suppressing the entire upward ascent and leaving the array un-heapified!
  - **10-second recall fix:** `idx` starts at `len - 1` and only ever decreases towards `0`. Guard strictly with `while idx > 0`.
- **Trap 2: `usize` Subtraction Underflow (`E0000 / panic`)**
  - **Mistake:** Calculating `(idx - 1) / 2` when `idx == 0`, or computing `let mut idx = (len / 2) - 1;` when `len == 0`.
  - **Why it fails:** In Rust debug mode, `0usize - 1` immediately panics with integer overflow.
  - **10-second recall fix:** Always guard loops with `while idx > 0` and use iterators `(0..len / 2).rev()` which naturally evaluate to empty ranges when `len < 2`.
- **Trap 3: Inclusive vs Exclusive Interval Overlap**
  - **Mistake:** Checking `if earliest_end > start` to allocate a new room when intervals are closed `[left, right]`.
  - **Why it fails:** When `earliest_end == start` (e.g., `[1, 5]` and `[5, 10]`), minute `5` is shared by both intervals. Because `>` evaluates to `false`, the code mistakenly falls into the reuse block!
  - **10-second recall fix:** Closed intervals `[left, right]` intersect when touching; use `>=` to allocate a new room, and `<` to reuse.

---

## 📚 10. Domain Problem Library

| # | Problem | LeetCode ID | Workspace File Link | Archetype | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **01** | **Build Heap from Scratch** | Custom | [`code/heap_fundamentals/01_scratch_heap.rs`](../../code/heap_fundamentals/01_scratch_heap.rs) | Archetype 1 (Raw Sift & Build) | ✅ Mastered |
| **02** | **Last Stone Weight** | LC #1046 | [`code/heap_fundamentals/02_lc1046_last_stone_weight.rs`](../../code/heap_fundamentals/02_lc1046_last_stone_weight.rs) | Archetype 2 (Smash Simulation) | ✅ Mastered |
| **03** | **Divide Intervals Into Min Groups** | LC #2406 | [`code/heap_fundamentals/03_lc2406_min_groups.rs`](../../code/heap_fundamentals/03_lc2406_min_groups.rs) | Archetype 3 (Interval Allocation) | ✅ Mastered |
| **04** | **Task Scheduler** | LC #621 | [`code/heap_fundamentals/04_lc621_task_scheduler.rs`](../../code/heap_fundamentals/04_lc621_task_scheduler.rs) | Archetype 4 (Cooldown State Machine) | ✅ Mastered |

---

## 📎 11. Variation Notes Directory

- ✅ [`notes/heap_fundamentals/01_raw_sift_and_floyd_build.md`](01_raw_sift_and_floyd_build.md) — Array index math, `sift_up`, `sift_down`, and Floyd's $\mathcal{O}(N)$ heapify derivation.
- ✅ [`notes/heap_fundamentals/02_smash_reduction_simulation.md`](02_smash_reduction_simulation.md) — Max-Heap collision loops, terminal fallbacks, and reduction simulation state machines.
- ✅ [`notes/heap_fundamentals/03_interval_room_allocator.md`](03_interval_room_allocator.md) — Chronological sorting + Min-Heap (`Reverse<T>`) active resource lifetime allocation.
- ✅ [`notes/heap_fundamentals/04_cooldown_state_machine.md`](04_cooldown_state_machine.md) — Dual-structure `BinaryHeap` + `VecDeque` CPU scheduling state machine.

