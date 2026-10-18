# 🧩 Topic 9 — Dynamic Programming

> **Status:** 🔴 Not Started  
> **Mode:** 🎓 Mode B (Full Hybrid Teaching — Core DSA + Rust Systems)  
> **Problems Solved:** 0  

---

## 🌍 Real-World Hook

> "Netflix's recommendation engine optimizes which shows to suggest by breaking the problem into smaller overlapping subproblems — that's DP in action."

- **Git Diff & File Alignment** — Longest Common Subsequence (LCS)
- **Auto-Correct & Spell Check** — Edit Distance (Levenshtein distance)
- **Logistics & Resource Allocation** — Knapsack optimization variants

---

## 🎯 Learning Objectives

- [ ] Overlapping subproblems & Optimal substructure identification
- [ ] Top-down recursion + memoization (with `Vec` or `HashMap`)
- [ ] Bottom-up iterative tabulation
- [ ] 1D DP: Climbing Stairs, House Robber, Coin Change, LIS
- [ ] 2D DP: Unique Paths, Longest Common Subsequence, Edit Distance
- [ ] Knapsack variants (0/1 Knapsack, Unbounded Knapsack)
- [ ] Space optimization: Rolling state variables & 2-row toggling

---

## 🦀 Rust Ergonomic & Systems Focus

| Rust Concept | Systems Reality & Algorithmic Consequence |
| :--- | :--- |
| **Flat 1D Vectors (`Vec<i32>`)** | Cache-friendly flat arrays outperform nested vectors (`Vec<Vec<i32>>`) by eliminating double-indirection pointer hops. |
| **`std::mem::swap` & Rolling Buffers** | Space compression down to $O(1)$ or $O(N)$ using zero-cost pointer swaps instead of deep copying. |
| **Sentinel Value Initialization** | `vec![-1; n]` or `vec![usize::MAX; n]` for branch-free initialization without `Option<usize>` footprint. |

---

## 📂 Folder Structure

```text
09_dynamic_programming/
├── notes/
├── code/
└── README.md
```
