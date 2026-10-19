# 🎯 Two Heaps Archetype 02: Dual-Constraint Lock/Unlock — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LeetCode #502: IPO](../../code/two_heaps/02_lc502_ipo.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md) · **Domain Index:** [README.md](README.md)  
> **30-Second Takeaway:** When items possess an entry barrier (qualification threshold) alongside an independent reward metric, coordinate two priority queues with orthogonal orderings: a Min-Heap (or sorted array) ordered by barrier to unlock affordable items in $\mathcal{O}(1)$, flowing unidirectionally into a Max-Heap ordered by reward for greedy $\mathcal{O}(\log N)$ dispatch.

---

## 📺 1. Recommended Learning Video & Reference Sources
- 🎥 **[NeetCode — IPO (LeetCode 502)](https://youtu.be/1IUzNJ6TPDQ)** — Why dual-metric constraints cannot be solved with a single heap and require unidirectional unlocking.
- 📖 **[Rust std::cmp::Reverse Documentation](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)** — Tuple wrapping `(Reverse(capital), profit)` for composite priority queues.
- 📖 **[Rust Slice `.sort_unstable_by_key` Documentation](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable_by_key)** — High-performance contiguous sorting as a zero-overhead alternative to an initial Min-Heap.

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### 🏢 Real-World Systems Hook: Venture Capital Syndicates & Cloud Spot Instances
In financial venture syndicates and automated cloud spot instance allocation:
1. **The Entry Barrier ($c_i$):** Cloud workloads require a minimum reserve compute cluster before provisioning.
2. **The Reward ($p_i$):** Once launched, each workload generates streaming revenue or yields pure throughput profit.
3. **Monotonic Budget Growth:** As workloads complete, profits are reinvested into the available capital pool $W$, unlocking more expensive high-tier workloads that were previously out of reach.

Rescanning thousands of server instances on every scheduling cycle costs $\mathcal{O}(K \cdot N)$ ($10^{10}$ operations), causing scheduler stall. A dual-heap pipeline drains newly affordable instances into an active dispatch queue in amortized $\mathcal{O}(N \log N)$ total time.

### 🏛️ The Physical Metaphor: The RPG Video Game Quest Tree
Imagine an RPG hero with an Adventure Level ($W$):
- **The Locked Guild Board (Min-Heap):** Quests are categorized strictly by required level (Level 1, Level 5, Level 50). The quest with the lowest level requirement sits right at the front.
- **The Active Quest Log (Max-Heap):** When the hero reaches Level 5, all quests requiring Level $\le 5$ are torn from the guild board and dumped into the hero's active log.
- **Greedy Pick:** The hero doesn't care what level the active quests required; they greedily pick the quest that awards the **highest XP / Gold (Profit)**! Completing it boosts their level, unlocking even higher-level quests from the waiting guild board.

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Phase / Condition | Target Condition | Action / State Transition | Invariant Enforced |
|---|---|---|---|
| **Locked Pool** | `capital[i] > W` | Stays in Min-Heap `(Reverse(c), p)` (or unvisited in sorted array). | Cannot attempt unaffordable projects. |
| **Unlock Phase** | `capital[i] <= W` | Pop from Min-Heap ──► Push `p` into Max-Heap. | Monotonicity: once affordable, stays affordable forever. |
| **Greedy Dispatch** | `max_profit_heap.is_empty() == false` | Pop max profit `p` ──► $W \mathrel{+}= p$. | Greedily maximizes capital gain at turn $t$. |
| **Early Termination** | `max_profit_heap.is_empty() == true` | `break` early. | Prevents wasted iterations when budget is exhausted. |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Collection | Ownership & Type | Lifetime Scope | Ergonomic & Performance Rationale |
|---|---|---|---|
| `capital`, `profits` | `Vec<i32>` (Consumed) | Function entry | Input vectors zipped into pairs without clone. |
| `min_capital_heap` | `BinaryHeap<(Reverse<i32>, i32)>` | Outer function | Min-Heap ordered by capital barrier via `Reverse`. |
| `max_profit_heap` | `BinaryHeap<i32>` | Outer function | Standard Max-Heap buffering profits of all currently affordable projects. |
| `w` | `mut i32` (Scalar) | Outer function | Monotonically increasing accumulator tracking current net worth. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: The Unidirectional Lock/Unlock Flow (TC-01: K=2, W=0, profits=[1,2,3], capital=[0,1,1])
=============================================================================
INITIAL STATE:
  Capital W = 0, K = 2
  Locked Min-Heap:   [ (cap 0, prof 1), (cap 1, prof 2), (cap 1, prof 3) ]
  Unlocked Max-Heap: [ ]

ROUND 1:
  Step 1 (Sweep):
    - Peek Locked: cap 0 <= W (0 <= 0) ✔ ──► Pop (cap 0, prof 1) ──► Push prof 1 to Max-Heap
    - Peek Locked: cap 1 <= W (1 <= 0) ❌ ──► Break sweep!
    Locked Min-Heap:   [ (cap 1, prof 2), (cap 1, prof 3) ]
    Unlocked Max-Heap: [ 1 ]

  Step 2 (Greedy Pick):
    - Pop Max-Heap: prof = 1
    - New Capital W = 0 + 1 = 1!

ROUND 2:
  Step 1 (Sweep):
    - Peek Locked: cap 1 <= W (1 <= 1) ✔ ──► Pop (cap 1, prof 2) ──► Push prof 2 to Max-Heap
    - Peek Locked: cap 1 <= W (1 <= 1) ✔ ──► Pop (cap 1, prof 3) ──► Push prof 3 to Max-Heap
    Locked Min-Heap:   [ ]
    Unlocked Max-Heap: [ 3, 2 ]

  Step 2 (Greedy Pick):
    - Pop Max-Heap: prof = 3
    - New Capital W = 1 + 3 = 4!

TERMINATION:
  Completed K = 2 rounds.
  Final Maximized Capital = 4 ✔
=============================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    // RUST MANTRA: "Min-Heap guards entry cost; Max-Heap harvests top profit."
    pub fn find_maximized_capital(k: i32, mut w: i32, profits: Vec<i32>, capital: Vec<i32>) -> i32 {
        // Locked Pool: Min-Heap of (Reverse(capital), profit)
        let mut min_capital_heap = BinaryHeap::<(Reverse<i32>, i32)>::with_capacity(capital.len());
        for (&c, &p) in capital.iter().zip(profits.iter()) {
            min_capital_heap.push((Reverse(c), p));
        }

        // Unlocked Pool: Standard Max-Heap of affordable profits
        let mut max_profit_heap = BinaryHeap::<i32>::new();

        // RUST MANTRA: "0..k runs exactly K turns; break early if wallet cannot unlock."
        for _ in 0..k {
            // Sweep all newly affordable projects into the profit pool
            while let Some(&(Reverse(c), p)) = min_capital_heap.peek() {
                if c <= w {
                    min_capital_heap.pop();
                    max_profit_heap.push(p);
                } else {
                    break;
                }
            }

            // Greedily book the highest available profit
            if let Some(best_profit) = max_profit_heap.pop() {
                w += best_profit;
            } else {
                // Out of affordable options — stop early
                break;
            }
        }

        w
    }
}
```

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

### Q1: Why did changing `for i in 0..=k` to `for _ in 0..k` (or `1..=k`) fix TC-01 and TC-05?
**Answer:** In Rust, `0..=k` is an *inclusive* range containing $k + 1$ integers ($0, 1, \dots, k$). When $k = 2$, `0..=k` executed for $i = 0$, $i = 1$, and $i = 2$—picking **three** projects instead of at most **two**! For $k$ turns, always write `0..k` (exclusive) or `1..=k` (inclusive from 1 to $k$).

### Q2: Is using a Min-Heap faster or slower than sorting a `Vec<(i32, i32)>` once?
**Answer:** Asymptotically, both take $\mathcal{O}(N \log N + K \log N)$. However, sorting a contiguous `Vec<(i32, i32)>` with `.sort_unstable_by_key(|&(c, _)| c)` has superior L1/L2 CPU cache locality because it sorts elements in a flat array once, followed by a monotonic pointer scan `while idx < n && projects[idx].0 <= w`. A Min-Heap incurs repeated pointer indirection and sift overhead during initialization. However, the Two-Heaps pattern generalizes to online streaming environments where new projects arrive dynamically!

### Q3: Why does `w` never decrease? Does starting a project cost capital?
**Answer:** In LeetCode #502, `capital[i]` represents a *qualification requirement*, NOT an expenditure. Furthermore, `profits[i]` is *pure net profit* ($profits[i] \ge 0$). Finishing a project yields $W_{new} = W_{old} + profits[i] \ge W_{old}$. Because capital is monotonically non-decreasing, projects flow in one direction only (Locked $\to$ Unlocked) and never re-lock.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls
- **The Inclusive Range Over-Pick Trap (`0..=k`):** Writing `0..=k` permits the algorithm to book $K + 1$ profits instead of $K$. When $K < N$, this illegally inflates total capital.
- **The Stalled Wallet Spin Trap:** Forgetting to `break` when `max_profit_heap.is_empty()`. If your current capital cannot afford any remaining projects, continuing the loop spins pointlessly until $K$ exhausts. Always exit early on `None`.

### Part B — Rust Ergonomic & Compiler Pitfalls
- **Tuple Destructuring with `Reverse` in `peek()`:** `min_capital_heap.peek()` returns `Option<&(Reverse<i32>, i32)>`. Destructuring `Some(&(Reverse(c), p))` borrows the integers cleanly without moving them out of the heap before the `if c <= w` gate.
- **Array Preallocation:** Initializing `BinaryHeap::with_capacity(capital.len())` prevents dynamic heap buffer reallocations during the initial bulk ingestion.

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### Complexity Derivation
- **Time Complexity:**
  - Ingestion: Pushing $N$ projects into `min_capital_heap` takes $\mathcal{O}(N \log N)$ (or $\mathcal{O}(N)$ if Floyd's build is used).
  - Unlocking: Each project is popped from `min_capital_heap` and pushed to `max_profit_heap` **at most once** across all rounds $\implies \mathcal{O}(N \log N)$ total.
  - Dispatch: At most $K$ pops from `max_profit_heap` $\implies \mathcal{O}(K \log N)$.
  - **Total Time:** $\mathcal{O}(N \log N + K \log N)$ — strictly sub-millisecond, orders of magnitude faster than naive rescanning $\mathcal{O}(K \cdot N)$.
- **Space Complexity:** $\mathcal{O}(N)$ contiguous memory holding the $N$ project tuples across both heaps.

### CPython vs. Rust Systems Reality
| Metric | CPython (`heapq` with tuples) | Idiomatic Rust (`BinaryHeap` + `Reverse`) |
|---|---|---|
| **Tuple Representation** | `PyTupleObject` containing two pointers to `PyLongObject` (24 bytes per integer + 48 bytes per tuple = ~96 bytes per pair). | Contiguous 8-byte unboxed stack frame `(Reverse(i32), i32)` packed directly in cache line. |
| **Heap Sifting Overhead** | Python dynamic bytecode evaluation on every tuple comparison during `heappop`. | Inlined compile-time monomorphized `cmp` assembly with direct CPU register comparisons. |
| **Observed Benchmark** | ~150–400 µs on 10,000 projects. | **2–6 µs** across all test suites via Rich TUI harness. |

---

## 🔗 9. Related Variations & Next Frontier Links
- 🟢 **Two Heaps Family:**
  - [01_append_only_streaming_median.md](01_append_only_streaming_median.md) — LC #295 (Streaming Median)
  - [02_dual_constraint_lock_unlock.md](02_dual_constraint_lock_unlock.md) — LC #502 (Current Mastered Certificate)
  - ⏳ [03_sliding_window_lazy_deletion.md](03_sliding_window_lazy_deletion.md) — LC #480 (Sliding Window Median)
- 🧭 **Master References:**
  - [Two Heaps Master Cheat Sheet](cheat_sheet.md)
  - [Domain 3 Index README](README.md)
  - [Topic 06 Master Dashboard](../../README.md)
