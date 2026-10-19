# 🧮 K-Way Merge Master Cheat Sheet — SDE Interview Taxonomy & 30s Decision Tree

> **Primary Objective:** Within 30 seconds of reading any K-Way Merge prompt, identify the exact
> archetype, state its invariant and "way", and execute the clean $\mathcal{O}(N \log K)$ implementation from memory.

---

## 🧠 1. Core Mental Paradigm of the Domain

The K-Way Merge pattern is a **Multi-Lane Tollbooth Merger** where $K$ pre-sorted lanes of traffic converge into a single highway, and the tollbooth operator (a Min-Heap of size $K$) only looks at the **single front car of each lane** to decide who merges next. Imagine merging 5 sorted lines of students by height: you never need to look at the 2nd or 3rd student in any line yet; the globally shortest student *must* be one of the 5 people standing at the very front of their respective lines. You put those 5 front-runners into a size-$K$ Min-Heap, pop the shortest one into your result, and immediately invite the *next person behind them in that same line* to step into the heap.

Formally, K-Way Merge generalizes the Two-Pointer Zipper Merge (from Topic 2, LC #21) from $2$ streams to $K$ streams, replacing an $\mathcal{O}(K)$ linear scan across $K$ heads with an $\mathcal{O}(\log K)$ Min-Heap extraction while holding only $\mathcal{O}(K)$ frontier coordinates in memory.

---

## ⚙️ 2. Primitive Operations & Complexity Contract

Every operation maintains at most one active frontier tuple per sorted stream inside the Min-Heap.

| Operation | Formal Name | What It Does | Complexity Target | Python Equivalent |
| :--- | :--- | :--- | :--- | :--- |
| **Seed Frontier** | `k-head-init` | Pushes the initial head `(val, stream_id, 0)` of each non-empty stream and heapifies. | $\mathcal{O}(K)$ | `heapq.heapify(frontier)` |
| **Pop Global Min** | `frontier-extract` | Extracts the smallest active head `(val, r, c)` across all $K$ streams. | $\mathcal{O}(\log K)$ | `val, r, c = heapq.heappop(h)` |
| **Advance Stream** | `successor-push` | Pushes the immediate successor `(stream[r][c+1], r, c+1)` from the popped stream $r$. | $\mathcal{O}(\log K)$ | `heapq.heappush(h, (nxt, r, c + 1))` |
| **Full Merge** | `n-element-drain` | Repeats extract + advance $N$ times across all elements in all $K$ streams. | $\mathcal{O}(N \log K)$ | `while frontier:` loop |

---

## 📈 3. Archetype Difficulty & Progression

This domain progresses from explicit $K$ linked lists/arrays to implicit 2D sorted matrices and virtual Cartesian sum matrices, culminating in simultaneous min/max range tracking across $K$ streams.

```text
Title: Domain 4 (K-Way Merge) Archetype Progression
========================================================================================
Complexity
  ▲
  │                                                      [Archetype 3: Tightest K-Stream Range]
  │                                                      Min-Heap Frontier + Running Global Max
  │                                                      (LC #632)
  │                                                    ▲
  │                              [Archetype 2: 2D Matrix / Cartesian Pair Frontier]
  │                              Treat Rows or (nums1[i] + nums2[j]) as K Virtual Streams
  │                              (LC #378, LC #373)
  │                            ▲
  │ [Archetype 1: Explicit K-List Zipper Merge]
  │ Tuple (val, tie_id, node) -> Advance node.next
  │ (LC #23)
  └────────────────────────────┴───────────────────────┴───────────────────────────────►
            Phase 1                     Phase 2                     Phase 3
      (Explicit K Lists)         (Implicit 2D Matrix)        (Min-Max Range Window)
        Gentle-Moderate                Moderate                   Steep / Boss
========================================================================================
```

- **Phase 1 — Archetype 1 (Explicit $K$-List Zipper Merge):** Learn to wrap non-comparable `ListNode` objects with a unique tie-breaker index `(node.val, i, node)` and splice nodes onto a dummy tail.
- **Phase 2 — Archetype 2 (2D Matrix / Cartesian Pair Frontier):** Recognize that an $N \times N$ sorted matrix or the pairwise sums $A[i] + B[j]$ of two sorted arrays are simply $K$ virtual sorted rows that never need to be materialized in full.
- **Phase 3 — Archetype 3 (Tightest $K$-Stream Range):** Track `curr_max` alongside the Min-Heap's `curr_min = heap[0]` so every state of the size-$K$ heap represents a valid interval $[curr\_min, curr\_max]$ covering at least one element from all $K$ lists.

---

## 🧭 4. 30-Second Decision Tree

```text
Title: K-Way Merge — Prompt-to-Archetype Decision Tree
========================================================================================
What is the structure of the K sorted inputs in the prompt?
│
├─► 1. Given K explicit sorted Linked Lists or Arrays to merge into a single sorted sequence?
│      └── YES ──► Archetype 1: Explicit K-Stream Frontier Merge (LC #23)
│
├─► 2. Given a 2D sorted matrix OR two sorted arrays A and B asking for the K-th smallest
│      element / K smallest pairs (A[i], B[j])?
│      └── YES ──► Archetype 2: Implicit Row / Cartesian Frontier Merge (LC #378, LC #373)
│
└─► 3. Given K sorted lists and asked for the SMALLEST RANGE [a, b] that includes at
       least one number from each of the K lists?
       └── YES ──► Archetype 3: Size-K Frontier Heap + Running Max Tracker (LC #632)
========================================================================================
```

---

## ⚡ 5. Archetype Matrix

| Archetype | Trigger Keywords | Core Invariant & Mechanism | Requirement (Heap Type & Capacity) | Anchor Problems |
| :--- | :--- | :--- | :--- | :--- |
| **1. Explicit $K$-List Merge** | "Merge $k$ sorted linked lists", "merge $k$ sorted arrays". | Heap holds `(node.val, list_idx, node)`; pop min, attach to `tail.next`, push `node.next`. | **Min-Heap** of capacity $\le K$ + Sentinel Dummy `ListNode(0)`. | LC #23 |
| **2. Implicit Matrix / Pair Frontier** | "$K$-th smallest in sorted matrix", "$K$ pairs with smallest sums". | Treat each row $i$ (or pair stream $(A[i] + B[0], \dots, A[i] + B[N-1])$) as a sorted stream; advance column $j \to j+1$. | **Min-Heap** of `(val, r, c)` capped at capacity $\min(K, \text{rows})$. | LC #378, LC #373 |
| **3. Tightest $K$-Stream Range** | "Smallest range covering elements from $K$ lists". | Heap has *exact* size $K$ (1 per list); range is $[\text{heap}[0], \text{curr\_max}]$; stop as soon as any list exhausts. | **Min-Heap** of exact capacity $K$ + scalar `curr_max` variable. | LC #632 |

---

## 📐 6. Formula & Invariant Bank (The "Way")

### Archetype 1: Explicit $K$-List Merge with Tie-Breaker Isolation
Because Python's `heapq` compares tuple elements left-to-right and crashes with `TypeError` if two `ListNode` objects have equal `.val` and are compared directly at tuple index `1`, always place a unique integer `i` (the stream index or an incrementing counter) in the middle slot:

$$\text{Tuple} = (\text{node.val}, \text{list\_idx}, \text{node})$$

Since every active node in the heap comes from a *distinct* list $0 \le \text{list\_idx} < K$, `list_idx` is strictly unique among all tuples currently inside the heap, guaranteeing Python never touches index `2` (`node`).

### Archetype 2: Virtual Cartesian Matrix Frontier (LC #373 / LC #378)
When given two sorted arrays $A$ and $B$ and asked for the $K$ smallest pairs $(A[i], B[j])$, visualize an implicit $M \times N$ matrix where row $i$ is the sorted stream $(A[i]+B[0], A[i]+B[1], \dots)$. Instead of generating all $M \times N$ pairs, seed the heap with only the first column $(A[i] + B[0], i, 0)$ for $0 \le i < \min(M, K)$, and whenever $(s, i, j)$ is popped, push its horizontal neighbor in the same row:

$$\text{Pop } (A[i] + B[j], i, j) \implies \text{If } j + 1 < |B|, \text{ Push } (A[i] + B[j+1], i, j+1)$$

Because every row is seeded in column $0$ and only advances rightward ($j \to j+1$), no coordinate $(i, j)$ can ever be visited twice—no `visited` hash set is needed!

### Archetype 3: Tightest $K$-Stream Range Invariant (LC #632)
To find the narrowest interval $[a, b]$ containing at least one element from each of $K$ sorted lists, maintain a Min-Heap with **one element from each list** alongside a scalar `curr_max = max(initial_heads)`. At each step, the current valid window is $[\text{curr\_min}, \text{curr\_max}]$ where $\text{curr\_min} = \text{heap}[0].\text{val}$:

$$\text{Update best if } (\text{curr\_max} - \text{curr\_min}) < (b - a)$$

To shrink the range, you *must* increase `curr_min` by popping `heap[0]` and pushing its successor `nxt` from the same list, updating:

$$\text{curr\_max} = \max(\text{curr\_max}, \text{nxt})$$

Base case: the moment the popped element has no successor in its list, terminate immediately (no valid $K$-covering range can shift further right).

---

## 🐍 7. Code Templates

### Template 1: Explicit $K$-Sorted Linked List Merge (Archetype 1)
```python
import heapq

def merge_k_lists(lists: list[ListNode | None]) -> ListNode | None:
    # Invariant: list_idx i is strictly unique among the K active heads -> prevents ListNode comparison crash
    frontier = [(node.val, i, node) for i, node in enumerate(lists) if node]
    heapq.heapify(frontier)

    dummy = tail = ListNode(0)
    while frontier:
        val, i, node = heapq.heappop(frontier)
        tail.next = node
        tail = tail.next
        if node.next:
            heapq.heappush(frontier, (node.next.val, i, node.next))

    return dummy.next
```

### Template 2: Implicit 2D / Cartesian Pair Frontier Merge (Archetype 2)
```python
import heapq

def k_smallest_pairs(nums1: list[int], nums2: list[int], k: int) -> list[list[int]]:
    # Invariant: Seed only column 0 for the first min(len(nums1), k) rows in O(min(M, K))
    frontier = [(nums1[i] + nums2[0], i, 0) for i in range(min(len(nums1), k))]
    heapq.heapify(frontier)
    res: list[list[int]] = []

    while frontier and len(res) < k:
        _, i, j = heapq.heappop(frontier)
        res.append([nums1[i], nums2[j]])
        # Advance horizontally along virtual row i -> zero duplicate states!
        if j + 1 < len(nums2):
            heapq.heappush(frontier, (nums1[i] + nums2[j + 1], i, j + 1))

    return res
```

### Template 3: Smallest Range Covering $K$ Sorted Lists (Archetype 3)
```python
import heapq

def smallest_range(nums: list[list[int]]) -> list[int]:
    frontier = [(row[0], r, 0) for r, row in enumerate(nums)]
    heapq.heapify(frontier)
    curr_max = max(row[0] for row in nums)
    best_start, best_end = frontier[0][0], curr_max

    # Invariant: len(frontier) == K guarantees at least 1 element from every list
    while len(frontier) == len(nums):
        curr_min, r, c = heapq.heappop(frontier)
        if curr_max - curr_min < best_end - best_start:
            best_start, best_end = curr_min, curr_max
        if c + 1 == len(nums[r]):
            break  # List r exhausted -> cannot cover all K lists anymore
        nxt_val = nums[r][c + 1]
        curr_max = max(curr_max, nxt_val)
        heapq.heappush(frontier, (nxt_val, r, c + 1))

    return [best_start, best_end]
```

---

## 🔬 8. Python Memory Reality

Why push only the $K$ stream heads into the heap ($\mathcal{O}(K)$ memory) instead of dumping all $N$ elements from all $K$ lists into one massive list and sorting ($\mathcal{O}(N)$ memory, $\mathcal{O}(N \log N)$ time)? Because in external sorting, database merge joins, or virtual Cartesian products like LC #373 ($M = 10^5, N = 10^5 \implies M \times N = 10^{10}$ pairs), materializing all elements causes an instant `MemoryError` (OOM), whereas the frontier heap holds at most $\min(M, K)$ 3-tuples!

```text
Title: Frontier Memory O(K) vs Full Cartesian Materialization O(M * N)
========================================================================================
nums1 (len 10^5) x nums2 (len 10^5) = 10,000,000,000 pairs (~80 GB RAM -> CRASH!)

Frontier Min-Heap (Seeded with Column 0 only):
Row 0: [ (u0+v0)* ] -> u0+v1 -> u0+v2 ...
Row 1: [ (u1+v0)* ] -> u1+v1 -> u1+v2 ...
Row 2: [ (u2+v0)* ] -> u2+v1 -> u2+v2 ...
         └───┬───┘
   Only K tuples exist in RAM at any microsecond!
========================================================================================
```

---

## ⚠️ 9. Trap Archive

- **Trap 1: Pushing `(node.val, node)` Without a Tie-Breaker Integer in LC #23**
  - **Mistake:** Writing `heappush(h, (node.val, node))` when merging $K$ `ListNode` chains.
  - **Why it fails mathematically:** As soon as two lists have heads with the same integer value (e.g., `(1, NodeA)` and `(1, NodeB)`), Python's tuple comparator breaks the tie by evaluating `NodeA < NodeB`, which raises `TypeError: '<' not supported between instances of 'ListNode' and 'ListNode'`.
  - **10-second recall fix:** Always insert the list index `i` at slot `1`: `(node.val, i, node)`. Because at most one node from list `i` is in the heap at any time, `i` is strictly unique and comparison stops at slot `1`.
- **Trap 2: Pushing Both `(i+1, j)` and `(i, j+1)` Without a `visited` Set in LC #373 / LC #378**
  - **Mistake:** Seeding the heap with only `(0, 0)` and pushing *both* neighbors `(i+1, j)` and `(i, j+1)` on pop without tracking visited coordinates.
  - **Why it fails mathematically:** Coordinate `(1, 1)` is pushed twice: once as the right neighbor of `(1, 0)` and once as the bottom neighbor of `(0, 1)`. Across $K$ steps, duplicate coordinates flood the heap exponentially and corrupt the output with duplicate pairs.
  - **10-second recall fix:** Seed the first column `(i, 0)` for $0 \le i < \min(M, K)$ up front, and on pop ONLY advance rightward `(i, j + 1)`. Every row moves strictly left-to-right, making duplicates mathematically impossible without needing a `visited` set!
- **Trap 3: Seeding All $M$ Rows When $K \ll M$ in Matrix / Pair Problems**
  - **Mistake:** Seeding all $M = 10^5$ rows into the frontier heap when the prompt only asks for $K = 5$ smallest pairs.
  - **Why it fails mathematically:** Because arrays are sorted, the $K$ smallest pairs can never come from row index $i \ge K$. Seeding $M$ rows wastes $\mathcal{O}(M)$ time and memory when only $\mathcal{O}(\min(M, K))$ is needed.
  - **10-second recall fix:** Always bound your initial row loop by `range(min(len(nums1), k))`.
- **Trap 4: Continuing the Loop After One List Exhausts in Smallest Range (LC #632)**
  - **Mistake:** Letting the `while frontier:` loop continue when `c + 1 == len(nums[r])` (after one of the $K$ lists runs out of elements).
  - **Why it fails mathematically:** Once list $r$ has $0$ elements left in the heap, the remaining $K-1$ elements in `frontier` no longer cover list $r$, so any range computed afterward violates the problem's coverage constraint.
  - **10-second recall fix:** Break out of the loop the instant `c + 1 == len(nums[r])` (or condition the loop on `while len(frontier) == len(nums):`).

---

## 📚 10. Domain Problem Library

| # | Problem | LeetCode ID | Workspace File Link | Archetype | Status | 1-Line Mental Model + Key Rust Mantra |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **01** | **Merge k Sorted Lists** | LC #23 | [`code/k_way_merge/01_lc23_merge_k_sorted_lists.rs`](../../code/k_way_merge/01_lc23_merge_k_sorted_lists.rs) | Archetype 1 (Explicit $K$) | 🟢 Mastered | Newtype `struct Nodeval(Box<ListNode>)` with inverted `Ord`; sever successor with `.next.take()`, attach and advance `&mut` tail cursor without cloning dummy head. |
| **02** | **Kth Smallest Element in a Sorted Matrix** | LC #378 | ⏳ `code/k_way_merge/02_lc378_kth_smallest_matrix.rs` | Archetype 2 (2D Frontier) | ⏳ Planned | Seed column 0 `(Reverse(matrix[r][0]), r, 0)` for $\min(N, K)$ rows; pop and push `(matrix[r][c+1], r, c+1)` $K$ times. |
| **03** | **Find K Pairs with Smallest Sums** | LC #373 | ⏳ `code/k_way_merge/03_lc373_k_pairs_smallest_sums.rs` | Archetype 2 (Cartesian) | ⏳ Planned | Virtual $M \times N$ matrix; seed `(Reverse(u+v), i, 0)` for $\min(M, K)$ rows; advance `j -> j+1` only. |
| **04** | **Smallest Range Covering Elements from K Lists** | LC #632 | ⏳ `code/k_way_merge/04_lc632_smallest_range_k_lists.rs` | Archetype 3 ($K$-Range) | ⏳ Planned | Size-$K$ Min-Heap + scalar `curr_max`; shrink range by popping `curr_min` and updating `curr_max = max(curr_max, nxt)`. |

---

## 📎 11. Variation Notes Directory

- 🟢 [`01_explicit_k_lists_zipper_merge.md`](01_explicit_k_lists_zipper_merge.md) — Multi-lane tollbooth invariant, orphan-rule compliant `Nodeval` wrapper, and in-place list splicing.
- ⏳ [`02_matrix_cartesian_pairs.md`](02_matrix_cartesian_pairs.md) — Visual derivation of 1D-seeded rightward traversal vs BFS 2-neighbor expansion with `visited` sets.
- ⏳ [`03_tightest_k_stream_range.md`](03_tightest_k_stream_range.md) — Sliding window over $K$ streams equivalence and proof of termination on first stream exhaustion.