# 💰 Topic 10 — Greedy Algorithms

> **Status:** 🔴 Not Started  
> **Mode:** 🎓 Mode B (Full Hybrid Teaching — Core DSA + Rust Systems)  
> **Problems Solved:** 0  

---

## 🌍 Real-World Hook

> "File compression (ZIP, GZIP) uses Huffman coding — a greedy algorithm that assigns shorter codes to more frequent characters, making your files smaller."

- **Huffman Compression** — Frequency-weighted prefix trees
- **Activity Scheduling** — Meeting room allocation with interval scheduling
- **Network Cabling** — Kruskal's / Prim's Minimum Spanning Tree

---

## 🎯 Learning Objectives

- [ ] Greedy choice property & when local optimal yields global optimal
- [ ] Identifying Greedy vs Dynamic Programming boundaries
- [ ] Interval scheduling, interval merging, non-overlapping intervals
- [ ] Jump Game variants & Gas Station round-trip
- [ ] Two-pointer / Two-heap greedy scheduling

---

## 🦀 Rust Ergonomic & Systems Focus

| Rust Concept | Systems Reality & Algorithmic Consequence |
| :--- | :--- |
| **`.sort_unstable_by_key()`** | Prefer unstable sort on primitive tuples/intervals: faster, $O(1)$ auxiliary memory, zero heap allocations. |
| **In-Place Mutation** | Modifying intervals directly in a mutable slice (`&mut [Vec<i32>]`) without generating cloned output vectors. |

---

## 📂 Folder Structure

```text
10_greedy/
├── notes/
├── code/
└── README.md
```
