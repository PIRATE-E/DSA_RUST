# 🗂️ Heaps Umbrella Master Guide — SDE Interview Landscape & 30s Domain Routing

> **Primary Objective:** Within 30 seconds of reading any Heaps interview prompt, route to the
> correct pattern DOMAIN, know which domain wins and which is mathematically disqualified, and
> know each domain's solved-problem count and entry point.

---

## 🧠 1. Core Mental Paradigm

A Binary Heap is a **spring-loaded tournament podium** that maintains only the current champion (the global minimum or global maximum) at index $0$ in $\mathcal{O}(1)$ time without wasting effort sorting the remaining contenders. Imagine a hospital emergency triage room: doctors do not waste time lining up all 500 waiting patients in exact order of illness severity from #1 to #500; they only need an automatic mechanism that guarantees the single most critical patient is always at the front door, and promotes the next most critical patient in $\mathcal{O}(\log N)$ steps whenever the front patient enters surgery.

Formally, Heaps replace **Total Ordering** (where every index obeys $A[0] \le A[1] \le \dots \le A[N-1]$ at an expensive $\mathcal{O}(N)$ insertion cost) and **Pointer-Based Search Trees** (where every node obeys $Left < Root < Right$ with heavy object-pointer overhead) with **Partial Vertical Ordering** (where every parent obeys $Parent \le Child$ in a Min-Heap or $Parent \ge Child$ in a Max-Heap inside a flat contiguous array).

---

## ⚙️ 2. Domain Contrast & Operations Matrix

Heaps divide into four specialized pattern domains depending on whether you are managing raw priority simulation, filtering a fixed-size $K$ subset, balancing a dynamic midpoint, or merging $K$ pre-sorted streams.

| Dimension | Domain 1: Heap Fundamentals & Scheduling | Domain 2: Top-K Elements | Domain 3: Two Heaps (Median) | Domain 4: K-Way Merge |
| :--- | :--- | :--- | :--- | :--- |
| **Guiding Invariant** | Global extremum always sits at `heap[0]`: $A[\lfloor(i-1)/2\rfloor] \le A[i]$. | Heap size is strictly capped at $K$; root holds the $K$-th threshold gatekeeper. | $\text{MaxHeap}_{left} \le \text{MinHeap}_{right}$ with size delta $\in \{0, 1\}$. | Heap holds at most 1 active frontier head from each of the $K$ sorted streams. |
| **Access Restriction** | Read-only at index $0$ in $\mathcal{O}(1)$; arbitrary index search is $\mathcal{O}(N)$. | Inspect only `heap[0]` (the worst of the top $K$ candidates) in $\mathcal{O}(1)$. | Inspect only the two inner boundary roots (`-left[0]` and `right[0]`). | Extract only the global smallest frontier tuple `(val, stream_id, idx)`. |
| **Python Primitive** | `heapq` on `list[int]` or `list[tuple]` (`heapify`, `heappush`, `heappop`). | `heapq` bounded to length $K$ via `heappushpop(heap, item)`. | Dual lists: `left_max` (negated `-x` values) and `right_min` (raw $+x$ values). | `heapq` of 3-tuples `(val, list_idx, elem_idx)` or `heapq.merge(*lists)`. |
| **Fatal Python Trap** | Assuming `heapq` sorts the list or supports $\mathcal{O}(\log N)$ arbitrary deletion. | Using a size-$N$ heap ($\mathcal{O}(N \log N)$) instead of a size-$K$ opposite heap. | Forgetting to negate values on BOTH push and pop for the `left_max` heap. | Pushing `(val, ListNode)` directly—crashes with `TypeError` on tie-breaks. |
| **Complexity Targets** | Build: $\mathcal{O}(N)$ · Peek: $\mathcal{O}(1)$ · Push/Pop: $\mathcal{O}(\log N)$. | Time: $\mathcal{O}(N \log K)$ · Auxiliary Space: $\mathcal{O}(K)$. | Insert: $\mathcal{O}(\log N)$ · Median Lookup: $\mathcal{O}(1)$ · Space: $\mathcal{O}(N)$. | Time: $\mathcal{O}(N \log K)$ across $N$ total elements · Space: $\mathcal{O}(K)$. |
| **Core Utility** | Dynamic task scheduling, greedy cooldown cycles, and Dijkstra's frontier. | Streaming $K$ largest, $K$ smallest, $K$ most frequent, or $K$ closest items. | Live streaming median, sliding window median, and dual-constraint optimization. | Merging $K$ sorted linked lists, arrays, or $N \times N$ sorted matrix rows. |

---

## 📈 3. Cognitive Difficulty Curve (All Domains)

The learning progression moves from single-heap vertical array mechanics to bounded-$K$ filtering, then to multi-stream frontier tracking, and finally to dual-heap opposing invariants.

```text
Title: Topic 6 (Heaps) Cognitive Progression Across All 4 Domains
========================================================================================
Complexity
  ▲
  │                                                         [Domain 3: Two Heaps]
  │                                                         Dual-Heap Balance & Lazy Del
  │                                                         (LC #295, LC #502, LC #480)
  │                                                       ▲
  │                                   [Domain 4: K-Way]   │
  │                                   Frontier Tuple Heap │
  │                                   (LC #23, LC #378)   │
  │                                 ▲                     │
  │             [Domain 2: Top-K]   │                     │
  │             Size-K Gatekeeper   │                     │
  │             (LC #215, LC #347)  │                     │
  │           ▲                     │                     │
  │ [Domain 1: Fundamentals]        │                     │
  │ Sift Math & Scheduling          │                     │
  │ (LC #1046, LC #621)             │                     │
  └───────────┴─────────────────────┴─────────────────────┴─────────────────────────►
           Phase 1               Phase 2               Phase 3               Phase 4
        (Fundamentals)           (Top-K)            (K-Way Merge)          (Two Heaps)
         Gentle Slope         Gentle-Moderate         Moderate             Steep / Boss
========================================================================================
```

- **Phase 1 — Domain 1 (Heap Fundamentals & Scheduling):** Master the $2i+1$ / $2i+2$ array index math, Sift-Up/Sift-Down mechanics, $\mathcal{O}(N)$ bottom-up `heapify`, and cooldown queue + heap state machines before bounding heap capacities.
- **Phase 2 — Domain 2 (Top-K Elements):** Apply the "Opposite Heap Gatekeeper" rule—using a Min-Heap of size $K$ to trap the $K$ largest elements in $\mathcal{O}(N \log K)$ time instead of sorting the entire dataset.
- **Phase 3 — Domain 4 (K-Way Merge):** Upgrade heap elements from raw numbers to structured `(value, row_idx, col_idx)` frontier coordinates to merge $K$ sorted sequences using only $\mathcal{O}(K)$ memory.
- **Phase 4 — Domain 3 (Two Heaps):** Coordinate two opposing heaps simultaneously (`Max-Heap` facing `Min-Heap`) to track a moving midpoint in $\mathcal{O}(1)$ time and handle lazy hash-map deletions.

---

## 🧭 4. 30-Second Unified Decision Tree

Use this tree to route any priority-based or extremum-tracking interview prompt to its owning Tier 1 Domain Master Cheat Sheet in under 30 seconds.

```text
Title: 30-Second Prompt-to-Domain Routing Tree
========================================================================================
Prompt asks to Repeatedly Track Min / Max / Kth / Median / Sorted Order?
│
├─► 1. Does the input consist of K ALREADY-SORTED lists, arrays, or matrix rows/cols
│      that must be merged or searched for the K-th smallest combined element?
│      └── YES ──► [Domain 4: K-Way Merge] (k_way_merge/README.md)
│
├─► 2. Does the prompt ask for a live MEDIAN, percentile split, or simultaneous
│      maximization of Profit alongside minimization of Capital?
│      └── YES ──► [Domain 3: Two Heaps] (two_heaps/README.md)
│
├─► 3. Does the prompt ask for the "Top K", "K-th Largest/Smallest", "K Most Frequent",
│      or "K Closest" elements from an UNSORTED collection or stream?
│      └── YES ──► [Domain 2: Top-K Elements] (top_k_elements/README.md)
│
└─► 4. Does the prompt simulate repeated extraction of the highest/lowest priority
       item, colliding stones, CPU task cooldowns, or overlapping meeting rooms?
       └── YES ──► [Domain 1: Heap Fundamentals & Scheduling] (heap_fundamentals/README.md)
========================================================================================
```

---

## ⚡ 5. Domain Routing & Disqualification Matrix

Before writing `import heapq`, verify that your chosen domain is not mathematically dominated by a simpler data structure or disqualified by input constraints.

| Domain | When to USE (Trigger Keywords) | When to AVOID (Disqualifiers) | Why It Fails Mathematically | Optimal Replacement |
| :--- | :--- | :--- | :--- | :--- |
| **Domain 1: Fundamentals & Scheduling** | "Repeatedly smash two heaviest", "CPU cooldown $n$", "minimum meeting rooms", "dynamic priority queue". | Static array where you only need the min/max once, or FIFO sliding window maximum. | Building a heap for a single min/max query wastes $\mathcal{O}(N)$ state setup; random window eviction from a heap costs $\mathcal{O}(N)$ scan. | `min()` / `max()` for single pass; Monotonic Deque ($\mathcal{O}(N)$) for fixed-window max (LC #239). |
| **Domain 2: Top-K Elements** | "K-th largest", "Top K frequent", "K closest points", streaming data where $K \ll N$. | Static array where $K \approx N$, or when strict $\mathcal{O}(N)$ average time is demanded by the interviewer. | When $K \approx N$, $\mathcal{O}(N \log K)$ degenerates to $\mathcal{O}(N \log N)$ with higher constant factors than Timsort (`list.sort()`). | Quickselect (Hoare's partition) for $\mathcal{O}(N)$ average time, or Bucket Sort for bounded frequencies. |
| **Domain 3: Two Heaps** | "Median from data stream", "sliding window median", "maximize capital across $k$ projects". | Static dataset where median is queried only once after all elements are known. | Maintaining two heaps across $N$ insertions costs $\mathcal{O}(N \log N)$, whereas a single static median only requires partitioning around index $N/2$. | Sort once ($\mathcal{O}(N \log N)$) or Quickselect ($\mathcal{O}(N)$) for static arrays. |
| **Domain 4: K-Way Merge** | "Merge $K$ sorted lists", "K-th smallest in sorted matrix", "smallest range covering $K$ lists". | Input lists are UNSORTED, or you are finding the $K$-th element in two sorted arrays in $\mathcal{O}(\log(M+N))$. | K-Way Merge relies on the invariant that `stream[0]` is the minimum of that stream; unsorted streams break correctness immediately. | Binary Search on Answer / Partition for 2 sorted arrays (LC #4) in $\mathcal{O}(\log(\min(M,N)))$. |

---

## 🔬 6. Rust Systems Realities & Memory Layout (Cross-Domain)

Unlike Python's `heapq` module (which operates on pointer-heavy `PyListObject` storing boxed `PyObject*` references), Rust's `std::collections::BinaryHeap<T>` is a dedicated zero-cost systems collection backed by a contiguous `Vec<T>`.

```text
Title: Rust Contiguous Vec<T> Heap Layout vs Python PyListObject Pointers
========================================================================================
1. RUST CONTIGUOUS HEAP (BinaryHeap<T> on Vec<T> — inline primitive values, 0 pointer hops)
   Stack: [ ptr, cap, len ] ──► Heap Buffer: [ 90 | 50 | 80 | 40 | 20 | 10 ]  ◄── L1/L2 Cache-Hot!
   Left(i) = 2i + 1,  Right(i) = 2i + 2,  Parent(i) = (i - 1) / 2

2. PYTHON PYLISTOBJECT (heapq on list — array of 8-byte PyObject* pointers to heap-allocated objects)
   list: [ ptr* | ptr* | ptr* | ptr* ]
             │      │      │      └──► PyLongObject (boxed integer: ob_refcnt, ob_type, ob_digit)
             ▼      ▼      ▼
        PyLong   PyLong  PyLong  ◄── Pointer chasing causes cache misses!
========================================================================================
```

- **Trap 1 — Max-Heap by Default:** Rust's `BinaryHeap<T>` is a **Max-Heap**. To construct a Min-Heap, use the zero-cost wrapper `std::cmp::Reverse<T>`. Never invert numbers with `-x` if unsigned types (`usize`) or custom types are used.
- **Trap 2 — `BinaryHeap::from(vec)` is $\mathcal{O}(N)$ Floyd's Build:** Converting a vector into a heap via `BinaryHeap::from(vec)` runs in-place linear time $\mathcal{O}(N)$ using Floyd's bottom-up `sift_down` algorithm.
- **Trap 3 — Total Ordering (`Ord`) Requirement:** `BinaryHeap` requires elements to implement `Ord`. Floating-point numbers (`f32`, `f64`) only implement `PartialOrd` due to `NaN != NaN` and cannot be stored directly without `ordered_float` or custom wrappers.
- **Trap 4 — Safe `usize` Arithmetic:** In Rust, `idx - 1` panics with arithmetic underflow when `idx == 0`. Always guard upward loops with `while idx > 0`.


---

## 🗺️ 7. Domain Registry & Progress Map

Every problem and variation note in `06_heaps/` belongs to exactly one of the four Tier 1 Domain Master Cheat Sheets below.

| Domain | Tier 1 Sheet Path | # Archetypes | # Solved | Status |
| :--- | :--- | :---: | :---: | :--- |
| **Domain 1: Heap Fundamentals & Scheduling** | [`heap_fundamentals/cheat_sheet.md`](heap_fundamentals/cheat_sheet.md) | 4 | 4 / 4 | 🟢 100% Mastered |
| **Domain 2: Top-K Elements** | [`top_k_elements/cheat_sheet.md`](top_k_elements/cheat_sheet.md) | 4 | 4 / 4 | 🟢 100% Mastered |
| **Domain 3: Two Heaps (Streaming Median)** | [`two_heaps/cheat_sheet.md`](two_heaps/cheat_sheet.md) | 3 | 3 / 3 | 🟢 100% Mastered |
| **Domain 4: K-Way Merge** | [`k_way_merge/cheat_sheet.md`](k_way_merge/cheat_sheet.md) | 1 | 1 / 1 | 🟢 100% Mastered |

---

## ⚠️ 8. Cross-Domain Ownership Boundaries

To uphold the **One Fact, One Home** rule, problems that touch multiple heap concepts are assigned a single canonical owner below and cross-linked from sibling domains:

- **LC #703 (Kth Largest Element in a Stream):** Owned by **Domain 2 (`top_k_elements.md`)** because its core invariant is the size-$K$ Min-Heap gatekeeper; cross-referenced in Domain 1 as an introductory streaming class design problem.
- **LC #502 (IPO — Maximize Capital):** Owned by **Domain 3 (`two_heaps.md`)** because it pairs a Min-Heap (locked projects ordered by capital requirement) with a Max-Heap (unlocked projects ordered by profit); cross-referenced in Domain 1 for greedy scheduling.
- **LC #373 (Find K Pairs with Smallest Sums):** Owned by **Domain 4 (`k_way_merge.md`)** because the two sorted arrays form a virtual $M \times N$ sorted matrix merged via a frontier Min-Heap; cross-referenced in Domain 2 because it stops after $K$ extractions.
- **LC #239 (Sliding Window Maximum):** Owned by **Topic 3 (`03_stacks_queues/notes/queues/queue_patterns_master_guide.md`)** via the $\mathcal{O}(N)$ Monotonic Deque; mentioned in Domain 1/Domain 3 only to contrast why lazy-deletion heaps ($\mathcal{O}(N \log N)$) are suboptimal when only the single extremum is needed.