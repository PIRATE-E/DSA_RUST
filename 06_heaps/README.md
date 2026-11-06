# ⛰️ Topic 6 — Heaps & Priority Queues

> **Status:** 🟢 Completed (100% Mastered — All 4 Domains Solved)  
> **Mode:** 🎓 Mode B (Full Hybrid Teaching — Core DSA + Rust Systems)  
> **Problems Solved:** 12 / 12 (100%)  
> **Confidence:** 🟩🟩🟩🟩🟩 (5/5 · Fully Mastered)  
> **Master Guide:** [Heaps Umbrella Master Guide](notes/heaps_umbrella_master_guide.md)

---

## 🌍 1. Real-World Hook & Learning Objectives

> "Your OS task scheduler uses a priority queue (built on a heap) to decide which process runs next. The highest-priority task always gets CPU time first. Financial matching engines and Dijkstra's shortest path rely directly on heap invariant preservation."

**Production Engineering Use Cases:**
- **Task Scheduling & Process Queues** — OS kernel CFS/priority runqueues via cooldown timing
- **Dijkstra's Algorithm** — Shortest-path frontier exploration powered by min-heap relaxation
- **Real-Time Data Streaming** — Online running median calculation with dual-heap balance
- **High-Frequency Trading & Top-K** — Streaming quant filtering without sorting entire memory buffers

**Learning Objectives Checklist:**
- [x] Sift arithmetic: parent `(i - 1) / 2`, left `2i + 1`, right `2i + 2` zero-overhead index math
- [x] Floyd's $O(N)$ bottom-up heapify vs. $O(N \log N)$ repeated pushes
- [x] Rust `BinaryHeap<T>` Max-Heap default vs. Python `heapq` Min-Heap default
- [x] Zero-cost Min-Heap via `std::cmp::Reverse<T>` newtype wrapper
- [x] Scalar Gatekeeper: Maintaining size-$K$ min-heap for online $K$-th largest element
- [x] Frequency Counter Gatekeeper: `HashMap` frequency tally + heap eviction
- [x] Multi-field tuple sorting with custom `Ord` / `PartialOrd` and tie-breaking
- [x] Dual-Heap Dynamic Balancing: Max-Heap (lower half) + Min-Heap (upper half) with $\Delta \le 1$
- [x] Dual-Constraint Greedy Cascade (IPO capital unlock & profit maximization)
- [x] Sliding Window Median with lazy removal / balance tracking
- [x] $K$-Way Zipper Merge: Merging $K$ sorted streams with $O(N \log K)$ frontier heap
- [x] Zero pointer overhead: flat contiguous buffer storage (`Vec<T>`) eliminating cache misses

---

## 📈 2. Cognitive Difficulty & Domain Sequence Curve

```text
Difficulty ▲
     4 │                                                 ┌──D4──┐
       │                                                 │K-Way │
     3 │                                   ┌──D3──┐     │Merge │
       │                                   │ Two  │     │(LC23)│
     2 │                     ┌──D2──┐     │Heaps │     │      │
       │                     │Top-K │     │(LC295│     │      │
     1 │       ┌──D1──┐     │Gate  │     │LC502)│     │      │
       │       │Fund. │     │keeper│     │      │     │      │
     0 └─┴─────┴──────┴─────┴──────┴─────┴──────┴─────┴──────┴──► Progression
         Phase 1        Phase 2        Phase 3        Phase 4
         ✅ 4/4         ✅ 4/4         ✅ 3/3         ✅ 1/1

Progression Order: D1 (Fundamentals) → D2 (Top-K) → D3 (Two Heaps) → D4 (K-Way Merge)
Rationale: Master basic sift & memory layout (D1), then size-K filter gates (D2),
then dual-heap equilibrium mechanics (D3), culminating in multi-pointer stream merges (D4).
```

---

## 🗺️ 3. Domain Map & Live Progress Table

| Domain | Focus & Archetypes | Progress (1 Bar = 1 Problem) | Confidence | Status | Problems Mastered | Cheat Sheet |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **D1: Heap Fundamentals** | Sift arithmetic, Floyd's build, stone smash, intervals, scheduler | `4 / 4` `[████]` | 🟩🟩🟩🟩🟩 | 🟢 Mastered | Scratch Heap, `#1046`, `#2406`, `#621` | [`cheat_sheet.md`](notes/heap_fundamentals/cheat_sheet.md) |
| **D2: Top-K Elements** | Min-heap gatekeeper, Frequency counter, distance tuples, custom `Ord` | `4 / 4` `[████]` | 🟩🟩🟩🟩🟩 | 🟢 Mastered | `#215`, `#347`, `#973`, `#692` | [`cheat_sheet.md`](notes/top_k_elements/cheat_sheet.md) |
| **D3: Two Heaps** | Dual-heap equilibrium, capital cascade, sliding window median | `3 / 3` `[███]` | 🟩🟩🟩🟩🟩 | 🟢 Mastered | `#295` Median, `#502` IPO, `#480` Window | [`cheat_sheet.md`](notes/two_heaps/cheat_sheet.md) |
| **D4: K-Way Merge** | Multi-lane tollbooth, $K$-list zipper merge, frontier heap | `1 / 1` `[█]` | 🟩🟩🟩🟩🟩 | 🟢 Mastered | `#23` Merge k Sorted Lists | [`cheat_sheet.md`](notes/k_way_merge/cheat_sheet.md) |

**Domain Navigation:** [`heap_fundamentals/`](notes/heap_fundamentals/README.md) · [`top_k_elements/`](notes/top_k_elements/README.md) · [`two_heaps/`](notes/two_heaps/README.md) · [`k_way_merge/`](notes/k_way_merge/README.md)

---

## 🦀 Rust Ergonomic & Systems Focus

| Rust Concept | Systems Reality & Algorithmic Consequence |
| :--- | :--- |
| **`std::collections::BinaryHeap<T>`** | Max-Heap by default. Unlike Python's `heapq` (which is min-heap), Rust defaults to largest element on top. |
| **`std::cmp::Reverse<T>`** | Zero-cost newtype wrapper that inverts ordering for $O(1)$ Min-Heap behavior without writing boilerplate traits. |
| **`Ord` / `PartialOrd` Derivations** | Rust requires total ordering (`Ord`) for `BinaryHeap`. Floats (`f64`) implement only `PartialOrd` due to `NaN`! |
| **Contiguous `Vec<T>` Memory** | Pure cache-locality: nodes live inline on the heap buffer with zero pointer indirection or boxing overhead. |
| **`peek()` Borrowing** | `heap.peek()` returns `Option<&T>` without moving or cloning elements out of the collection. |

---

## 📂 Folder Structure

```text
06_heaps/
├── notes/
│   ├── heaps_umbrella_master_guide.md            # Tier 0 Master Guide (M1-M8 Routing)
│   ├── heap_fundamentals/                        # Domain 1
│   │   ├── README.md                             # Domain Index
│   │   ├── cheat_sheet.md                        # Tier 1 Cheat Sheet (C1-C12)
│   │   ├── 01_raw_sift_and_floyd_build.md        # Tier 2 — Scratch Heap Build
│   │   ├── 02_smash_reduction_simulation.md      # Tier 2 — LC #1046
│   │   ├── 03_interval_room_allocator.md         # Tier 2 — LC #2406
│   │   └── 04_cooldown_state_machine.md          # Tier 2 — LC #621
│   ├── top_k_elements/                           # Domain 2
│   │   ├── README.md
│   │   ├── cheat_sheet.md
│   │   ├── 01_scalar_gatekeeper.md               # Tier 2 — LC #215
│   │   ├── 02_counter_gatekeeper.md              # Tier 2 — LC #347
│   │   ├── 03_distance_tuples.md                 # Tier 2 — LC #973
│   │   └── 04_custom_comparator_tie_breaker.md   # Tier 2 — LC #692
│   ├── two_heaps/                                # Domain 3
│   │   ├── README.md
│   │   ├── cheat_sheet.md
│   │   ├── 01_append_only_streaming_median.md    # Tier 2 — LC #295
│   │   ├── 02_dual_constraint_lock_unlock.md     # Tier 2 — LC #502
│   │   └── 03_sliding_window_lazy_deletion.md    # Tier 2 — LC #480
│   └── k_way_merge/                              # Domain 4
│       ├── README.md
│       ├── cheat_sheet.md
│       └── 01_explicit_k_lists_zipper_merge.md   # Tier 2 — LC #23
├── code/
│   ├── heap_fundamentals/                        # 4 problem binaries
│   ├── top_k/                                    # 4 problem binaries
│   ├── two_heaps/                                # 3 problem binaries
│   └── k_way_merge/                              # 1 problem binary
└── README.md                                     # This master dashboard
```

---

## 🏆 4. Unified Problem Catalog

| # | Problem | Difficulty | Domain | Concept / Archetype | Status | Code & Tests |
|---|---|---|---|---|---|---|
| 01 | Build Heap from Scratch | Medium | D1: Fundamentals | Sift-Up, Sift-Down & Floyd's $O(N)$ Build | ✅ Mastered | [`01_scratch_heap.rs`](code/heap_fundamentals/01_scratch_heap.rs) |
| 02 | Last Stone Weight (LC #1046) | Easy | D1: Fundamentals | Max-Heap Smash Simulation | ✅ Mastered | [`02_lc1046_last_stone_weight.rs`](code/heap_fundamentals/02_lc1046_last_stone_weight.rs) |
| 03 | Divide Intervals Into Minimum Groups (LC #2406) | Medium | D1: Fundamentals | Min-Heap Interval Departure Allocation | ✅ Mastered | [`03_lc2406_min_groups.rs`](code/heap_fundamentals/03_lc2406_min_groups.rs) |
| 04 | Task Scheduler (LC #621) | Medium | D1: Fundamentals | Max-Heap Frequency + Cooldown Ring Queue | ✅ Mastered | [`04_lc621_task_scheduler.rs`](code/heap_fundamentals/04_lc621_task_scheduler.rs) |
| 05 | Kth Largest Element in an Array (LC #215) | Medium | D2: Top-K | Size-$K$ Min-Heap Scalar Gatekeeper | ✅ Mastered | [`01_lc215_kth_largest.rs`](code/top_k/01_lc215_kth_largest.rs) |
| 06 | Top K Frequent Elements (LC #347) | Medium | D2: Top-K | Frequency Map + Size-$K$ Min-Heap | ✅ Mastered | [`02_lc347_top_k_frequent.rs`](code/top_k/02_lc347_top_k_frequent.rs) |
| 07 | K Closest Points to Origin (LC #973) | Medium | D2: Top-K | Max-Heap Distance Tuple Eviction | ✅ Mastered | [`03_lc973_k_closest_points.rs`](code/top_k/03_lc973_k_closest_points.rs) |
| 08 | Top K Frequent Words (LC #692) | Medium | D2: Top-K | Custom `Ord` / Tie-Breaking Compound Tuple | ✅ Mastered | [`04_lc692_top_k_frequent_words.rs`](code/top_k/04_lc692_top_k_frequent_words.rs) |
| 09 | Find Median from Data Stream (LC #295) | Hard | D3: Two Heaps | Dual-Heap Balancing ($\Delta \le 1$ Equilibrium) | ✅ Mastered | [`01_lc295_find_median_from_data_stream.rs`](code/two_heaps/01_lc295_find_median_from_data_stream.rs) |
| 10 | IPO (LC #502) | Hard | D3: Two Heaps | Dual-Constraint Greedy Cascade (Capital vs Profit) | ✅ Mastered | [`02_lc502_ipo.rs`](code/two_heaps/02_lc502_ipo.rs) |
| 11 | Sliding Window Median (LC #480) | Hard | D3: Two Heaps | Dual-Heap Sliding Window with Lazy Deletion | ✅ Mastered | [`03_lc480_sliding_window_median.rs`](code/two_heaps/03_lc480_sliding_window_median.rs) |
| 12 | Merge k Sorted Lists (LC #23) | Hard | D4: K-Way | Multi-Head Zipper Min-Heap with Node Ownership | ✅ Mastered | [`01_lc23_merge_k_sorted_lists.rs`](code/k_way_merge/01_lc23_merge_k_sorted_lists.rs) |
