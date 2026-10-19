# 🧮 Two Heaps (Streaming Median & Balance) Master Cheat Sheet — SDE Interview Taxonomy & 30s Decision Tree

> **Primary Objective:** Within 30 seconds of reading any Two Heaps or Streaming Median prompt, identify the exact
> archetype, state its invariant and "way", and execute the clean $\mathcal{O}(\log N)$ implementation from memory.

---

## 🧠 1. Core Mental Paradigm of the Domain

The Two Heaps pattern is an **Hourglass Pinched at the Center** where the bottom bulb is a **Max-Heap** holding the smaller half of all numbers (pointing its largest element upward at the pinch) and the top bulb is a **Min-Heap** holding the larger half of all numbers (pointing its smallest element downward at the pinch). Imagine splitting a line of students sorted by height right down the middle: you don't care how the shortest students at the far left or the tallest students at the far right are ordered among themselves; to know the median height in $\mathcal{O}(1)$ time, you only need to see the **tallest person in the short group** (`-small_max[0]`) and the **shortest person in the tall group** (`large_min[0]`) standing shoulder-to-shoulder at the center line.

Formally, Two Heaps maintain a dynamic partition $L \cup R$ of a mutating dataset under two strict invariants: **Order Invariant** ($\max(L) \le \min(R)$) and **Size Balance Invariant** ($0 \le |L| - |R| \le 1$).

---

## ⚙️ 2. Primitive Operations & Complexity Contract

All operations manipulate the two boundary roots (`small_max[0]` and `large_min[0]`) in logarithmic time while exposing the midpoint in constant time.

| Operation | Formal Name | What It Does | Complexity Target | Python Equivalent |
| :--- | :--- | :--- | :--- | :--- |
| **Route & Filter** | `cross-heap-push` | Pushes `-x` to `small_max`, pops `-small_max[0]`, and pushes to `large_min` to enforce $\max(L) \le \min(R)$. | $\mathcal{O}(\log N)$ | `heappush(large, -heappushpop(small, -x))` |
| **Rebalance Sizes** | `parity-restore` | Moves `large_min[0]` back to `small_max` if $|R| > |L|$ so $|L| \in \{|R|, |R|+1\}$. | $\mathcal{O}(\log N)$ | `if len(large) > len(small): ...` |
| **Query Median** | `midpoint-peek` | Reads `-small_max[0]` (odd $N$) or averages the two roots (even $N$). | $\mathcal{O}(1)$ | `-small[0]` or `(-small[0] + large[0]) / 2.0` |
| **Lazy Eviction** | `tombstone-prune` | Records outgoing window element in `delayed` dict and pops dead roots when exposed at `heap[0]`. | $\mathcal{O}(\log N)$ amortized | `while h and delayed[h[0]] > 0: heappop(h)` |

---

## 📈 3. Archetype Difficulty & Progression

This domain escalates from pure append-only streaming median to dual-constraint greedy unlocking (IPO), and finally to sliding-window median with lazy tombstone deletion.

```text
Title: Domain 3 (Two Heaps) Archetype Progression
========================================================================================
Complexity
  ▲
  │                                                      [Archetype 3: Sliding Window + Lazy Del]
  │                                                      Two Heaps + Tombstone Dict + Virtual Balance
  │                                                      (LC #480)
  │                                                    ▲
  │                              [Archetype 2: Dual-Constraint Lock/Unlock]
  │                              Min-Heap (Locked by Capital) -> Max-Heap (Unlocked Profit)
  │                              (LC #502)
  │                            ▲
  │ [Archetype 1: Append-Only Streaming Median]
  │ Max-Heap (Left Half) + Min-Heap (Right Half)
  │ (LC #295)
  └────────────────────────────┴───────────────────────┴───────────────────────────────►
            Phase 1                               Phase 2                   Phase 3
      (Streaming Median)                  (Lock/Unlock Cascade)       (Lazy Tombstone Del)
           Moderate                              Moderate                Steep / Boss
========================================================================================
```

- **Phase 1 — Archetype 1 (Append-Only Streaming Median):** Master the unconditional 2-step push-and-cascade (`small -> large -> rebalance`) that guarantees both ordering and size balance without messy `if/else` trees.
- **Phase 2 — Archetype 2 (Dual-Constraint Lock/Unlock):** Use a Min-Heap as a "locked waiting room" keyed by minimum requirement (Capital) that pours eligible items into a Max-Heap keyed by reward (Profit).
- **Phase 3 — Archetype 3 (Sliding Window + Lazy Deletion):** Because removing an outgoing window element from the middle of a heap costs $\mathcal{O}(N)$, track logical heap sizes (`balance`) and lazily purge expired elements only when they bubble up to `heap[0]`.

---

## 🧭 4. 30-Second Decision Tree

```text
Title: Two Heaps — Prompt-to-Archetype Decision Tree
========================================================================================
How do the two priority queues interact in the prompt?
│
├─► 1. Numbers are continuously ADDED to a stream and you must return the live
│      MEDIAN at any point (no removals)?
│      └── YES ──► Archetype 1: Append-Only Two Heaps (Max-Heap Left + Min-Heap Right) (LC #295)
│
├─► 2. Items have TWO attributes—a threshold cost to unlock (e.g., Capital) and a reward
│      to maximize (e.g., Profit)—and your budget grows monotonically after each pick?
│      └── YES ──► Archetype 2: Min-Heap Gate -> Max-Heap Reward Cascade (LC #502)
│
└─► 3. A fixed window of size K slides across an array (elements both ENTER and LEAVE)
       and you must output the MEDIAN of every window?
       └── YES ──► Archetype 3: Two Heaps + Hash Map Lazy Tombstone Deletion (LC #480)
========================================================================================
```

---

## ⚡ 5. Archetype Matrix

| Archetype | Trigger Keywords | Core Invariant & Mechanism | Requirement (Heap Type & Capacity) | Anchor Problems |
| :--- | :--- | :--- | :--- | :--- |
| **1. Append-Only Streaming Median** | "Find median from data stream", "addNum and findMedian". | $\max(\text{small}) \le \min(\text{large})$ and $\|\text{small}\| - \|\text{large}\| \in \{0, 1\}$. | `small` (Max-Heap via `-x`) + `large` (Min-Heap via $+x$); total size $N$. | LC #295 |
| **2. Dual-Constraint Lock/Unlock** | "Maximize capital", "at most $k$ projects", "minimum capital $c_i$ to start, profit $p_i$". | Sweep all projects with $c_i \le W$ from Min-Heap into Max-Heap; greedily pop largest profit $p_i$. | `locked` Min-Heap `(cap, prof)` + `unlocked` Max-Heap `(-prof)`. | LC #502 |
| **3. Sliding Window Lazy Deletion** | "Sliding window median", "median of each window of size $k$". | Track *valid* count difference `balance`; mark outgoing `nums[i-k]` in `delayed` dict; prune dead roots. | `small` Max-Heap + `large` Min-Heap + `Counter` tombstone dict. | LC #480 |

---

## 📐 6. Formula & Invariant Bank (The "Way")

### Archetype 1: Append-Only Streaming Median (The 3-Line Cascade)
To insert a new number $x$ while automatically preserving both the **Order Invariant** ($\max(L) \le \min(R)$) and the **Size Invariant** ($|L| \in \{|R|, |R|+1\}$) without branching on whether $x$ is small or large, always filter $x$ through $L$ into $R$, and then pull back if $R$ grew larger than $L$:

$$\text{Step 1 (Filter): } \text{heappush}\big(R, -\text{heappushpop}(L, -x)\big)$$

$$\text{Step 2 (Balance): If } |R| > |L|, \quad \text{heappush}\big(L, -\text{heappop}(R)\big)$$

At any query, the median is extracted in $\mathcal{O}(1)$ time:

$$\text{Median} = \begin{cases} -L[0] & \text{if } |L| > |R| \text{ (Odd total)} \\ \frac{-L[0] + R[0]}{2.0} & \text{if } |L| == |R| \text{ (Even total)} \end{cases}$$

### Archetype 2: Dual-Constraint Lock/Unlock Cascade (IPO Pattern)
When selecting up to $k$ items where item $i$ requires current budget $W \ge C_i$ and yields reward $P_i > 0$, $W$ grows monotonically ($W_{new} = W + P_i$). Therefore, any project unlocked at step $t$ remains unlocked forever:

$$\text{While } \text{locked} \land \text{locked}[0].\text{cap} \le W: \quad \text{heappush}\big(\text{unlocked}, -\text{heappop}(\text{locked}).\text{profit}\big)$$

Then add $-\text{heappop}(\text{unlocked})$ to $W$. Base case: if `unlocked` becomes empty before $k$ steps, break early and return $W$.

### Archetype 3: Sliding Window Lazy Tombstone Deletion
Because physical `len(small)` and `len(large)` include expired window elements still buried inside the heaps, never rebalance using `len(small)`! Instead, track a single integer `balance` representing $(\text{valid in } L) - (\text{valid in } R)$ for the transition from window $i-1$ to $i$:

$$\text{Outgoing } x_{out} = \text{nums}[i-k]: \quad \text{balance} \mathrel{+}= \begin{cases} -1 & \text{if } x_{out} \le -L[0] \\ +1 & \text{otherwise} \end{cases}$$

$$\text{Incoming } x_{in} = \text{nums}[i]: \quad \text{balance} \mathrel{+}= \begin{cases} +1 & \text{if } x_{in} \le -L[0] \\ -1 & \text{otherwise} \end{cases}$$

Since one element left and one element entered, $\text{balance} \in \{-2, 0, +2\}$. If $\text{balance} < 0$, move top of $R \to L$; if $\text{balance} > 0$, move top of $L \to R$; finally, pop any root from $L$ or $R$ whose `delayed[val] > 0`.

---

## 🐍 7. Code Templates

### Template 1: Append-Only Streaming Median (Archetype 1)
```python
import heapq

class MedianFinder:
    def __init__(self) -> None:
        self.small: list[int] = []  # Max-Heap (negated values) for left half
        self.large: list[int] = []  # Min-Heap (positive values) for right half

    def addNum(self, num: int) -> None:
        # Invariant 1: Filter num through small into large to guarantee max(small) <= min(large)
        heapq.heappush(self.large, -heapq.heappushpop(self.small, -num))
        # Invariant 2: Keep len(small) == len(large) or len(small) == len(large) + 1
        if len(self.large) > len(self.small):
            heapq.heappush(self.small, -heapq.heappop(self.large))

    def findMedian(self) -> float:
        if len(self.small) > len(self.large):
            return float(-self.small[0])
        return (-self.small[0] + self.large[0]) / 2.0
```

### Template 2: Dual-Constraint Lock/Unlock Cascade (Archetype 2)
```python
import heapq

def find_maximized_capital(k: int, w: int, profits: list[int], capital: list[int]) -> int:
    # Min-Heap of locked projects keyed by required capital
    locked = list(zip(capital, profits))
    heapq.heapify(locked)
    unlocked: list[int] = []  # Max-Heap of available profits (negated)

    for _ in range(k):
        # Invariant: Pour all newly affordable projects into the Max-Heap
        while locked and locked[0][0] <= w:
            _, prof = heapq.heappop(locked)
            heapq.heappush(unlocked, -prof)
        if not unlocked:
            break
        w += -heapq.heappop(unlocked)
    return w
```

### Template 3: Sliding Window Median with Lazy Tombstone Deletion (Archetype 3)
```python
import heapq
from collections import Counter

def median_sliding_window(nums: list[int], k: int) -> list[float]:
    small, large = [], []  # small: Max-Heap (-x), large: Min-Heap (+x)
    delayed: Counter[int] = Counter()
    for x in nums[:k]:
        heapq.heappush(large, -heapq.heappushpop(small, -x))
        if len(large) > len(small):
            heapq.heappush(small, -heapq.heappop(large))

    res = [float(-small[0]) if k & 1 else (-small[0] + large[0]) / 2.0]
    for i in range(k, len(nums)):
        out_num, in_num, bal = nums[i - k], nums[i], 0
        delayed[out_num] += 1
        bal += -1 if out_num <= -small[0] else 1
        if in_num <= -small[0]:
            heapq.heappush(small, -in_num)
            bal += 1
        else:
            heapq.heappush(large, in_num)
            bal -= 1
        if bal < 0:
            heapq.heappush(small, -heapq.heappop(large))
        elif bal > 0:
            heapq.heappush(large, -heapq.heappop(small))
        while small and delayed[-small[0]] > 0:
            delayed[-heapq.heappop(small)] -= 1
        while large and delayed[large[0]] > 0:
            delayed[heapq.heappop(large)] -= 1
        res.append(float(-small[0]) if k & 1 else (-small[0] + large[0]) / 2.0)
    return res
```

---

## 🔬 8. Python Memory Reality

Why does Lazy Deletion (`delayed` dictionary + root pruning) beat `heap.remove(out_num)` in Archetype 3? Calling `list.remove(val)` followed by `heapq.heapify(h)` inside a sliding window of length $K$ costs $\mathcal{O}(K)$ per step ($\mathcal{O}(N \cdot K)$ total = TLE). Lazy Deletion leaves expired integers inside the contiguous array as harmless "ghosts" until they naturally rise to index $0$, keeping every step $\mathcal{O}(\log N)$!

```text
Title: Physical Heap Length vs Logical Valid Count Under Lazy Deletion
========================================================================================
Window k = 3, small (Max-Heap) holds logical size 2, large (Min-Heap) holds logical size 1:

small: [ -5 | -3 | -1 (GHOST: delayed[1]=1) ]  --> len(small) is 3, but VALID count is 2!
          ▲
     -small[0] = 5 is ALIVE, so median query is 100% accurate without touching -1!
     (-1 is only popped when -5 and -3 are gone and -1 reaches index 0)
========================================================================================
```

---

## ⚠️ 9. Trap Archive

- **Trap 1: Pushing Directly to `small` Without Filtering Through `large` in `MedianFinder`**
  - **Mistake:** Writing `if len(small) == len(large): heappush(small, -num)` without comparing `num` against `large[0]` (LC #295).
  - **Why it fails mathematically:** If `small = [-1, -2]`, `large = [3, 4]`, and `num = 100`, pushing `-100` directly into `small` places `100` in the *left (smaller) half*, violating $\max(small) \le \min(large)$ (`100 <= 3` is False!).
  - **10-second recall fix:** Never push directly into the destination heap without routing through its partner first: `heappush(large, -heappushpop(small, -num))`.
- **Trap 2: Using `len(small)` and `len(large)` to Rebalance Under Lazy Deletion**
  - **Mistake:** Checking `if len(large) > len(small):` in LC #480 (Sliding Window Median) when dead tombstone elements are still sitting inside the heaps.
  - **Why it fails mathematically:** `len(small)` counts both *live* elements and *dead ghosts*. If `small` has 2 live elements + 5 ghosts (`len = 7`) and `large` has 3 live elements + 0 ghosts (`len = 3`), `len(small) > len(large)` is fooled by the ghosts!
  - **10-second recall fix:** Once a window reaches size $K$, track live changes exclusively via the delta variable `balance` ($\pm 1$ on exit, $\pm 1$ on entry), never `len()`.
- **Trap 3: Decrementing `delayed[x]` When Marking Outgoing Elements Instead of at Physical Pop**
  - **Mistake:** Removing `out_num` from `delayed` before it is physically popped from `small[0]` or `large[0]`, or forgetting to handle duplicate values in the window.
  - **Why it fails mathematically:** If the window contains two `5`s and one `5` exits while the other `5` stays, a boolean `set` of deleted values will falsely delete *both* `5`s when they reach the root.
  - **10-second recall fix:** Always use `collections.Counter` (an integer frequency map) for `delayed`: increment `delayed[out_num] += 1` when it exits the window, and decrement `delayed[val] -= 1` when physically popped from `heap[0]`.
- **Trap 4: Re-Scanning All Projects on Every Iteration in IPO (LC #502)**
  - **Mistake:** Scanning the entire `capital` array of size $N$ in each of the $k$ rounds to find newly affordable projects ($\mathcal{O}(N \cdot k)$ TLE).
  - **Why it fails mathematically:** Because available capital $W$ only increases, a project that becomes affordable never becomes unaffordable again; rescanning already-checked projects does redundant work.
  - **10-second recall fix:** Put all locked `(capital[i], profits[i])` pairs into a Min-Heap once in $\mathcal{O}(N)$ (or sort once), and pop from the front as $W$ grows so each project enters and leaves the locked heap at most once ($\mathcal{O}(N \log N)$ total).

---

## 📚 10. Domain Problem Library

| # | Problem | LeetCode ID | Workspace File Link | Archetype | Status | 1-Line Mental Model + Key Rust Mantra |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **01** | **Find Median from Data Stream** | LC #295 | [`code/two_heaps/01_lc295_find_median_from_data_stream.rs`](../../code/two_heaps/01_lc295_find_median_from_data_stream.rs) | Archetype 1 (Stream Median) | 🟢 Mastered | `left_max: BinaryHeap<i32>` + `right_min: BinaryHeap<Reverse<i32>>`; unconditional 2-step cascade push guarantees order and size equilibrium in $\mathcal{O}(\log N)$, median read in $\mathcal{O}(1)$. |
| **02** | **IPO** | LC #502 | [`code/two_heaps/02_lc502_ipo.rs`](../../code/two_heaps/02_lc502_ipo.rs) | Archetype 2 (Lock/Unlock) | 🟢 Mastered | Min-Heap `(Reverse(c), p)` locked pool unlocks into Max-Heap `p` profit pool as $W$ increases monotonically; greedily pop max profit for up to $K$ turns. |
| **03** | **Sliding Window Median** | LC #480 | [`code/two_heaps/03_lc480_sliding_window_median.rs`](../../code/two_heaps/03_lc480_sliding_window_median.rs) | Archetype 3 (Lazy Deletion) | 🟢 Mastered | Two Heaps (`BinaryHeap<i32>` + `BinaryHeap<Reverse<i32>>`) with `tracker_evict: HashMap<i32, i32>` frequency tombstone; virtual `balance: i32` tracks living element shifts, lazy `map_or` loop purges dead roots before reading median in $\mathcal{O}(\log K)$. |
 
---
 
## 📎 11. Variation Notes Directory
 
- 🟢 [`01_append_only_streaming_median.md`](01_append_only_streaming_median.md) — Two Heaps Hourglass Equilibrium, 2-step cascade push, and integer overflow defense.
- 🟢 [`02_dual_constraint_lock_unlock.md`](02_dual_constraint_lock_unlock.md) — Dual-constraint lock/unlock pipeline, monotonic capital growth, and exclusive loop bound `0..k`.
- 🟢 [`03_sliding_window_lazy_deletion.md`](03_sliding_window_lazy_deletion.md) — Complete state-machine walkthrough of `balance` accounting and ghost-root purging in LC #480.