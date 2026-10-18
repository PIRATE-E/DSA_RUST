# 🔍 Topic 12 — Sorting & Searching

> **Status:** 🔴 Not Started  
> **Mode:** 🎓 Mode B (Full Hybrid Teaching — Core DSA + Rust Systems)  
> **Problems Solved:** 0  

---

## 🌍 Real-World Hook

> "Databases use B-Tree indexes + binary search to find your record among millions of rows in milliseconds. Git bisect uses binary search through commits to pinpoint bugs."

- **Database Indexing** — B-Trees & $O(\log N)$ binary search lookup
- **Git Bisect** — Automated regression root-cause isolation
- **E-Commerce Search Engines** — Ranked multi-key sorting pipelines

---

## 🎯 Learning Objectives

- [ ] Divide & Conquer sorting: Merge Sort (stable) vs Quick Sort (in-place)
- [ ] Non-comparison sorts: Counting Sort, Radix Sort
- [ ] Binary Search Master Templates (Closed `[L, R]` vs Half-Open `[L, R)`)
- [ ] Finding boundaries: First Occurrence, Last Occurrence, Insertion Point
- [ ] Search in Rotated Sorted Array & Peak Finding
- [ ] Binary Search on Solution Space (Capacity planning, allocation minimums)

---

## 🦀 Rust Ergonomic & Systems Focus

| Rust Concept | Systems Reality & Algorithmic Consequence |
| :--- | :--- |
| **`usize` Underflow Trap** | In Rust, `mid - 1` panics with arithmetic underflow when `mid == 0`! Use `mid.checked_sub(1)` or half-open intervals `[left, right)`. |
| **Overflow-Proof Mid Calculation** | Calculate mid via `left + (right - left) / 2` to prevent overflow bugs. |
| **Built-in Standard Methods** | Leverage slice intrinsics: `.binary_search()`, `.partition_point()`, and `.sort_unstable()`. |

---

## 📂 Folder Structure

```text
12_sorting_searching/
├── notes/
├── code/
└── README.md
```
