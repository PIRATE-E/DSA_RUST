# 🔤 Topic 8 — Tries (Prefix Trees)

> **Status:** 🔴 Not Started  
> **Mode:** 🎓 Mode B (Full Hybrid Teaching — Core DSA + Rust Systems)  
> **Problems Solved:** 0  

---

## 🌍 Real-World Hook

> "Start typing in Google's search bar — those instant suggestions as you type? That's a Trie (prefix tree) at work, finding all words that share your prefix."

- **Autocomplete & Typeahead** — Search engines, shell completion, IDE code intelligence
- **IP Routing Tables** — Longest prefix matching (LPM) in network hardware
- **Spell Checkers & Dictionaries** — Fast $O(L)$ word existence checking

---

## 🎯 Learning Objectives

- [ ] Trie node design from scratch
- [ ] Insert, search, and starts_with prefix operations in $O(L)$ time
- [ ] Fixed-array children `[Option<Box<TrieNode>>; 26]` vs dynamic `HashMap<char, ...>`
- [ ] Word search in a 2D matrix (Trie + Backtracking pruning)
- [ ] Bitwise Tries (Maximum XOR of two numbers in an array)

---

## 🦀 Rust Ergonomic & Systems Focus

| Rust Concept | Systems Reality & Algorithmic Consequence |
| :--- | :--- |
| **`[Option<Box<TrieNode>>; 26]`** | Fixed-size array avoids all `HashMap` hashing overhead. `Option<Box<T>>` leverages null-pointer optimization (8 bytes per slot). |
| **Byte Offsetting (`b - b'a'`)** | Direct ASCII byte manipulation (`u8`) avoiding expensive multi-byte UTF-8 string decodings. |
| **`Default` Trait Derivation** | Clean `Self::default()` initialization for 26 null children without manual loop initialization. |

---

## 📂 Folder Structure

```text
08_tries/
├── notes/
├── code/
└── README.md
```
