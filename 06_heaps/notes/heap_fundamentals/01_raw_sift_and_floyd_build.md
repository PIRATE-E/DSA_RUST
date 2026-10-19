# 🧮 Archetype 1 — Raw Sift & Floyd Bottom-Up Build

> **Domain:** [Domain 1: Heap Fundamentals & Scheduling](README.md)  
> **Master Cheat Sheet:** [Heap Fundamentals & Scheduling Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** Building a binary heap from absolute scratch in Rust using a flat `Vec<T>` with zero pointer indirection.  
> **Anchor Implementation:** `code/heap_fundamentals/01_scratch_heap.rs`

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — Heap / Priority Queue Data Structure](https://youtu.be/t0Cq6tVNRBA)** — Visualizing array representation, complete binary tree properties, and sift up/down.
- 🎥 **[Abdul Bari — Heap - Heap Sort - Heapify](https://youtu.be/HqPJF2L5h9U)** — Mathematical derivation of Floyd's $\mathcal{O}(N)$ build heap.

---

## 🌍 1. Physical Metaphor: The Company Org Chart in a Single Row of Cubicles

Imagine a company where the CEO sits at desk `0`. Every manager at desk `i` has two direct reports sitting at desk `2i + 1` (left) and `2i + 2` (right).  
- When a new intern is hired, they sit at the very end of the row (`push` to tail) and **sift up** (bubble up) by comparing seniority with their manager until they reach their proper rung.
- When the CEO retires, the intern at the end of the row temporarily takes desk `0` and **sifts down** (trickles down) by swapping with their most senior subordinate until company hierarchy is restored.

---

## 🎯 2. Complete Binary Tree Arithmetic Invariants

```text
Index Arithmetic (0-indexed):
├── Left Child:   2 * i + 1
├── Right Child:  2 * i + 2
└── Parent:       (i - 1) / 2    (where i > 0)
```

### The Leaf Node Boundary Formula
For any array of length $N$:
- **Internal (Non-Leaf) Nodes:** indices $0 \dots \lfloor N/2 \rfloor - 1$
- **Leaf Nodes (Zero Children):** indices $\lfloor N/2 \rfloor \dots N - 1$

This boundary is the exact foundation of Floyd's $\mathcal{O}(N)$ `heapify` algorithm: leaves already satisfy the heap property trivially, so we only need to sift down internal nodes from $\lfloor N/2 \rfloor - 1$ down to $0$!

---

## 🦀 3. Rust Systems & Memory Layout

```text
Stack Frame (Vec<T>):                 Heap Buffer (Contiguous, Cache-Hot):
┌─────────────────────────┐          ┌──────┬──────┬──────┬──────┬──────┐
│ ptr  ─────────────────────────────►│ A[0] │ A[1] │ A[2] │ A[3] │ A[4] │
│ cap: usize              │          └──────┴──────┴──────┴──────┴──────┘
│ len: usize              │
└─────────────────────────┘
```

- **Zero-Allocation Tree:** Unlike `Option<Rc<RefCell<TreeNode>>>`, every node lives sequentially in memory. L1/L2 prefetchers read consecutive elements with zero pointer chasing.
- **In-Place Mutation:** Node swaps occur via `arr.swap(i, parent)` without moving or cloning elements.
- **Safe Root Parent Guard:** In Rust, `(0usize).checked_sub(1)` prevents underflow panics when checking if index `0` has a parent.

---

## ⚠️ 4. Dual Learner Pitfall Archive

### Part A: Algorithmic & Math Pitfalls
- **Over-Constrained Loop Boundary Suppressing Execution:** Writing `while idx > 0 && idx < self.data.len() - 1` inside `sift_up`. When `push()` appends an element at index `len - 1` and calls `sift_up(len - 1)`, the check `(len - 1) < (len - 1)` is immediately `false` on the very first iteration, completely suppressing the upward ascent and leaving the array un-heapified! In `sift_up`, `idx` only ever decreases toward `0`, so `while idx > 0` is the only boundary guard required.
- **Off-by-one in Sift-Down Child Selection:** When right child index is out of bounds (`2i + 2 >= len`), only the left child is a candidate. Attempting to access the right child panics with out-of-bounds index.
- **Top-Down vs Bottom-Up Build Confusion:** Repeated `push()` calls take $\mathcal{O}(N \log N)$ time ($\sum_{i=1}^N \log i$). Floyd's bottom-up `sift_down` loop takes $\mathcal{O}(N)$ time.

### Part B: Rust Ergonomic & Compiler Pitfalls
- **`usize` Subtraction Underflow on Intermediate Variables:** Calculating `let mut idx = (ln / 2) - 1;` before a loop panics when `ln == 0` or `1` because `0usize - 1` triggers an integer overflow panic. Always prefer range iterators like `for idx in (0..ln / 2).rev()` which naturally evaluate to empty ranges when `ln < 2`.
- **`usize` Subtraction Underflow (`E0000 / panic`):** `(i - 1) / 2` when `i == 0` causes a runtime arithmetic underflow in debug mode. Always guard with `while i > 0`.
- **Borrow Checker Conflict During Sifting:** Mutably indexing `self.data[i]` while comparing `self.data[parent]` can trigger borrow conflicts if attempted through references. Use `self.data.swap(i, parent)` which is built into the standard slice API.

---

## 💬 5. Doubts from the Dialogue & Mental Breakthroughs

- **Doubt:** *"Why did Test 4 (Floyd's Heapify) pass while Test 2 (Push) failed?"*  
  **Breakthrough:** Floyd's build calls `sift_down` directly on internal nodes from bottom to top. The `sift_down` algorithm was completely correct! Push failed exclusively because `sift_up` had an extra `idx < len - 1` check that short-circuited before running, proving that the algorithmic intuition for heap down-sifting was rock solid from the start.

