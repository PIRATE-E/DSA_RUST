# 🧮 Archetype 4 — Cooldown State Machine

> **Domain:** [Domain 1: Heap Fundamentals & Scheduling](README.md)  
> **Master Cheat Sheet:** [Heap Fundamentals & Scheduling Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** Pairing a Max-Heap (for choosing the highest-frequency available task) with a FIFO Cooldown Queue (for sequestering cooling tasks until a time threshold $t + n$).  
> **Anchor Problems:** LeetCode #621 (Task Scheduler), LeetCode #767 (Reorganize String)

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — Task Scheduler (LeetCode 621)](https://youtu.be/s8p8ukTyA2I)** — Dual structure Max-Heap + FIFO Queue state machine walkthrough.

---

## 🌍 1. Physical Metaphor: The Laser Cutter & Cooling Rack

Imagine an industrial laser cutter:
- You have various parts with different production demands (`A: 3, B: 3`).
- Cutting part `A` overheats its specialized toolhead; it must sit on a cooling rack for `n` minutes before it can be cut again.
- A **Max-Heap** always hands you the highest-frequency ready toolhead.
- A **FIFO Queue** acts as the conveyor belt cooling rack, holding `(remaining_count, available_time)`.
- When the clock strikes `available_time`, the cooled toolhead pops off the conveyor and jumps back into the Max-Heap tournament!

---

## 🎯 2. The Dual-Structure Execution Loop

```text
Clock Loop (t = 0, 1, 2, ...):
1. Advance clock: t += 1
2. If Max-Heap has tasks:
   ├── count = heap.pop() - 1
   └── if count > 0:
           cooldown_queue.push_back((count, t + n))
3. Check FIFO Cooldown Queue:
   └── if queue.front().available_time <= t:
           heap.push(queue.pop_front().count)
4. Terminate when both Max-Heap and Cooldown Queue are empty!
```

---

## 🦀 3. Rust Systems & Ergonomics: `VecDeque` + `BinaryHeap`

- **Ring Buffer FIFO Queue:** Use `std::collections::VecDeque<(i32, usize)>` for $O(1)$ push-back and pop-front without reallocation.
- **Direct Frequency Ingestion:**
  ```rust
  use std::collections::{BinaryHeap, VecDeque, HashMap};

  let mut counts = HashMap::new();
  for &t in &tasks {
      *counts.entry(t).or_insert(0) += 1;
  }
  let mut max_heap: BinaryHeap<i32> = counts.into_values().collect();
  let mut cooldown: VecDeque<(i32, usize)> = VecDeque::new();
  ```

---

## ⚠️ 4. Dual Learner Pitfall Archive

### Part A: Algorithmic & Math Pitfalls
- **Cooldown Interval Off-By-One (`t + n` vs `(t + n) + 1`):** When indexing clock ticks starting at $t$, running at tick $t$ with cooldown $n$ requires $n$ intermediate slots. The next execution can only occur at tick $(t + n) + 1$. Setting `ready_time = t + n` violates the cooldown by 1 slot (producing 6 cycles instead of 8 on `['A','A','A','B','B','B']`).
- **Priority Inversion from Mutual Exclusion (`if / else` Queue Checking):** Only checking the cooling queue when the Max-Heap is empty blocks high-frequency cooled tasks from re-entering the heap while lower-frequency filler tasks are still running. Cooled tasks must re-enter the heap immediately so they can compete on priority.
- **Skipping Time Advance via `continue`:** Using `continue` when restocking the heap bypasses the clock increment `time += 1`, distorting the discrete tick simulation.

### Part B: Rust Ergonomic & Compiler Pitfalls
- **Stack-Allocated Frequency Counting:** Using `[0i32; 26]` with ASCII byte math `(ch as u8 - b'A') as usize` completely eliminates the heap-allocation overhead of `HashMap`.
- **Time Representation:** Use `i32` or `usize` consistently for discrete clock ticks to prevent type casting friction between queue tuples and loop comparisons.

---

## 💬 5. Doubts from the Dialogue & Mental Breakthroughs

- **Doubt:** *"Why can't we run from the heap until it's empty, and only check the queue in the `else` branch?"*  
  **Breakthrough:** In greedy scheduling, priority must rule every cycle. If task A (5 remaining) cools down at tick 3, but the heap still has task D (1 remaining), running D just because the heap isn't empty inverts priority and forces massive idle time later. Restocking the heap *before* popping guarantees the globally most urgent task always wins the CPU.

