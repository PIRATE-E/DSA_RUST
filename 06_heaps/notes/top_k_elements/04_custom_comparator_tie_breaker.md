# 🎯 Top-K Archetype 04: Multi-Key Custom Comparators — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LeetCode #692: Top K Frequent Words](../../code/top_k/04_lc692_top_k_frequent_words.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md) · **Domain Index:** [README.md](README.md)  
> **30-Second Takeaway:** When sorting criteria have opposing polarities (e.g., higher frequency preferred, but alphabetically smaller string preferred on tie), define a custom struct implementing `Ord` to invert one field via `other.field.cmp(&self.field)` or `match`, turning Rust's default Max-Heap into an exact size-$K$ Min-Heap gatekeeper whose root holds the sacrificial lamb.

---

## 📺 1. Recommended Learning Video & Reference Sources
- 🎥 **[NeetCode — Top K Frequent Words (LeetCode 692)](https://youtu.be/cupg3TGIkyc)** — Visualizing why opposite tie-breaker polarities break naive tuple negation and require custom comparator logic.
- 📖 **[Rust std::cmp::Ord Documentation](https://doc.rust-lang.org/std/cmp/trait.Ord.html)** — Formal contract for total orderings, `Ordering::then_with`, and equivalence relations.
- 📖 **[Rust std::collections::BinaryHeap Documentation](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html)** — Internal max-heap mechanics, `.peek_mut()` RAII guard, and why `.iter()` does NOT yield sorted elements.

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### 🏢 Real-World Systems Hook: Trending Search Engine Autocomplete & Log Aggregators
In high-throughput search engines (e.g., Google or Elasticsearch) or real-time log analytics, search terms are aggregated over sliding windows. When presenting the top 10 trending search queries, terms with the highest query frequency must be displayed first. However, if two breaking queries have the exact same count (e.g., `"rust"` and `"ruby"` both queried 10,000 times), the UI layout contract requires deterministic alphabetical ordering (`"ruby"` before `"rust"`). Streaming millions of queries cannot afford to sort the entire vocabulary; it requires an online size-$K$ gatekeeper with opposing multi-key polarities.

### 🏛️ The Physical Metaphor: The College Admissions Board
Imagine an elite university program admitting exactly $K$ students:
- **Primary Metric (Score):** Higher exam score is strictly preferred.
- **Tie-Breaker Metric (Household Income / Need):** On score ties, lower income (or earlier application date) is preferred.
- **The Gatekeeper Door:** To maintain the winning cohort of size $K$, the committee keeps the **vulnerable applicant** at the doorway (the student with the lowest score, or on tie, the student with higher income). When a new applicant knocks, they only enter if they outperform that doorway student. When admissions close, students are admitted in reverse order of vulnerability.

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Condition | Action | Time Complexity | Structural Invariant Enforced |
|---|---|---|---|
| `heap.len() < k` | `heap.push(candidate)` | $\mathcal{O}(\log K)$ | Gatekeeper cohort has unfilled capacity; admit candidate unconditionally. |
| `heap.len() == k && candidate <= root` | Reject immediately ($\mathcal{O}(1)$ skip) | $\mathcal{O}(1)$ | Candidate is less desirable than (or equal to) the weakest VIP; cannot enter top-$K$. |
| `heap.len() == k && candidate > root` | In-place root replace via `peek_mut` | $\mathcal{O}(\log K)$ | Candidate is more desirable; evicts weakest VIP and sifts down to restore weakest at root. |
| Post-Stream Drainage | `while let Some(c) = heap.pop()` followed by `reverse()` | $\mathcal{O}(K \log K)$ | Draining pops weakest to strongest; `reverse()` yields descending frequency with alphabetical tie order. |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Structure | Type & Ownership | Lifetime Scope | Purpose & Ergonomic Rationale |
|---|---|---|---|
| `words` | `Vec<String>` (Owner) | Full function | Backing store holding owned UTF-8 strings. |
| `freq_word_map` | `HashMap<&'a str, i32>` | Borrowed `'a` from `&words` | **Zero heap allocation:** keys borrow slices `&str` directly from `words`. |
| `Candidate<'a>` | `struct { freq: i32, word: &'a str }` | Borrowed `'a` | Lightweight 16-byte stack frame (`usize` + 8-byte pointer + 8-byte len). |
| `max_heap` | `BinaryHeap<Candidate<'a>>` | Bounded to size $K$ | Cache-local contiguous `Vec` buffer holding at most $K$ candidate slices. |
| `peak_candidate` | `PeekMut<'_, Candidate<'a>>` | Scoped block | RAII guard that sifts down only upon drop if inner value was mutated. |
| `word_list` | `Vec<String>` (Owner) | Return value | Allocates exactly $K$ owned strings at the very end during priority extraction. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
=============================================================================
STAGE 1: ZERO-ALLOCATION FREQUENCY MAP (BORROWED &str KEYS)
=============================================================================
words: ["the", "day", "is", "sunny", "the", "the", "the", "sunny", "is", "is"]

  words[0] ("the") ──┐
  words[1] ("day") ──┼──► HashMap<&str, i32>:
  words[2] ("is")  ──┘      "the"   ──► 4
                            "is"    ──► 3
                            "sunny" ──► 2
                            "day"   ──► 1

=============================================================================
STAGE 2: SIZE-K GATEKEEPER WITH INVERTED ORD (K = 4)
=============================================================================
Desirability: Higher freq is BETTER; on tie, alphabetically SMALLER is BETTER.
Heap Root:   Holds the LEAST desirable candidate (Sacrificial Lamb).

In Candidate's Ord:
  - Lower freq  ──► Greater (sits at top of Max-Heap)
  - Larger word ──► Greater (sits at top of Max-Heap)

1. Insert "the" (4)   ──► Heap: ["the"(4)]
2. Insert "day" (1)   ──► Heap: ["day"(1), "the"(4)]             (Root = "day", lowest freq)
3. Insert "is" (3)    ──► Heap: ["day"(1), "the"(4), "is"(3)]
4. Insert "sunny" (2) ──► Heap: ["day"(1), "sunny"(2), "is"(3), "the"(4)] (Full K=4)

=============================================================================
STAGE 3: EXTRACTION DRAINAGE (heap.pop() vs heap.iter())
=============================================================================
⚠️ FAULT LINE: heap.iter() yields raw array indices [0, 1, 2, 3] (ARBITRARY BRANCH ORDER)!
   Iterating slice: ["day", "sunny", "is", "the"] ──► Reverse: ["the", "is", "sunny", "day"] (Accidental!)
   On other trees, siblings across branches are unsorted!

✔ CORRECT PRIORITY DRAINAGE:
   Pop 1: "day"   (freq 1)  (Weakest VIP)
   Pop 2: "sunny" (freq 2)
   Pop 3: "is"    (freq 3)
   Pop 4: "the"   (freq 4)  (Strongest VIP)
   Vector after pops: ["day", "sunny", "is", "the"]
   After reverse():   ["the", "is", "sunny", "day"] ✔
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

#[derive(PartialEq, Eq)]
pub struct Candidate<'a> {
    pub freq: i32,
    pub word: &'a str,
}

// RUST MANTRA: "Invert frequency to put weakest on top; preserve natural word order to put largest on top."
impl<'a> Ord for Candidate<'a> {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.freq.cmp(&other.freq) {
            // Natural word comparison: "banana".cmp("apple") == Greater (sits at root to be evicted!)
            Ordering::Equal => self.word.cmp(other.word),
            // Inverted frequency: 1.cmp(4) == Less -> inverted to Greater (sits at root to be evicted!)
            Ordering::Greater => Ordering::Less,
            Ordering::Less => Ordering::Greater,
        }
    }
}

impl<'a> PartialOrd for Candidate<'a> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top_k_frequent(words: Vec<String>, k: i32) -> Vec<String> {
    let k = k as usize;

    // Stage 1: Zero-copy frequency counting
    let mut freq_map = HashMap::<&str, i32>::new();
    for word in &words {
        *freq_map.entry(word.as_str()).or_insert(0) += 1;
    }

    // Stage 2: Size-K Min-Heap gatekeeper
    let mut min_heap = BinaryHeap::<Candidate>::with_capacity(k);

    for (word, freq) in freq_map {
        if min_heap.len() < k {
            min_heap.push(Candidate { freq, word });
        } else {
            // Check root without taking mutable lock if newcomer cannot beat it
            let peak = min_heap.peek().unwrap();
            let is_better = freq > peak.freq || (freq == peak.freq && word < peak.word);
            if is_better {
                let mut root = min_heap.peek_mut().unwrap();
                *root = Candidate { freq, word }; // Single sift-down on drop
            }
        }
    }

    // Stage 3: Drain in priority order
    let mut result = Vec::with_capacity(k);
    while let Some(candidate) = min_heap.pop() {
        result.push(candidate.word.to_string());
    }
    result.reverse();
    result
}
```

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

### Q1: Why did `max_heap.iter().map(...).collect()` pass TC-01 and TC-03, but fail TC-02, TC-04, and TC-05?
**Answer:** A `BinaryHeap`'s internal storage is a flat array representing a complete binary tree. The only invariant the heap maintains is parent-child superiority (`heap[parent] >= heap[child]`). There is **zero ordering guarantee between sibling nodes or across different subtrees**. Calling `.iter()` simply walks array indices $0, 1, 2, \dots$ in breadth-first tree layout. In small heaps ($K \le 2$), the array happened to look sorted, but for larger trees ($K \ge 3$), sibling nodes appeared out of order. **A heap is not a sorted list; only `pop()` drains elements in true priority order.**

### Q2: Why did writing `pair.0 >= peak_candidate.word` cause TC-04 to return `["a", "c"]` instead of `["a", "b"]`?
**Answer:** Alphabetical tie-breaking requires that alphabetically *smaller* words have *higher* priority (`"apple"` beats `"banana"`). When comparing a newcomer to the root candidate, the newcomer should only evict the root if the newcomer is *strictly smaller* (`<`). Writing `>=` meant that if the root held `"b"` and the newcomer was `"c"`, `"c" >= "b"` was true, so the worse word `"c"` evicted the better word `"b"`.

### Q3: Why borrow `&'a str` instead of owning `String` inside `Candidate`?
**Answer:** `words` is passed by value or reference and lives for the entire function scope. Storing `String` in `HashMap` and `BinaryHeap` would require cloning every unique word into heap-allocated string buffers. Storing `&'a str` creates lightweight 16-byte references directly into the input strings, eliminating all heap allocations until the final `Vec<String>` output is constructed.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
- **The Pythonic String Negation Fallacy (`-word`):** In Python, numbers can be negated (`-freq`) to invert min/max heaps, but strings cannot (`-'word'` raises `TypeError`). Attempting naive `(-freq, word)` in a Min-Heap flips the frequency but leaves the word polarity inverted relative to the gatekeeper condition, evicting the best words instead of the worst.
- **The Tie-Breaker Direction Trap (`>=` vs `<`):** When maximizing frequency, newcomer beats root if `freq > root.freq`. But for lexicographical rank, smaller is better, so newcomer beats root if `word < root.word`. Mixing up the inequality operator in the tie-breaker branch silently favors alphabetically later words.

### Part B — Rust Ergonomic & Compiler Pitfalls
- **`heap.iter()` Traversal Illusion:** Assuming `.iter()` yields priority order. Rust's `BinaryHeap::iter()` returns an iterator over the underlying `&[T]` slice in arbitrary heap layout. Always drain via `while let Some(x) = heap.pop()`.
- **`PeekMut` Unconditional Mutex Lock:** Calling `heap.peek_mut().unwrap()` before checking if the newcomer is actually better forces Rust's `PeekMut` guard to run its `Drop` implementation (triggering an unnecessary `sift_down(0)`). Check `heap.peek()` with an immutable borrow first, and only call `peek_mut()` inside the replacement block.

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **Time Complexity:**
  - Stage 1 (Frequency Tally): $\mathcal{O}(N \cdot L)$ where $N$ is total word count and $L$ is average string length.
  - Stage 2 (Size-$K$ Gatekeeper): $\mathcal{O}(U \log K \cdot L)$ where $U$ is unique word count ($U \le N$). At most $K$ elements are kept in the heap, so each sift-down takes $\mathcal{O}(\log K)$ string comparisons.
  - Stage 3 (Drainage & Reversal): $\mathcal{O}(K \log K \cdot L + K)$.
  - **Total Time:** $\mathcal{O}(N \cdot L + U \log K \cdot L)$ — strictly optimal compared to full sorting $\mathcal{O}(N \log N \cdot L)$.
- **Space Complexity:**
  - $\mathcal{O}(U)$ auxiliary memory for the `HashMap<&str, i32>` pointers.
  - $\mathcal{O}(K)$ for the `BinaryHeap<Candidate>`.
  - **Zero extra string allocations** until the final output `Vec<String>`.

### CPython vs. Rust Systems Reality
| Metric | CPython (`heapq` + `Counter`) | Idiomatic Rust (`BinaryHeap` + Borrowed `&str`) |
|---|---|---|
| **Key Storage** | Every word wrapped in a full `PyASCIIObject` / `PyUnicodeObject` (48–80 bytes overhead per string). | Unboxed 16-byte `&'a str` fat pointer `(ptr, len)` pointing into input buffer. |
| **Heap Node Overhead** | `PyTupleObject` holding pointers to `PyLongObject` and `PyUnicodeObject` (multiple pointer indirections). | Contiguous unboxed `Candidate` elements in a single `Vec` allocation with 100% cache locality. |
| **Comparator Cost** | Dynamic method dispatch to Python `__lt__` bytecode on every heap sift comparison. | Inlined compile-time monomorphized `Ord::cmp` assembly with direct branch instructions. |
| **Observed Benchmark** | ~500–1200 µs on 10,000 words. | **5–10 µs** across all test suites via Rich TUI harness. |

---

## 🔗 9. Related Variations & Next Frontier Links
- 🟢 **Top-K Sibling Variations:**
  - [01_scalar_gatekeeper.md](01_scalar_gatekeeper.md) — Scalar Size-$K$ Gatekeeper (LC #215)
  - [02_counter_gatekeeper.md](02_counter_gatekeeper.md) — Two-Stage Counter + Gatekeeper (LC #347)
  - [03_distance_tuples.md](03_distance_tuples.md) — Geometric Distance Tuples (LC #973)
- 🧭 **Master References:**
  - [Top-K Elements Master Cheat Sheet](cheat_sheet.md)
  - [Domain 2 Index README](README.md)
  - [Topic 06 Master Dashboard](../../README.md)
- 🚀 **Next Frontier:**
  - [Domain 3: Two Heaps (Streaming Median)](../two_heaps/README.md) — LeetCode #295 (Find Median from Data Stream)
