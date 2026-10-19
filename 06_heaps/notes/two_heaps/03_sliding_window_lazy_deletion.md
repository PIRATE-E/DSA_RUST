# 🎯 Two Heaps Archetype 03: Sliding Window Median & Lazy Tombstone Deletion — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LeetCode #480: Sliding Window Median](../../code/two_heaps/03_lc480_sliding_window_median.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md) · **Domain Index:** [README.md](README.md)  
> **30-Second Takeaway:** Track medians across an actively sliding window by pairing two opposing heaps (`BinaryHeap<i32>` and `BinaryHeap<Reverse<i32>>`) with a frequency tombstone map (`HashMap<i32, i32>`). Instead of costly $\mathcal{O}(K)$ arbitrary deletions, mark outgoing elements as dead and steer rebalancing via a virtual signed `balance: i32` delta, pruning dead roots lazily in $\mathcal{O}(\log K)$ only when they bubble to `peek()`.

---

## 📺 1. Recommended Learning Video & Reference Sources
- 🎥 **[NeetCode — Sliding Window Median (LeetCode 480)](https://youtu.be/itmhHWdUsek)** — Visualizing the two-heap sliding window and lazy tombstone removal.
- 📖 **[Rust std::collections::BinaryHeap Documentation](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html)** — Why `BinaryHeap` lacks an arbitrary-element deletion method and how lazy deletion preserves $\mathcal{O}(\log N)$ push/pop amortized efficiency.
- 📖 **[Rust std::collections::hash_map::Entry API](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html)** — Idiomatic zero-cost tombstone counter updates via `*tracker.entry(val).or_insert(0) += 1`.

---

## 🌍 2. Real-World Software Hook & Physical Metaphor

### 🏢 Real-World Systems Hook: Real-Time Audio Streaming & Network Jitter Attenuation
In VoIP applications (e.g., Discord, Zoom) and real-time audio drivers (PulseAudio, PipeWire), audio packets arrive over UDP with variable packet delay (jitter). A jitter buffer maintains a sliding window of the last $K$ packet arrival intervals (e.g., $K = 100$ packets) to calculate the median latency. Using the median instead of the arithmetic mean filters out extreme network spikes without skewing the playback delay. Because audio frames arrive every 10–20 ms, re-sorting the window on every packet ($\mathcal{O}(K \log K)$) wastes battery and drops frames. Dual heaps with lazy tombstone deletion update the window median in $\mathcal{O}(\log K)$ time and nanosecond latencies.

### 🏛️ The Physical Metaphor: The Hotel Reservation Desk & The Bounty Ledger
Imagine a high-end luxury resort with two concierge desks:
- **Left Desk (Max-Heap):** Holds guest cards with budget room numbers (lower 50%). The highest budget guest stands at the counter (`peek()`).
- **Right Desk (Min-Heap):** Holds guest cards with VIP penthouse numbers (upper 50%). The lowest penthouse guest stands at the counter (`peek()`).
- When a guest checks out of the resort before their card reaches the front counter, the concierge does **not** search through thousands of file boxes to rip up their card (that would take $\mathcal{O}(K)$ hours).
- Instead, the concierge jots their name on a **Bounty Hit-List (`tracker_evict`)** on the counter wall!
- When that guest's card naturally bubbles up to the front counter during a service request, the concierge glances at the hit-list: *"Ah, this guest already checked out!"*—tears the card up into the trash bin (`heap.pop()`), decrements the hit-list bounty, and checks the next guest!

---

## ⚖️ 3. The Dual Invariant Matrix

### 3.1 Algorithmic Target Matrix

| Invariant / Operation | Exact Mathematical Condition | State Transition & Action | Why It Matters |
|---|---|---|---|
| **Partition Ordering** | $\max(\text{Left}) \le \min(\text{Right})$ | If $x \le \text{Left.peek()}$, route to $\text{Left}$; else route to $\text{Right}$. | Ensures the lower half never contains elements greater than the upper half. |
| **Active Window Cardinality** | $N_{\text{alive}} = K$ | Exactly 1 element expires (`nums[i-k]`) and 1 arrives (`nums[i]`) per slide. | True window size is fixed at $K$ regardless of buried dead zombies. |
| **Virtual Balance Equilibrium** | $\text{balance} \in \{0, 1\}$ | Net difference in *living* elements: $\text{balance} = L_{\text{alive}} - R_{\text{alive}}$. | `heap.len()` is a lie (counts zombies); `balance` guarantees exact midpoint partitions. |
| **Rebalance Transfer** | If $\text{balance} < 0 \implies L \leftarrow R$<br>If $\text{balance} > 1 \implies L \rightarrow R$ | Move exactly 1 root between heaps; adjust `balance` by $\pm 2$. | Restores equilibrium in $\mathcal{O}(\log K)$ with at most a single transfer per window step. |
| **Root Cleanliness (Lazy Prune)** | $\text{tracker}[\text{Left.peek()}] = 0 \land \text{tracker}[\text{Right.peek()}] = 0$ | While root count $\ge 1$, `pop()` and decrement `tracker`. | Guarantees the roots exposed for median calculation are 100% living window elements. |
| **Odd Median ($K \text{ is odd}$)** | $K \pmod 2 \ne 0$ | Return `*leftmax_heap.peek().unwrap() as f64`. | The lone midpoint element sits at Left's root. |
| **Even Median ($K \text{ is even}$)** | $K \pmod 2 = 0$ | Return `(*left as f64 + right.0 as f64) / 2.0`. | Midpoint is the average of both front-facing roots. Cast to `f64` first prevents overflow! |

### 3.2 Rust Ownership & Borrowing Matrix

| Variable / Construct | Type & Ownership | Lifetime Scope | Purpose & Ergonomic Rationale |
|---|---|---|---|
| `leftmax_heap` | `BinaryHeap<i32>` (Owner) | Function lifetime | Max-Heap storing lower 50% values (contiguous buffer, zero indirection). |
| `rightmin_heap` | `BinaryHeap<Reverse<i32>>` (Owner) | Function lifetime | Zero-cost Min-Heap storing upper 50% inverted via `Reverse<T>`. |
| `tracker_evict` | `HashMap<i32, i32>` (Owner) | Function lifetime | Frequency tombstone counter: maps expired value $\to$ count of pending deletions owed. |
| `balance` | `i32` (Scalar Value) | Loop lifetime | Signed net shift tracking disparity between living elements in Left vs Right. |
| `out_going` | `i32` (Copy) | Step iteration | Number exiting the window: `*nums.index(inx - k)`. |
| `in_coming` | `i32` (Copy) | Step iteration | Number entering the window: `*nums.index(inx)`. |
| `Reverse(val).0` | `i32` (Extracted primitive) | Temporary | Unboxes inner integer without cloning or allocation. |

---

## 🔬 4. Visual ASCII Execution & Memory Trace

```text
Title: Complete Sliding Window Lifecycle with Lazy Deletion & Virtual Balance
==================================================================================================
Array: [ 1,  3, -1, -3,  5,  3,  6,  7 ],  K = 3

1. PRIMING PHASE (0..k): Insert initial 3 elements [1, 3, -1]
   Cascade Push:
     • Insert 1  ──► Left: [1],   Right: []
     • Insert 3  ──► Left: [1],   Right: [3]
     • Insert -1 ──► Left: [1, -1], Right: [3]
   Median (Odd K=3): Left.peek() = 1.0. medians = [1.0]

2. SLIDING WINDOW STEP: inx = 3 (Window shifts to [3, -1, -3])
   ───────────────────────────────────────────────────────────────────────────────────────────────
   Step A: Identify Exiting & Entering Elements
     • out_going = nums[3 - 3] = nums[0] = 1
     • in_coming = nums[3] = -3

   Step B: Register Bounty at TOP of Iteration
     • tracker_evict[1] += 1  (Bounty placed: "We owe 1 deletion of value 1")

   Step C: Adjust Virtual Balance for out_going
     • out_going (1) <= Left.peek() (1) ──► Came from Left half!
     • balance: 1 ──► balance -= 1 ──► balance = 0

   Step D: Insert in_coming & Adjust Virtual Balance
     • in_coming (-3) <= Left.peek() (1) ──► Enters Left half!
     • leftmax_heap.push(-3)
     • balance: 0 ──► balance += 1 ──► balance = 1

   Step E: Balance Check
     • balance = 1 (Within valid range [0..=1]!) No inter-heap transfer needed.

   Step F: Lazy Eviction of Dead Roots (Tombstone Purge)
     • Left.peek() is 1. Is 1 in tracker_evict? YES (count = 1).
     • Action: leftmax_heap.pop() ──► Pops 1!
     • tracker_evict[1] drops to 0.
     • Left.peek() is now -1. Is -1 in tracker_evict? NO.
     • Right.peek() is 3. Is 3 in tracker_evict? NO.
     • Purge complete!

   Step G: Read Valid Median
     • K=3 is odd ──► Left.peek() = -1.0
     • medians = [1.0, -1.0] (Matches exact truth!)
==================================================================================================
```

---

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown

```rust
// ============================================================================
// THE 4-STEP SLIDING WINDOW MEDIAN PATTERN (LC #480)
// ============================================================================
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::ops::Index;

pub fn median_sliding_window(nums: Vec<i32>, k: i32) -> Vec<f64> {
    let mut leftmax_heap: BinaryHeap<i32> = BinaryHeap::new();
    let mut rightmin_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    let mut tracker_evict: HashMap<i32, i32> = HashMap::new();
    let mut medians_res: Vec<f64> = Vec::new();
    let mut balance = 0;

    // 1. PRIME INITIAL WINDOW [0..k]
    for i in 0..k as usize {
        let val = *nums.index(i);
        leftmax_heap.push(val);
        balance += 1;
        rightmin_heap.push(Reverse(leftmax_heap.pop().unwrap()));
        balance -= 2;

        if rightmin_heap.len() > leftmax_heap.len() {
            leftmax_heap.push(rightmin_heap.pop().unwrap().0);
            balance += 2;
        }
    }

    // 2. RECORD FIRST MEDIAN
    if k % 2 != 0 {
        medians_res.push(*leftmax_heap.peek().unwrap() as f64);
    } else {
        let val = (*leftmax_heap.peek().unwrap() as f64
            + rightmin_heap.peek().unwrap().0 as f64)
            / 2.0;
        medians_res.push(val);
    }

    // 3. SLIDE WINDOW ACROSS REMAINDER OF ARRAY
    for inx in k as usize..nums.len() {
        let in_coming = *nums.index(inx);
        let out_going = *nums.index(inx - k as usize);

        // Step A: Mark bounty at the VERY TOP of the step
        *tracker_evict.entry(out_going).or_insert(0) += 1;

        // Step B: Adjust virtual balance for out_going
        if out_going <= *leftmax_heap.peek().unwrap() {
            balance -= 1;
        } else {
            balance += 1;
        }

        // Step C: Push in_coming into appropriate partition
        if in_coming <= *leftmax_heap.peek().unwrap() {
            leftmax_heap.push(in_coming);
            balance += 1;
        } else {
            rightmin_heap.push(Reverse(in_coming));
            balance -= 1;
        }

        // Step D: Rebalance the heaps based on balance tilt
        if balance < 0 {
            leftmax_heap.push(rightmin_heap.pop().unwrap().0);
            balance += 2;
        } else if balance > 1 {
            rightmin_heap.push(Reverse(leftmax_heap.pop().unwrap()));
            balance -= 2;
        }

        // Step E: Lazy Eviction — Purge Dead Roots
        while let Some(_evicted) = {
            if leftmax_heap
                .peek()
                .map_or(false, |val| *tracker_evict.get(val).unwrap_or(&0) >= 1)
            {
                let val = leftmax_heap.pop().unwrap();
                *tracker_evict.get_mut(&val).unwrap() -= 1;
                Some(val)
            } else if rightmin_heap
                .peek()
                .map_or(false, |val| *tracker_evict.get(&val.0).unwrap_or(&0) >= 1)
            {
                let val = rightmin_heap.pop().unwrap().0;
                *tracker_evict.get_mut(&val).unwrap() -= 1;
                Some(val)
            } else {
                None
            }
        } {}

        // Step F: Read valid median from clean roots
        if k % 2 != 0 {
            medians_res.push(*leftmax_heap.peek().unwrap() as f64);
        } else {
            let val = (*leftmax_heap.peek().unwrap() as f64
                + rightmin_heap.peek().unwrap().0 as f64)
                / 2.0;
            medians_res.push(val);
        }
    }

    medians_res
}
```

### 🧩 Rust Mantra Breakdown

1. **`*tracker_evict.entry(val).or_insert(0) += 1`:**
   *Plain-English Mantra:* "Borrow entry once; insert zero if absent; increment value in-place."  
   *What breaks without it:* Using `if tracker.contains_key(&val)` followed by `tracker.insert()` performs two hash table lookups instead of one.
2. **`map_or(false, |val| ...)`:**
   *Plain-English Mantra:* "Transform Option<&T> with predicate, defaulting safely to false on None."  
   *What breaks without it:* Nested `match` or `if let` blocks create unwieldy indentation and borrow-checker conflicts.
3. **`(*left as f64 + right.0 as f64) / 2.0`:**
   *Plain-English Mantra:* "Cast both integers to f64 before summation to kill arithmetic overflow."  
   *What breaks without it:* `(left + right.0) as f64` causes immediate debug-mode panic on `i32::MAX + i32::MAX`.

---

## 💬 6. Doubts from the Dialogue (Q&A Log)

### Q1: Why did marking the bounty at the bottom of the loop cause an off-by-one window corruption?
**Learner Doubt:** *"I thought I should mark the outgoing element at the end of the loop after finishing the window. Why did you say it must be at the very top?"*  
**Resolution:** In `for inx in k..nums.len()`, index `inx` represents the element **entering** the new window $[inx - k + 1 \dots inx]$. That means `nums[inx - k]` has **already fallen off** the back of this new window! If you place the bounty at the bottom of the loop body, you compute the median on Line 480 while the outgoing element is still treated as an active, living member of the window! Placing the bounty at the very top ensures the eviction checks and balance accounting reflect the active window *before* the median is recorded.

### Q2: Why is using `leftmax_heap.len()` and `rightmin_heap.len()` to balance fatal under lazy deletion?
**Learner Doubt:** *"In LC #295, we balanced using `if right.len() > left.len()`. Why does that fail here?"*  
**Resolution:** In LC #295, elements only arrive; none ever leave. In LC #480, outgoing elements stay physically inside the heap buffer as "buried zombies" until they happen to rise to the root. Therefore, `heap.len()` measures $(\text{Living}) + (\text{Zombies})$. If Left has 2 living elements + 5 zombies (`len = 7`) and Right has 4 living elements + 0 zombies (`len = 4`), `left.len() > right.len()` (7 > 4) is **a lie**! Left actually has fewer living elements than Right! Balancing with `len()` causes catastrophic heap skew. We must track net movement using a virtual `balance: i32`.

### Q3: Why did `leftmax_heap` end up with 0 elements during the priming loop?
**Learner Doubt:** *"I wrote `if leftmax_heap.len() > rightmin_heap.len()`, but then line 420 panicked on None unwrap. Why?"*  
**Resolution:** Look at the cascade push:
```rust
leftmax_heap.push(in_coming);
rightmin_heap.push(Reverse(leftmax_heap.pop().unwrap())); // Left now has 0 elements!
if leftmax_heap.len() > rightmin_heap.len() { ... }       // 0 > 1 is FALSE!
```
Every element was pushed to Left, immediately popped to Right, and because the condition checked `left > right` (which was 0 > 1 = False), elements were **never pulled back to Left**! Inverting the check to `if rightmin_heap.len() > leftmax_heap.len()` immediately pulls the midpoint element back into Left, guaranteeing Left holds $(k+1)/2$ elements and Right holds $k/2$.

### Q4: Why did TC-02 fail when my algorithm was actually correct?
**Learner Doubt:** *"My output was [2.5, 2.5, 3.0, 2.5, 2.5, 2.5], but the harness reported that index 1 expected 3.0. Why did my code disagree with the test case?"*  
**Resolution:** For `nums = [1, 2, 3, 4, 2, 3, 1, 4, 2]`, `k = 4`:
- Window 0 (`[1, 2, 3, 4]`): sorted `[1, 2, 3, 4]`, centers 2 and 3 $\to (2+3)/2 = 2.5$.
- Window 1 (`[2, 3, 4, 2]`): sorted `[2, 2, 3, 4]`, centers 2 and 3 $\to (2+3)/2 = 2.5$.
- Window 2 (`[3, 4, 2, 3]`): sorted `[2, 3, 3, 4]`, centers 3 and 3 $\to (3+3)/2 = 3.0$.
The test harness had a human typo at index 1 (`3.0` was written at index 1 instead of index 2). Your algorithm was 100% mathematically correct! When the harness typo was fixed, all 6/6 tests passed instantly.

---

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)

### Part A — Algorithmic & Math Pitfalls

| # | What Was Tried | Why It Failed on Edge Case | The Invariant Fix |
|---|---|---|---|
| **A1** | Checking `(left.len() + right.len()).is_multiple_of(2)` to decide odd vs even median | Buried zombies bloat `total_len`. If $K=4$ (even) and heaps hold 3 zombies, `total_len = 7` (odd), reading a single root instead of averaging | Check `k % 2 == 0` exclusively! Window size $K$ is invariant and never changes |
| **A2** | Placing tombstone bounty at the bottom of iteration `inx` | Median of window $[inx - k + 1 \dots inx]$ is computed before `nums[inx - k]` is marked dead, producing a 1-window off-by-one delay | Register the tombstone bounty at the **very top** of iteration `inx` before any eviction or median read |
| **A3** | Evaluating `left.len() - right.len() > 1` on Rust `usize` | When `right.len() > left.len()`, `left.len() - right.len()` produces unsigned integer underflow and panics in debug mode | Addition safety: `left.len() > right.len() + 1` |
| **A4** | Adding `(a + b) as f64 / 2.0` on two `i32::MAX` inputs | `i32::MAX + i32::MAX` overflows 32-bit signed integer (`2147483647 + 2147483647 = -2`) before cast | Cast both operands to `f64` *before* addition: `(a as f64 + b as f64) / 2.0` |

### Part B — Rust Ergonomic & Compiler Pitfalls

| # | Exact Error / Symptom | Why the Compiler / Runtime Complained | The 10-Second Rust Mantra Fix |
|---|---|---|---|
| **B1** | `called Option::unwrap() on a None value` at line 420 | Priming loop cascade inverted condition drained `leftmax_heap` to 0 elements | Always balance from the heavier heap: `if right.len() > left.len() { left.push(right.pop().unwrap().0); }` |
| **B2** | Corrupted median values despite compiling cleanly | `heap.len()` was used to balance heaps polluted with tombstone zombies | Track net transfer via a signed `balance: i32` scalar and transfer at most 1 element per step |
| **B3** | Unnecessary heap allocations when storing indices in hash map | Storing `inx: usize` in `tracker` fails on duplicate values and wastes memory | The tombstone tracker must be a **frequency counter** `HashMap<i32, i32>`, not an index map |

---

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality

### ⏱️ Algorithmic Complexity

- **Time Complexity:**
  - Priming window $[0..k]$: $\mathcal{O}(K \log K)$ across $K$ cascade pushes.
  - Sliding across remaining $N - K$ windows: Each window step performs $\mathcal{O}(1)$ hash map updates, $\mathcal{O}(\log K)$ heap insertions, at most one $\mathcal{O}(\log K)$ rebalance transfer, and amortized $\mathcal{O}(\log K)$ root purges.
  - Total Time: $\mathcal{O}(N \log K)$.
- **Space Complexity:**
  - `leftmax_heap` and `rightmin_heap`: Store at most $\mathcal{O}(N)$ elements total (living + pending zombies).
  - `tracker_evict`: Stores at most $\mathcal{O}(K)$ unique expired elements.
  - Total Space: $\mathcal{O}(N)$ auxiliary memory.

### 🐍 CPython vs. 🦀 Rust Systems Reality

| Dimension | Python (`heapq` + `dict`) | Rust (`BinaryHeap` + `HashMap`) | Systems Rationale |
|---|---|---|---|
| **Memory Buffer** | Array of 8-byte `PyObject*` pointers to heap-allocated `PyLongObject` structs | Contiguous unboxed `Vec<i32>` buffer | Rust elements live inline in cache lines; Python incurs pointer chasing and cache misses on every sift. |
| **Min-Heap Construction** | Negates integer values manually (`-val`) on push and pop | Zero-cost `Reverse<i32>` wrapper | `Reverse<T>` inverts `Ord` at compile time with 0 runtime instruction overhead. |
| **Hash Map Performance** | Python `dict` with SipHash-1-3 | Rust `std::collections::HashMap` with SipHash 1-3 | Both provide $\mathcal{O}(1)$ average lookups; Rust's `Entry` API avoids duplicate hashing lookups. |
| **Benchmark Runtime** | ~250–500 ms on LeetCode | **~10–25 µs** per window suite in local TUI benchmark | Rust eliminates GC overhead, boxed integer wrappers, and Python bytecode interpretation. |

---

## 🔗 9. Related Variations & Next Frontier Links

- 🟢 [Archetype 01: Append-Only Streaming Median (LC #295)](01_append_only_streaming_median.md) — The foundation of Two Heaps Hourglass Equilibrium without deletion.
- 🟢 [Archetype 02: Dual-Constraint Lock/Unlock (LC #502 IPO)](02_dual_constraint_lock_unlock.md) — Pairing qualification barriers with greedy reward harvesting.
- 🗺️ [Domain 3: Two Heaps Master Cheat Sheet](cheat_sheet.md) — Complete 12-section reference war chest for all 3 Two Heaps archetypes.
- 🚀 **Next Frontier — Domain 4: K-Way Merge:**
  - [LC #23: Merge k Sorted Lists](../../code/k_way_merge/01_lc23_merge_k_sorted_lists.rs) — Multi-lane tollbooth merging using frontier tuples.
