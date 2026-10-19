# 🧮 Top-K Elements Master Cheat Sheet — SDE Interview Taxonomy & 30s Decision Tree

> **Primary Objective:** Within 30 seconds of reading any Top-K Elements prompt, identify the exact
> archetype, state its invariant and "way", and execute the clean $\mathcal{O}(N \log K)$ implementation from memory.

---

## 🧠 1. Core Mental Paradigm of the Domain

The Top-K Elements pattern is a **VIP Nightclub Rope with a Bouncer at the Door** where the club holds strictly $K$ guests, and the bouncer (`heap[0]`) is always the *weakest* VIP currently inside. Imagine trying to track the 3 richest people in a city as a million citizens walk past a window: instead of keeping all 1,000,000 people in a room and sorting them, you put only 3 chairs inside the VIP room and place the poorest of those 3 right at the door (`min_heap[0]`). Whenever a new citizen walks past with more wealth than the person at the door, the door person is kicked out and the newcomer takes a seat in $\mathcal{O}(\log K)$ time; if the newcomer has less wealth, they are ignored in $\mathcal{O}(1)$ time.

Formally, this yields the **Opposite-Heap Gatekeeper Law**: to retain the **Top $K$ Largest** elements, maintain a **Min-Heap of size $K$** (so the smallest of the top $K$ sits at `heap[0]` ready to be evicted); to retain the **Top $K$ Smallest** elements, maintain a **Max-Heap of size $K$** (so the largest of the bottom $K$ sits at `heap[0]` ready to be evicted).

---

## ⚙️ 2. Primitive Operations & Complexity Contract

By bounding the heap length to $K$, every heap operation scales with $\log K$ instead of $\log N$, and auxiliary memory drops to $\mathcal{O}(K)$.

| Operation | Formal Name | What It Does | Complexity Target | Python Equivalent |
| :--- | :--- | :--- | :--- | :--- |
| **Gatekeeper Check** | `threshold-peek` | Compares incoming candidate $x$ against the weakest VIP at `heap[0]`. | $\mathcal{O}(1)$ | `if x > heap[0]:` |
| **Evict & Admit** | `bounded-replace` | Pushes $x$ and evicts `heap[0]` in one sift pass when `len(heap) == k`. | $\mathcal{O}(\log K)$ | `heapq.heappushpop(heap, x)` |
| **Stream Ingest** | `k-bounded-scan` | Processes $N$ stream elements through a size-$K$ gatekeeper heap. | $\mathcal{O}(N \log K)$ | Loop over $N$ items with size-$K$ check |
| **Frequency Count** | `hash-aggregation` | Maps $N$ raw elements to $U$ unique `(item, count)` pairs ($U \le N$). | $\mathcal{O}(N)$ | `collections.Counter(nums)` |
| **Library Helper** | `nlargest` / `nsmallest` | Internal C-loop implementing the size-$K$ gatekeeper heap automatically. | $\mathcal{O}(N \log K)$ | `heapq.nlargest(k, iterable, key=...)` |

---

## 📈 3. Archetype Difficulty & Progression

The progression moves from raw scalar streams to 2-stage hash-frequency aggregation, geometric distance tuples, and lexicographical tie-breaking with custom comparator wrappers.

```text
Title: Domain 2 (Top-K Elements) Archetype Progression
========================================================================================
Complexity
  ▲
  │                                                      [Archetype 4: Multi-Key & Custom __lt__]
  │                                                      Opposite Polarity Tie-Breakers
  │                                                      (LC #692, LC #658)
  │                                                    ▲
  │                              [Archetype 3: Geometric Distance Tuple]
  │                              Max-Heap of (-dist_sq, x, y)
  │                              (LC #973)
  │                            ▲
  │      [Archetype 2: Two-Stage Counter + Gatekeeper]
  │      Counter O(N) -> Min-Heap of (freq, val) O(U log K)
  │      (LC #347, LC #451)
  │    ▲
  │ [Archetype 1: Scalar Size-K Gatekeeper]
  │ Min-Heap of Size K for K-th Largest
  │ (LC #215, LC #703)
  └────┴───────────────────────┴───────────────────────┴───────────────────────────────►
    Phase 1                 Phase 2                 Phase 3                 Phase 4
 (Scalar Top-K)          (Freq Top-K)           (Distance Top-K)      (Custom Comparator)
    Gentle               Gentle-Moderate            Moderate             Steep / Boss
========================================================================================
```

- **Phase 1 — Archetype 1 (Scalar Size-$K$ Gatekeeper):** Lock in the counter-intuitive rule that "Largest $K \implies$ Min-Heap of size $K$" and why `heap[0]` holds the exact $K$-th largest element.
- **Phase 2 — Archetype 2 (Two-Stage Counter + Gatekeeper):** First compress duplicates into a frequency hash map in $\mathcal{O}(N)$ time, then feed `(freq, item)` tuples into a size-$K$ Min-Heap.
- **Phase 3 — Archetype 3 (Geometric Distance Tuple):** Compute squared Euclidean distance $x^2 + y^2$ (skipping `math.sqrt`) and negate it (`-dist_sq`) to keep the $K$ closest points in a Max-Heap.
- **Phase 4 — Archetype 4 (Multi-Key & Custom `__lt__`):** Handle opposing tie-breaker rules (e.g., *highest* frequency, but on ties *lowest* alphabetical word) where simple tuple negation fails on strings.

---

## 🧭 4. 30-Second Decision Tree

```text
Title: Top-K Elements — Prompt-to-Archetype Decision Tree
========================================================================================
What metric defines the "Top K" ranking in the prompt?
│
├─► 1. Raw numerical value ("K-th largest number in array or live stream")?
│      └── YES ──► Archetype 1: Scalar Size-K Min-Heap Gatekeeper (LC #215, LC #703)
│
├─► 2. Occurrence count ("K most frequent numbers/characters") with ANY tie-break order?
│      └── YES ──► Archetype 2: Counter Map + Size-K Min-Heap of (freq, item) (LC #347)
│
├─► 3. Euclidean / Manhattan distance ("K closest points to origin")?
│      └── YES ──► Archetype 3: Size-K Max-Heap of (-dist_sq, x, y) (LC #973)
│
└─► 4. Frequency + Lexicographical string tie-breaker ("K most frequent words, ties
       broken alphabetically a -> z")?
       └── YES ──► Archetype 4: Custom __lt__ Wrapper Class in Size-K Min-Heap (LC #692)
========================================================================================
```

---

## ⚡ 5. Archetype Matrix

| Archetype | Trigger Keywords | Core Invariant & Mechanism | Requirement (Heap Type & Capacity) | Anchor Problems |
| :--- | :--- | :--- | :--- | :--- |
| **1. Scalar Size-$K$ Gatekeeper** | "K-th largest element", "stream of scores", "top $K$ largest". | `len(heap) == K`; `heap[0]` is the smallest of the $K$ largest seen so far ($= K$-th largest overall). | **Min-Heap** of strict capacity $K$. | LC #215, LC #703 |
| **2. Two-Stage Freq Gatekeeper** | "Top $K$ frequent elements", "most common items". | Stage 1: `Counter(nums)` builds `(item, freq)` in $\mathcal{O}(N)$. Stage 2: Size-$K$ Min-Heap keyed by `freq`. | `Counter` dict + **Min-Heap** of `(freq, item)` capped at capacity $K$. | LC #347, LC #451 |
| **3. Geometric Distance Gatekeeper** | "$K$ closest points to origin", "smallest distance". | To keep $K$ *smallest* distances, evict the *largest* distance at `heap[0]` using negated squared distance. | **Max-Heap** of `(-dist_sq, x, y)` capped at capacity $K$. | LC #973 |
| **4. Multi-Key Custom Comparator** | "Top $K$ frequent words", "sorted by frequency then lexicographically". | In a Min-Heap of size $K$, a candidate is "worse" (evicted first) if `freq1 < freq2` OR `(freq1 == freq2 and word1 > word2)`. | **Min-Heap** of custom `WordFreq` objects capped at capacity $K$. | LC #692, LC #658 |

---

## 📐 6. Formula & Invariant Bank (The "Way")

### Archetype 1: Scalar Size-$K$ Gatekeeper (The Opposite-Heap Law)
To find the $K$-th largest element without sorting all $N$ numbers, maintain a Min-Heap $H$ of size at most $K$ so the minimum of the top $K$ elements sits exposed at `H[0]`:

$$\text{If } |H| < K: \quad \text{heappush}(H, x)$$

$$\text{Else if } x > H[0]: \quad \text{heappushpop}(H, x)$$

Invariant: After scanning index $i$, $H$ contains the $K$ largest elements of `nums[0..i]`, and because $H$ is a Min-Heap, the smallest among those $K$ largest elements—namely `H[0]`—is the exact $K$-th largest element.

### Archetype 2: Two-Stage Counter + Gatekeeper
Never push raw duplicate elements directly into a heap to count frequencies; first collapse $N$ elements into $U$ unique keys via a hash map, then filter the $U$ keys through a size-$K$ Min-Heap:

$$\text{Stage 1: } F(x) = \sum_{i=0}^{N-1} \mathbb{I}(\text{nums}[i] == x) \text{ in } \mathcal{O}(N) \implies \text{Stage 2: Push } (F(x), x) \text{ in } \mathcal{O}(U \log K)$$

### Archetype 3: Squared Distance Monotonicity (Skip `sqrt`)
Because the square root function $\sqrt{d}$ is strictly monotonically increasing for all $d \ge 0$, comparing squared Euclidean distances preserves exact ordering while avoiding floating-point precision loss and expensive `sqrt` CPU cycles:

$$\sqrt{x_1^2 + y_1^2} < \sqrt{x_2^2 + y_2^2} \iff x_1^2 + y_1^2 < x_2^2 + y_2^2$$

To maintain the $K$ *closest* (smallest distance) points, store `(-(x*x + y*y), x, y)` in a size-$K$ heap so the farthest of the $K$ points has the most negative value at `heap[0]` and gets evicted first.

### Archetype 4: Dual-Polarity Comparator Inversion (`__lt__`)
When keeping the $K$ best items in a Min-Heap where "better" means **higher** frequency $f$ but **smaller** alphabetical string $w$ (`"a" < "b"`), the Min-Heap root `H[0]` must hold the **worst** of the top $K$ items so it gets popped first:

$$\text{is\_worse}(A, B) \equiv (A.\text{freq} < B.\text{freq}) \lor (A.\text{freq} == B.\text{freq} \land A.\text{word} > B.\text{word})$$

After popping all $K$ items from the Min-Heap (which come out from worst to best), reverse the output list `res[::-1]` to get best-to-worst order.

---

## 🐍 7. Code Templates

### Template 1: Scalar Size-$K$ Min-Heap Gatekeeper (Archetype 1)
```python
import heapq

def find_kth_largest(nums: list[int], k: int) -> int:
    min_heap: list[int] = []
    for x in nums:
        # Invariant: Heap never exceeds size K; min_heap[0] is the K-th largest
        if len(min_heap) < k:
            heapq.heappush(min_heap, x)
        elif x > min_heap[0]:
            heapq.heappushpop(min_heap, x)
    return min_heap[0]
```

### Template 2: Two-Stage Counter + Size-$K$ Min-Heap (Archetype 2)
```python
import heapq
from collections import Counter

def top_k_frequent(nums: list[int], k: int) -> list[int]:
    # Stage 1: O(N) hash aggregation into U unique keys
    counts = Counter(nums)
    min_heap: list[tuple[int, int]] = []

    # Stage 2: O(U log K) gatekeeper filtering by frequency
    for val, freq in counts.items():
        if len(min_heap) < k:
            heapq.heappush(min_heap, (freq, val))
        elif freq > min_heap[0][0]:
            heapq.heappushpop(min_heap, (freq, val))

    return [val for freq, val in min_heap]
```

### Template 3: Geometric Distance Size-$K$ Max-Heap (Archetype 3)
```python
import heapq

def k_closest_points(points: list[list[int]], k: int) -> list[list[int]]:
    max_heap: list[tuple[int, int, int]] = []
    for x, y in points:
        neg_dist_sq = -(x * x + y * y)
        # Invariant: max_heap[0] is the farthest point (most negative dist_sq) among the K closest
        if len(max_heap) < k:
            heapq.heappush(max_heap, (neg_dist_sq, x, y))
        elif neg_dist_sq > max_heap[0][0]:
            heapq.heappushpop(max_heap, (neg_dist_sq, x, y))

    return [[x, y] for _, x, y in max_heap]
```

### Template 4: Custom `__lt__` Wrapper for Opposing Tie-Breakers (Archetype 4)
```python
import heapq
from collections import Counter

class WordEntry:
    def __init__(self, word: str, freq: int) -> None:
        self.word = word
        self.freq = freq

    def __lt__(self, other: "WordEntry") -> bool:
        # Invariant: "Less than" means WORSE so Min-Heap evicts worst item at heap[0]
        if self.freq != other.freq:
            return self.freq < other.freq
        return self.word > other.word  # Alphabetically larger word is worse

def top_k_frequent_words(words: list[str], k: int) -> list[str]:
    counts = Counter(words)
    min_heap: list[WordEntry] = []
    for word, freq in counts.items():
        heapq.heappush(min_heap, WordEntry(word, freq))
        if len(min_heap) > k:
            heapq.heappop(min_heap)
    return [heapq.heappop(min_heap).word for _ in range(len(min_heap))][::-1]
```

---

## 🔬 8. Python Memory Reality

Why use a size-$K$ Min-Heap ($\mathcal{O}(N \log K)$ time, $\mathcal{O}(K)$ memory) instead of pushing all $N$ items into a Max-Heap ($\mathcal{O}(N + K \log N)$ time, $\mathcal{O}(N)$ memory)? In streaming or large-scale environments ($N = 10^8$, $K = 10$), allocating an $N$-element array requires hundreds of megabytes of RAM, whereas a size-$K$ gatekeeper array fits entirely inside a single 64-byte CPU L1 cache line!

```text
Title: Size-K Gatekeeper Memory Footprint vs Full Size-N Heap
========================================================================================
Stream N = 1,000,000 items, K = 3:
Size-K Min-Heap: [ 998 | 999 | 1000 ]  ◄── Strictly 3 slots (24 bytes in L1 cache!)
                    ▲
        Gatekeeper: if incoming x <= 998, branch skips heap entirely in O(1)!

BONUS — Python's `heappushpop(h, x)` vs `heappush` + `heappop`:
- Separate `heappush` + `heappop`: Appends to list (may resize buffer), sifts UP, then sifts DOWN.
- `heappushpop(h, x)`: If x <= h[0], returns x immediately in O(1); else overwrites h[0] = x
  and performs only ONE sift-down pass with ZERO list resizing!
========================================================================================
```

---

## ⚠️ 9. Trap Archive

- **Trap 1: Using a Max-Heap for "Top K Largest" (The Same-Polarity Trap)**
  - **Mistake:** Building a Max-Heap of size $K$ when asked to maintain the $K$ largest elements from a stream.
  - **Why it fails mathematically:** A Max-Heap puts the *largest* element at `heap[0]` and hides the *smallest* of the $K$ elements somewhere in the leaves (indices $\lfloor K/2 \rfloor \dots K-1$). When a new element arrives, you cannot tell in $\mathcal{O}(1)$ whether it beats the weakest member of your top $K$, and popping `heap[0]` evicts your #1 best element instead of your $K$-th worst!
  - **10-second recall fix:** Memorize the **Opposite-Heap Law**: **Top $K$ Largest $\implies$ Min-Heap** (evict smallest at door); **Top $K$ Smallest $\implies$ Max-Heap** (evict largest at door).
- **Trap 2: Pushing `(item, freq)` Instead of `(freq, item)` Into `heapq`**
  - **Mistake:** Pushing `(num, count)` into `min_heap` in LC #347 (Top K Frequent Elements).
  - **Why it fails mathematically:** Python compares tuples lexicographically from index `0` to index `1`. Placing `num` at index `0` causes the heap to order by the *number's value* instead of its *frequency*.
  - **10-second recall fix:** The sorting priority metric (`freq`, `dist`, `cost`) MUST always sit at tuple index `0`: `(priority_metric, payload)`.
- **Trap 3: Trying to Negate Strings `(-freq, -word)` for Lexicographical Tie-Breaking**
  - **Mistake:** Attempting to use a size-$K$ Min-Heap in LC #692 (Top K Frequent Words) by negating the string or using `(-freq, word)` inside a size-$K$ eviction loop.
  - **Why it fails mathematically:** First, `-word` raises `TypeError: bad operand type for unary -: 'str'`. Second, if you push `(-freq, word)` and pop when `len(h) > k`, the Min-Heap evicts the *smallest* `(-freq, word)`—which is the *highest* frequency and *alphabetically first* word (your #1 best answer!).
  - **10-second recall fix:** Either wrap `(word, freq)` in a 8-line custom `__lt__` class for a true $\mathcal{O}(N \log K)$ size-$K$ Min-Heap, or `heapify` all $U$ items as `(-freq, word)` and `heappop` $K$ times in $\mathcal{O}(U + K \log U)$.
- **Trap 4: Using `heapreplace` Without Checking `x > heap[0]`**
  - **Mistake:** Calling `heapq.heapreplace(min_heap, x)` unconditionally once `len(min_heap) == k`.
  - **Why it fails mathematically:** `heapreplace` pops `min_heap[0]` *before* inspecting `x`. If `x < min_heap[0]`, it deletes a valid top-$K$ element and replaces it with a smaller invalid number.
  - **10-second recall fix:** Always use `heapq.heappushpop(min_heap, x)` (which safely checks `if x > min_heap[0]` internally) or guard `heapreplace` with an explicit `if x > min_heap[0]:`.

---

## 📚 10. Domain Problem Library

| # | Problem | LeetCode ID | Workspace File Link | Archetype | 1-Line Mental Model + Key Trap |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **01** | **Kth Largest Element in an Array** | LC #215 | [`code/top_k/01_lc215_kth_largest.rs`](../../code/top_k/01_lc215_kth_largest.rs) | Archetype 1 (Scalar) | Size-$K$ Min-Heap gatekeeper; `min_heap.peek().unwrap().0` holds the $K$-th largest at termination. |
| **02** | **Kth Largest Element in a Stream** | LC #703 | ⏳ `code/top_k_elements/06_lc703_kth_largest_in_stream.py` | Archetype 1 (Scalar) | Persistent size-$K$ Min-Heap in `__init__`; remember initial array in `__init__` can have length $< K$! |
| **03** | **Top K Frequent Elements** | LC #347 | [`code/top_k/02_lc347_top_k_frequent.rs`](../../code/top_k/02_lc347_top_k_frequent.rs) | Archetype 2 (Freq) | Stage 1 `HashMap` in $\mathcal{O}(N)$, Stage 2 Min-Heap of `(Reverse(freq), val)` via `peek_mut` in $\mathcal{O}(U \log K)$. |
| **04** | **K Closest Points to Origin** | LC #973 | [`code/top_k/03_lc973_k_closest_points.rs`](../../code/top_k/03_lc973_k_closest_points.rs) | Archetype 3 (Distance) | 🟢 Mastered | Size-$K$ Max-Heap of `(dist_sq, x, y)` via `peek_mut`; skips float `sqrt` using integer monotonicity. |
| **05** | **Top K Frequent Words** | LC #692 | [`code/top_k/04_lc692_top_k_frequent_words.rs`](../../code/top_k/04_lc692_top_k_frequent_words.rs) | Archetype 4 (Multi-Key) | 🟢 Mastered | Custom `Candidate<'a>` with inverted `Ord` (`freq` inverted, `word` natural ascending on tie) for Min-Heap gatekeeper via `peek_mut`, drained via `while let Some(...) = heap.pop()`. |

---

## 📎 11. Variation Notes Directory

- 🟢 [`01_scalar_gatekeeper.md`](01_scalar_gatekeeper.md) — Opposite-Heap Law, peek-before-push architecture, `peek_mut` single sift-down optimization.
- 🟢 [`02_counter_gatekeeper.md`](02_counter_gatekeeper.md) — Two-stage Hash Counter + Size-$K$ Heap with peek_mut single-sift optimization.
- 🟢 [`03_distance_tuples.md`](03_distance_tuples.md) — Max-Heap minimization, squared integer distance monotonicity, and peek_mut eviction.
- 🟢 [`04_custom_comparator_tie_breaker.md`](04_custom_comparator_tie_breaker.md) — Multi-key custom comparators with opposing polarities, zero-allocation `&'a str` borrowing, and priority drainage.