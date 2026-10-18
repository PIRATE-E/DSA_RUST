# 🔙 Topic 11 — Backtracking

> **Status:** 🔴 Not Started  
> **Mode:** 🎓 Mode B (Full Hybrid Teaching — Core DSA + Rust Systems)  
> **Problems Solved:** 0  

---

## 🌍 Real-World Hook

> "Ever played Sudoku? The strategy of 'try a number, if it doesn't work, erase it and try another' — that IS backtracking."

- **Constraint Solvers** — Sudoku, Crossword generators, SAT solvers
- **Combinatorial Optimization** — Subset selection, permutation generation
- **Chess & AI Games** — MiniMax search trees with alpha-beta pruning

---

## 🎯 Learning Objectives

- [ ] State space tree exploration: Choose → Explore → Unchoose
- [ ] Subsets (Power Set generation)
- [ ] Permutations & Combinations (handling duplicates)
- [ ] Constraint satisfaction: N-Queens, Sudoku Solver
- [ ] Word Search in 2D Grid

---

## 🦀 Rust Ergonomic & Systems Focus

| Rust Concept | Systems Reality & Algorithmic Consequence |
| :--- | :--- |
| **Mutable Re-borrowing (`&mut path`)** | Pass a single mutable buffer `path: &mut Vec<i32>` down the recursion stack (`push()` → recurse → `pop()`). Only clone at the leaf base-case! |
| **Nested `fn` Recursion** | Use nested helper functions rather than recursive closures to avoid complex `&mut` environment capture errors. |

---

## 📂 Folder Structure

```text
11_backtracking/
├── notes/
├── code/
└── README.md
```
