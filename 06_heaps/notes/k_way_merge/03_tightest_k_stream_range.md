# 🧮 K-Way Merge Archetype 3 — Tightest K-Stream Range

> **Domain:** [Domain 4: K-Way Merge](README.md)  
> **Master Cheat Sheet:** [K-Way Merge Master Cheat Sheet](cheat_sheet.md)  
> **Core Concept:** Finding the smallest closed interval $[a, b]$ that includes at least one number from each of $K$ sorted lists by pairing a Min-Heap frontier with a running maximum tracker.  
> **Anchor Problems:** LeetCode #632 (Smallest Range Covering Elements from K Lists)

---

## 📺 Recommended Learning Video Sources
- 🎥 **[NeetCode — Smallest Range Covering Elements from K Lists (LeetCode 632)](https://youtu.be/Fqal25ZgEDo)** — Min-Heap frontier with dynamic range span calculation.

---

## 🌍 1. Physical Metaphor: The Elastic Rubber Band

Imagine holding an elastic band that must stretch across at least one peg in each of $K$ vertical rows:
- The bottom peg sets the floor (`min_heap.peek()`).
- The highest peg sets the ceiling (`current_max`).
- To shrink the band, you can only move the *lowest* peg upward to its next position in its row, keeping track of the tightest span $[a, b]$ observed!

---

## 🎯 2. Frontier Invariant & Span Minimization

```text
At every step:
1. curr_min = heap.peek().val
2. span = curr_max - curr_min
3. If span < best_span:
       best_range = [curr_min, curr_max]
4. Pop curr_min and advance that stream's pointer.
5. If that stream is exhausted, TERMINATE! (Because no future window can cover all K streams).
```
