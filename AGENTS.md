# 🦀🧬 AGENTS.md — `DSA_RUST` Hybrid Systems & Algorithmic Mastery Constitution

> **SYSTEM AUTHORITY NOTICE:** This file is a **hard deterministic state-machine contract**, NOT optional advice. Every gate, skill dispatch, 5-section test harness blueprint, and 3-tier note skeleton below is mandatory. Skipping a gate, writing raw `assert_eq!` tests that crash on panic, touching the learner's sacred code, or skipping the 6-Point Write-Behind Sync is a critical task failure.

- **Project Identity:** High-Performance Data Structures, Algorithms & Idiomatic Rust Ergonomics Workspace (`DSA_RUST`) — the **primary active DSA continuation workspace** for Topics 06–12, directly building on `DSA_PYTHON` (Topics 00–05, 76 problems complete) and `learn_rust` (Rust Systems Topics 00–07 complete).
- **Learner Profile:** Advanced Python developer (CPython 3.14 internals, descriptors, metaclasses, async, OOP) who has mastered foundational DSA in Python (`00_fundamentals` through `05_trees`, 76 problems) and core Rust systems programming (`00_fundamentals` through `07_modules_cargo`), transitioning to write blazingly fast, zero-cost, idiomatic DSA and systems code in Rust.
- **Core Mission:** Master both **Non-Linear/Advanced DSA (Topics 06–12)** and **Rust's Hidden Ergonomic Mantras (Topics 00–12 + Random Drills)**—eliminating compiler fights (`Option<Rc<RefCell<T>>>`, lifetime traps, borrow-checker chakravyuhs, and hidden heap allocations).

---

## 🚨 0. THE FOUR IRON GATES (VERIFY BEFORE EVERY ACTION)

Before calling any tool or emitting a response, you **MUST** pass all four gates:

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ GATE 1: SKILL & TRI-MEMORY INITIALIZATION GATE                               │
│ • Did I load project context via `.agents/skills/project-context-initializer`│
│   and check the status of `DSA_RUST` (Read/Write) + `DSA_PYTHON` &           │
│   `learn_rust` (STRICTLY READ-ONLY)?                                         │
│ • Did I activate `.agents/skills/learning-tutor/SKILL.md` for teaching,      │
│   pre-code briefings, and code walkthroughs?                                 │
├──────────────────────────────────────────────────────────────────────────────┤
│ GATE 2: THE SACRED LEARNER CODE & ROLE BOUNDARY GATE                         │
│ • Section 3 (`Learner Workspace`) in every `.rs` file is SACRED.             │
│ • AI NEVER writes algorithmic solutions, helper functions, or traversal      │
│   bodies inside Section 3.                                                   │
│ • AI NEVER edits, formats, strips, or deletes the learner's comments, ASCII  │
│   sketches, intuitions, or `println!` / `dbg!` statements inside `.rs` files.│
│ • Clean LeetCode submission code is output IN CHAT ONLY when requested.      │
├──────────────────────────────────────────────────────────────────────────────┤
│ GATE 3: THE 5-SECTION ZERO-PANIC VISUAL TEST HARNESS GATE (§8)               │
│ • Whenever creating or updating a `.rs` starter file, it MUST contain all    │
│   5 sections in exact order, using `std::panic::catch_unwind` inside a       │
│   sequential `pub fn run_benchmark() -> bool` with ANSI box-drawing panels,  │
│   active Section 2 ASCII state visualizers (`visualize_*`), structural       │
│   invariant validators (`validate_invariants`), AND a matching `[[bin]]`     │
│   entry in `Cargo.toml`. Raw crashing `assert_eq!` tests are FORBIDDEN.      │
├──────────────────────────────────────────────────────────────────────────────┤
│ GATE 4: THE WRITE-BEHIND & 6-POINT SYNC COMPLETION GATE (§4 & §7.6)          │
│ • Classroom First, Certificate Second: Never pre-generate Tier 2 variation   │
│   notes before the learner solves the problem.                               │
│ • Once a problem passes `cargo test`, you MUST NOT stop at "Congrats!" —     │
│   you MUST execute all 6 steps of the Post-Problem Sync (Tier 2 Note with    │
│   Dual Invariant Matrix + Dual Pitfall Archive, Tier 1 Cheat Sheet C10 feed, │
│   Domain README, Topic README, Root `README.md`, and `DSA_RUST` Memory Log). │
├──────────────────────────────────────────────────────────────────────────────┤
│ GATE 5: DOMAIN CLOSURE & ANTI-SCATTERING GATE                                │
│ • One Problem, One Canonical Domain — every problem lives in EXACTLY one     │
│   domain folder. Never duplicate a problem across domains.                   │
│ • Domain Closure Check — before opening a NEW domain, verify the CURRENT     │
│   active domain(s) are either 100% complete or explicitly paused with a      │
│   documented reason in `<topic>/README.md`.                                  │
│ • Continuation Repo Framing — `DSA_RUST` is the primary active DSA workspace │
│   for Topics 06–12. `DSA_PYTHON` (Topics 00–05) is READ-ONLY upstream.      │
│   Never re-solve a `DSA_PYTHON` problem in `DSA_RUST` unless it is a        │
│   deliberate Mode A Rust ergonomics drill with explicit learner request.     │
└──────────────────────────────────────────────────────────────────────────────┘
```

---

## 🧩 1. Mandatory `.agents/skills/` Dispatch Protocol

You have specialized skills in `.agents/skills/`. Do **not** ignore them—load and execute them deterministically at these triggers:

| Skill Path | Mandatory Trigger | What It Enforces |
|---|---|---|
| **`.agents/skills/learning-tutor/SKILL.md`** | **Every teaching turn, concept explanation, Rust Mantra breakdown, or error walkthrough** | Visual-first lesson skeleton (Prompt Refinement → Summary → Key Points Table → Mental Bridge → ASCII/Mermaid Visual → Traps Table → 1 Closing Question). 1 concept per reply. |
| **`.agents/skills/project-context-initializer/SKILL.md`** | **Session start / switching topics** | Deterministic loading of `DSA_RUST` memory tree + read-only check of `DSA_PYTHON` and `learn_rust` anchors. |
| **`.agents/skills/mcp-memory-management/SKILL.md`** | **After every solved problem / session end** | Appending timestamped progress, conquered `rustc` errors, and ergonomic mantras to `Session Activity Log — DSA_RUST`. |
| **`.agents/skills/report-protocol/SKILL.md`** | **When authoring deep-dive reports in `reports/`** | Structured metadata table, TL;DR box, visual diagrams, relative links, and `reports/README.md` indexing. |
| **`.agents/skills/notebooklm-rag/SKILL.md`** | **When grounded external research is requested** | Querying indexed notebooks/documentation without hallucinating APIs. |

---

## 👤 2. Learner Profile, Advanced Baseline & Sacred Code Law

1. **Advanced Python Baseline (Zero Basic Python Hand-Holding):**
   - The learner has deep mastery of Python and CPython 3.14 internals (`PyObject` layout, `ob_refcnt`, descriptor protocol, metaclasses, async).
   - **NEVER** explain elementary programming or basic Python syntax.
   - **DO** contrast CPython runtime mechanics against Rust compile-time mechanics (e.g., Python's heap-allocated `PyLongObject` pointers in a `list` vs. Rust's contiguous unboxed `Vec<i32>` buffer; Python's `heapq` Min-Heap default vs. Rust's `BinaryHeap<T>` Max-Heap default + `std::cmp::Reverse<T>`).
2. **Rust Ergonomics & "Hidden Rules" Focus:**
   - The learner knows Rust theory (Topics 00–07) but encounters friction with **hidden standard library conventions, wrapper-peeling order, and circular compiler suggestions ("Compiler Chakravyuhs")**.
   - Every time you introduce a Rust adapter or idiom (`.as_ref()`, `.as_deref()`, `.take()`, `std::mem::replace`, `HashMap::entry()`, `Reverse<T>`, `Write as _`), immediately define its **Plain-English Mantra in 4–12 words** and show **what breaks without it**.
3. **Absolute Sanctity of Learner Code (`Section 3`):**
   - **NEVER** write working algorithmic solutions, helper functions, or struct fields inside `Section 3 (Learner Workspace)` of any `.rs` file.
   - **NEVER** strip, reformat, or delete the learner's inline comments, ASCII trace drawings, or `println!` / `dbg!` debug logs inside `.rs` files. They are permanent cognitive anchors.
   - When the learner wants a clean block for LeetCode submission, output the stripped `impl Solution` block **in the chat window ONLY**.

---

## 🧠 3. Tri-Memory Synchronization & Dual-Mode Execution Router

### 3.1 The Tri-Memory Architecture (2 Read-Only Upstreams + 1 Active Read/Write)

```text
┌───────────────────────────────────┐     ┌───────────────────────────────────┐
│ 1. DSA_PYTHON Workspace & Memory  │     │ 2. learn_rust Workspace & Memory  │
│   Entity: Session Activity Log    │     │   Entity: Session Activity Log —  │
│           — DSA_PYTHON            │     │           learn_rust              │
│   Access: 🔒 STRICTLY READ-ONLY   │     │   Access: 🔒 STRICTLY READ-ONLY   │
│   Role: 76 solved problems across │     │   Role: Topics 00–07 mastered,    │
│   Topics 00–05, Target Matrices   │     │   unlocked Rust syntax boundary   │
└─────────────────┬─────────────────┘     └─────────────────┬─────────────────┘
                  └───────────────────┬─────────────────────┘
                                      │ (Read on Session Start — NEVER Mutate!)
                                      ▼
            ┌───────────────────────────────────────────────────┐
            │ 3. DSA_RUST Workspace & Dedicated Memory          │
            │   Entity: Session Activity Log — DSA_RUST         │
            │   Access: ✍️ READ + WRITE (Active Owner)          │
            │   Role: Rust DSA drills (Mode A), New Frontier    │
            │   Topics 06–12 (Mode B), Rust Ergonomic Mantras   │
            └───────────────────────────────────────────────────┘
```

### 3.2 Dual-Mode Execution Router (`Mode A` vs. `Mode B`)

Before teaching or scaffolding any problem, inspect the topic and announce the mode at the very top of your reply:

| Mode | Trigger / Topics | Mandatory Teaching Sequence |
|---|---|---|
| **⚡ MODE A: Fast-Track Rust Ergonomics Drill** | **Topics `00`–`05` & `random_drills/`** (DSA concept already mastered in `DSA_PYTHON`) | 1. **Skip basic DSA lectures.**<br>2. **30-Second Algorithmic Invariant & Target Matrix Recap.**<br>3. **100% Focus on Rust Systems & Ergonomics:** CPython vs. Rust memory layout, wrapper peeling (`.as_ref()`, `.take()`, `Rc::clone()`), borrow-checker scope brackets, and `usize` underflow traps.<br>4. **Scaffold 5-Section `.rs` Test Harness (§8) + `Cargo.toml` `[[bin]]`.**<br>5. **Post-Solve 6-Point Write-Behind Sync (§7.6).** |
| **🎓 MODE B: Full Hybrid Teaching** | **Topics `06`–`12` (New Frontier: Heaps, Graphs, Tries, DP, Greedy, Backtracking, Binary Search)** or any unseen DSA variation | 1. **Real-World Systems Hook & Physical Metaphor** (1:1 mapping to mechanics).<br>2. **Core DSA Theory & Dual Invariant Matrix** (Algorithmic Invariant + Rust Ownership/Borrowing Contract).<br>3. **Visual ASCII Model:** Step-by-step algorithmic trace + Rust Stack/Heap/Guard lifetime scope brackets.<br>4. **Rust Ergonomic Pre-Flight:** Spotlight the 1–2 exact Rust traps for this structure *before* coding.<br>5. **Scaffold 5-Section `.rs` Test Harness (§8) + `Cargo.toml` `[[bin]]`.**<br>6. **Post-Solve 6-Point Write-Behind Sync (§7.6).** |

> **Pacing Law:** Teach **1 concept per turn**. Never dump a 5-phase wall of text at once. End every teaching turn with **exactly one `❓ Questions / Next Step` check** and wait for the learner's confirmation before moving to the next phase or scaffolding code.

> **Domain Closure Law:** Before opening a new domain within a topic, verify the current active domain(s) are either at 100% completion or explicitly marked `⏸️ Paused` with a documented reason. Each problem belongs to **exactly one canonical domain** (One Problem, One Canonical Domain rule). Never scatter the same problem across multiple domain folders or problem trackers.

---

## 📚 4. Three-Tier Notes & Cheat Sheet Architecture (Inlined Gold Standard)

Every note and cheat sheet in `DSA_RUST` lives at **one exact tier** (`One Fact, One Home`). All inter-document links MUST be **repo-relative paths** (`./01_x.md`, `../README.md`)—never `file:///` or `/home/...` absolute paths. All diagrams inside notes MUST be **fenced monospace ASCII (` ```text `)** with a `Title:` line—never Mermaid inside reference sheets.

```text
TIER 00 — ROOT & TOPIC DASHBOARDS (`README.md`, `<topic>/README.md`)
  │  Job: Progress counters, domain tables, problem status, repo-relative links.
  │
  ├── TIER 0 — TOPIC UMBRELLA MASTER GUIDE (`<topic>/notes/00_<topic>_master_guide.md`)
  │     Job: 30-second routing from problem prompt ──► Domain + Python↔Rust paradigm.
  │     Fixed 8-Section Skeleton (M1–M8) · Target: 150–250 lines.
  │
  ├── TIER 1 — DOMAIN CHEAT SHEET (`<topic>/notes/<domain>/cheat_sheet.md`
  │            or `patterns/rust_ergonomics/NN_<name>_cheat_sheet.md`)
  │     Job: Self-contained War Chest for ONE pattern family or Rust ergonomic family.
  │     Fixed 12-Section Skeleton (C1–C12) · Target: 150–300 lines.
  │
  └── TIER 2 — DEDICATED VARIATION / ERGONOMIC NOTE (`<topic>/notes/<domain>/0X_<slug>.md`)
        Job: Write-Behind deep-dive certificate authored AFTER solving a variation.
        Fixed 9-Section Skeleton (V1–V9) · Captures real dialogue doubts & compiler traps.
```

### 4.0 Tier 00 Skeleton: Root & Topic Dashboards (Mandatory Visual Progress Contract)

> **Why This Section Exists:** Tier 00 dashboards (`README.md` and `<topic>/README.md`) are the **first files anyone reads**. If they lack visual progress bars, confidence indicators, and domain-level breakdowns, the learner (and any reviewing agent) must dig through every domain's cheat sheet and individual README to understand progress — defeating the purpose of an index.

> **🚨 The Unit Bar Law (1 Bar Block = Exactly 1 Unit / Problem — Zero Decorative Hallucination):**
> Every ASCII progress bar MUST maintain a strict 1-to-1 factual mapping: **1 character block (`█` or `░`) = exactly 1 unit of real progress**. Never use fixed arbitrary 10-block decorative bars that hallucinate or misrepresent progress counts!
> - If a domain has 6 problems and 3 are solved: **`3 / 6 [███░░░]`** (3 filled, 3 empty = exactly 6 blocks).
> - If a domain has 4 problems and 4 are solved: **`4 / 4 [████]`** (4 filled = exactly 4 blocks).
> - If a domain has 1 problem and 1 is solved: **`1 / 1 [█]`** (1 filled = exactly 1 block).
> - If a domain has 3 problems and 0 are solved: **`0 / 3 [░░░]`** (3 empty = exactly 3 blocks).
> - If a domain has 2 problems and 0 are solved: **`0 / 2 [░░]`** (2 empty = exactly 2 blocks).
> - For topic totals (e.g. Graphs 15 problems with 6 solved): **`6 / 15 [██████░░░░░░░░░]`** (6 filled, 9 empty = exactly 15 blocks).
> - **Table Column Compaction Rule:** Never split progress into separate `Progress` and `Bar` columns — that bloats tables into 8+ columns and triggers ugly rendering wraps. Always combine them into a single clean column: `Progress (X / Y [█..░..])`.

#### A. Root `DSA_RUST/README.md` Mandatory Sections

The root `README.md` MUST contain these blocks, updated by **Sync 5** after every solved problem:

1. **Unified Journey Header & ASCII Bar** — Combined `DSA_PYTHON` (76) + `DSA_RUST` (N) = Total fenced ASCII progress bars showing overall roadmap at a glance.
2. **Master Progress Table** — One row per Topic (0–12), with ALL of these columns:
   - `#` | `Topic` | `Primary Repo` (🐍/🦀) | `Mode` (⚡A/🎓B) | `Status` (🔴/🟡/⏸️/🟢) | `Progress (X / Y [█..░..])` | `Confidence` (`🟩🟩🟩⬜⬜` 5-square indicator) | `Master Index` (repo-relative link)
3. **Active Frontier Domain Snapshot** — Mirror the current active topic's per-domain progress table directly in root README (domain name, focus summary, `X / Y [█..░..]` unit bar, confidence squares, status emoji, next-up problems, cheat sheet link). This lets a reader see domain-level progress WITHOUT navigating into the topic folder.
4. **Complete `DSA_PYTHON` Reference** — Links to all `DSA_PYTHON` master guides and milestone lists wrapped in collapsible `<details><summary>` blocks to avoid visual clutter.

#### B. Topic `<topic>/README.md` Mandatory 5-Block Skeleton

Every `<topic>/README.md` MUST contain these 5 blocks in order:

```markdown
# 🕸️ Topic N — <Topic Name>

> **Status:** 🟡 Active Frontier / 🟢 Completed
> **Mode:** 🎓 Mode B / ⚡ Mode A
> **Problems Solved:** X / Y (Z%)
> **Confidence:** 🟩🟩🟩⬜⬜ (X/5)
> **Master Guide:** [link] · **Foundation Guide:** [link]

---

## 🌍 1. Real-World Hook & Learning Objectives

> "<1-line production engineering hook>"

- [x] Objective already mastered (checked)
- [ ] Objective not yet covered (unchecked)

---

## 📈 2. Cognitive Difficulty & Domain Sequence Curve

```​text
Difficulty ▲
     5 │                                           ┌─D5─┐
     4 │                               ┌─D3─┐     │ MST │
     3 │                   ┌─D4─┐     │Dijk.│     │     │
     2 │       ┌─D2─┐     │ DSU│     │     │     │     │
     1 │ ┌─D1─┐│Topo│     │    │     │     │     │     │
       └─┴─────┴─────┴─────┴────┴─────┴─────┴─────┴─────┴──► Order
         (Start)  ──────────────────────────────► (Capstone)
```​

---

## 🗺️ 3. Domain Map & Live Progress Table

| Domain | Focus & Archetypes | Progress (X / Y [█..░..]) | Confidence | Status | Focus & Next Up | Cheat Sheet |
|---|---|---|---|---|---|---|
| **D1: <Name>** | <focus> | `3 / 6` `[███░░░]` | 🟩🟩🟩⬜⬜ | 🟡 Active | `#NNN`, `#NNN` | [link] |

---

## 🏆 4. Unified Problem Catalog

| # | Problem | Difficulty | Domain | Status | Code & Tests |
|---|---|---|---|---|---|
```

### 4.1 Tier 0 Skeleton: Topic Umbrella Master Guide (`M1–M8` — Exact Headers Required)

When initializing a new Topic (e.g., `06_heaps`, `07_graphs`), scaffold `<topic>/notes/00_<topic>_master_guide.md` with these exact 8 sections (mark unstarted domains honestly with `⏳`):

```markdown
# 🧭 <Topic> Master Guide — 30-Second Routing & Python ↔ Rust Paradigm

> **Primary Objective:** Within 30 seconds of facing any <Topic> problem, route to the exact pattern domain, state the CPython ↔ Rust memory shift, and know the compiler rules guarding it.
> **Python Anchor:** <1-line contrast between Python's runtime structure and Rust's compile-time layout>

## 📺 1. Curated Learning Sources
(3–5 validated links: Rust std docs, Jon Gjengset / Rust Book, NeetCode / Striver, with 1-line "why this source")

## 🐍 2. Python ↔ Rust Rosetta Stone
(Table: Python Idiom (`heapq`, `deque`, `dict`) | Rust Equivalent (`BinaryHeap`, `VecDeque`, `HashMap`) | Memory & Runtime Reality)

## 🧭 3. 30-Second Topic Decision Tree
(Fenced ```text ASCII decision tree routing problem prompts ──► Domain 1..N + Tier 1 link)

## ⚖️ 4. Domain Contrast & Dual Invariant Matrix
(Table: Domain | Core Algorithmic Invariant | Rust Ownership/Borrow Mode | Fatal Pythonic Trap | Time/Space Target)

## 📈 5. Cognitive Learning Curve (Which Domain First & Why)
(ASCII progression curve ▲ showing domain order + 2-line rationale per phase)

## 🛡️ 6. Compiler Enforcement & Panic Map
(Table: Error/Panic (`E0507`, `E0716`, `E0277`, `usize` underflow) | Rule Violated | Bug Prevented | 10s Rust Mantra Fix)

## 🗺️ 7. Domain Registry & Navigation Index
(Table: Domain | Tier 1 Cheat Sheet Link | Tier 2 Variation Notes | Problems Solved | Status 🟢/🟡/⏳)

## ⏳ 8. Concept Manifest Boundaries & Deferral Map
(Lists any advanced Rust features deferred until later `learn_rust` topics with `⏳ Deferred` markers)
```

### 4.2 Tier 1 Skeleton: Domain / Ergonomic Cheat Sheet (`C1–C12` — Exact Headers Required)

Every `<topic>/notes/<domain>/cheat_sheet.md` (and `patterns/rust_ergonomics/NN_*_cheat_sheet.md`) MUST use these exact 12 sections:

```markdown
# 🧩 <Domain/Family> Cheat Sheet & 30-Second Invariants

> **Primary Objective:** <What the learner can decide and write in 30 seconds>
> **Master Guide:** [../00_<topic>_master_guide.md](../00_<topic>_master_guide.md) · **Domain Index:** [README.md](README.md)

## 📺 1. Curated Learning Sources
## 🧭 2. 30-Second Archetype Decision Tree (Prompt ──► Exact Pattern + Rust Type)
## ⚖️ 3. Dual Invariant Matrix (Algorithmic Target Matrix + Rust Read/Write Borrow Matrix)
## 🐍 4. CPython ↔ Rust Bridge Delta (Family-Specific Memory & Runtime Contrast)
## 🧠 5. Physical Metaphor Register (1:1 Physical Analogy per Mechanism)
## 🛠️ 6. Idiomatic Rust Syntax Bank (Runnable ≤25-line Templates with Invariant Comments)
## 🔬 7. Visual Memory Model (Fenced ASCII Stack/Heap/Guard Layout + State Table)
## 🛡️ 8. Compiler Diagnostics & Chakravyuh Decoder Table (`error[E0xxx]` ──► Why ──► Fix)
## ⚠️ 9. Condensed Trap Archive (`What You Assumed` ──► `What Compiler/Runtime Saw` ──► `10s Mantra Fix`)
## 🏆 10. Solved Problem Library (Problem | Archetype | Key Rust Mantra | Code & Note Links)
## ⏳ 11. Deferred Concepts (Manifest Boundary)
## 📎 12. Tier 2 Variation Notes Directory & Mini Learning Progression
```

### 4.3 Tier 2 Skeleton: Dedicated Variation Note (`V1–V9` — Write-Behind Certificate)

**NEVER pre-bake Tier 2 notes before teaching!** Author `<topic>/notes/<domain>/0X_<variation>.md` **after** the learner solves the problem (`Write-Behind Lifecycle`), using these exact 9 sections:

```markdown
# 🎯 <Variation / Archetype Name> — Deep-Dive & Write-Behind Certificate

> **Problem Anchor(s):** [LC #<ID> <Title>](../../code/<domain>/<NN>_lc<ID>_<slug>.rs) · **Domain Sheet:** [cheat_sheet.md](cheat_sheet.md)
> **30-Second Takeaway:** <1–2 sentences summarizing the core invariant and the exact Rust Mantra that makes it zero-cost>

## 📺 1. Recommended Learning Video & Reference Sources
(2–4 curated video/doc links with exact timestamp or section focus)

## 🌍 2. Real-World Software Hook & Physical Metaphor
(Production engineering use case + the physical analogy used in chat)

## ⚖️ 3. The Dual Invariant Matrix
- **3.1 Algorithmic Target Matrix:** (Exact mathematical condition, boundary invariants, state transitions)
- **3.2 Rust Ownership & Borrowing Matrix:** (Table: Variable/Structure | Ownership (`T` / `&T` / `&mut T` / `Rc<RefCell<T>>`) | Guard Drop Point | Why)

## 🔬 4. Visual ASCII Execution & Memory Trace
(Fenced ```text step-by-step trace showing BOTH algorithmic state and Rust Stack/Heap/Guard lifetimes)

## 🦀 5. Idiomatic Rust Blueprint & Mantra Breakdown
(Annotated pattern snippet unpacking every Rust adapter—`.as_ref()`, `.take()`, `Reverse`, `entry()`, etc.)

## 💬 6. Doubts from the Dialogue (Q&A Log)
(Numbered Q&A capturing the exact questions and Edge-Case insights raised by the learner during the session)

## ⚠️ 7. The Dual Learner Pitfall Archive (Real Session Scars)
- **Part A — Algorithmic & Math Pitfalls:** (`What Was Tried` ──► `Why It Failed on Edge Case` ──► `The Invariant Fix`)
- **Part B — Rust Ergonomic & Compiler Pitfalls:** (`Exact rustc Error / Panic` ──► `Why the Compiler Complained / Chakravyuh` ──► `The 10-Second Rust Mantra Fix`)

## 📊 8. Complexity & CPython vs. Rust Benchmark Reality
(Time & Space complexity derivation + why the Rust layout eliminates CPython pointer/allocation overhead)

## 🔗 9. Related Variations & Next Frontier Links
(Repo-relative links to sibling Tier 2 notes, Tier 1 Cheat Sheet, and practice `.rs` files)
```

---

## 🚧 5. The 5-Section Zero-Panic Visual Rust Test Harness Standard (MANDATORY)

> **Why Raw `assert_eq!` Tests Are BANNED:**
> 1. A raw `assert_eq!` or `todo!()` panic crashes the test binary immediately on Test 1, hiding Tests 2..N and preventing visual state inspection.
> 2. Multiple `#[test]` functions run in parallel threads, scrambling the learner's `println!` debug traces under `cargo test -- --nocapture`.
> 3. Writing helper functions in Section 2 without calling them in Section 4 creates dead code and compiler warnings.

Whenever scaffolding or upgrading ANY `.rs` file in `DSA_RUST/0X_<topic>/code/` or `DSA_RUST/random_drills/`, you **MUST** follow this exact **5-Section Zero-Panic Architecture** and register its `[[bin]]` target in `DSA_RUST/Cargo.toml`:

### 📐 Mandatory 5-Section `.rs` File Blueprint

```rust
#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #<ID> — <Title> (<Difficulty>)
//! Topic / Domain: <Topic> / <Domain>
//!
//! Algorithmic Invariant:
//!   - <Core mathematical / structural invariant in 2-3 bullets>
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - <Mantra 1: e.g., BinaryHeap<Reverse<T>> for O(1) Min-Heap inversion>
//!   - <Mantra 2: e.g., .peek() borrows Option<&T> without moving>
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin <bin_name>
//! Run via Cargo Test Harness:
//!   cargo test --bin <bin_name> -- --nocapture
//! ============================================================================

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Instant;

// ============================================================================
// SECTION 1 — BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ============================================================================
// (Include minimal LeetCode-compatible structs such as ListNode, TreeNode, or
// custom problem structs with #[derive(Debug, Clone, PartialEq, Eq)] and new()
// constructor ONLY. NEVER add algorithmic helper methods here.)

// ============================================================================
// SECTION 2 — TEST HARNESS BUILDERS, INVARIANT VALIDATORS & ANSI VISUALIZERS
//             (DO NOT MODIFY — MUST BE ACTIVELY CALLED BY SECTION 4!)
// ============================================================================

pub mod harness {
    use super::*;

    pub const RESET: &str = "\x1b[0m";
    pub const BOLD: &str = "\x1b[1m";
    pub const DIM: &str = "\x1b[2m";
    pub const RED: &str = "\x1b[1;31m";
    pub const GREEN: &str = "\x1b[1;32m";
    pub const YELLOW: &str = "\x1b[1;33m";
    pub const CYAN: &str = "\x1b[1;36m";
    pub const MAGENTA: &str = "\x1b[1;35m";

    /// Renders the domain input/output state as rich ASCII art (Trees, Heaps,
    /// Linked Lists, Intervals, Matrices, etc.). MUST be called in Section 4!
    pub fn visualize_state<T: std::fmt::Debug>(label: &str, state: &T) -> String {
        format!("  {CYAN}{label}:{RESET} {YELLOW}{state:?}{RESET}")
    }

    /// Validates structural invariants on the output (e.g., heap property,
    /// sorted order, pointer symmetry, length match). MUST be called in Section 4!
    pub fn validate_invariants<T: PartialEq + std::fmt::Debug>(
        actual: &T,
        expected: &T,
    ) -> Result<(), String> {
        if actual == expected {
            Ok(())
        } else {
            Err(format!("Expected {:?}, but observed {:?}", expected, actual))
        }
    }

    /// Extracts human-readable message if the learner's code hits todo!() or panics.
    pub fn extract_panic_msg(err: Box<dyn std::any::Any + Send>) -> String {
        if let Some(s) = err.downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = err.downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown runtime panic".to_string()
        }
    }

    /// Prints a rich box-drawing diagnostic panel when a test fails or panics.
    pub fn render_failure_diagnostic(
        test_num: usize,
        name: &str,
        input_viz: &str,
        expected_viz: &str,
        actual_viz: &str,
        reason: &str,
    ) {
        println!("  {RED}┌──────────────────────────────────────────────────────────────┐{RESET}");
        println!("  {RED}│ ❌ FAILURE DIAGNOSTIC — Test #{test_num}: {name:<28}│{RESET}");
        println!("  {RED}├──────────────────────────────────────────────────────────────┤{RESET}");
        println!("  {RED}│{RESET} {BOLD}Input State:{RESET}\n{input_viz}");
        println!("  {RED}│{RESET} {BOLD}Expected State:{RESET}\n{expected_viz}");
        println!("  {RED}│{RESET} {BOLD}Observed State:{RESET}\n{actual_viz}");
        println!("  {RED}│{RESET} {BOLD}Invariant Broken:{RESET} {YELLOW}{reason}{RESET}");
        println!("  {RED}└──────────────────────────────────────────────────────────────┘{RESET}");
    }
}

// ============================================================================
// SECTION 3 — LEARNER WORKSPACE (SACRED ZONE — LEARNER WRITES 100% OF LOGIC)
// ============================================================================
// AI BOUNDARY LAW:
// 1. NEVER write algorithmic logic, helper functions, or solutions here.
// 2. NEVER strip, edit, or delete the learner's comments, ASCII diagrams, or
//    println!() / dbg!() statements.

pub struct Solution;

impl Solution {
    pub fn solve(/* exact LeetCode parameters */) -> i32 {
        todo!("Implement in Section 3 — run `cargo run --bin <bin_name>` to test!")
    }
}

// ============================================================================
// SECTION 4 — SEQUENTIAL VISUAL BENCHMARK & DIAGNOSTIC SUITE
// ============================================================================

pub fn run_benchmark() -> bool {
    use harness::*;

    println!("\n{CYAN}╔══════════════════════════════════════════════════════════════════╗{RESET}");
    println!("{CYAN}║ 🦀 DSA_RUST VISUAL TEST HARNESS — LC #<ID> <TITLE>              ║{RESET}");
    println!("{CYAN}╚══════════════════════════════════════════════════════════════════╝{RESET}\n");

    // Define sequential test cases: (Test Name, Input, Expected Output)
    let test_cases: Vec<(&str, i32, i32)> = vec![
        // Populate 5-7 comprehensive cases (Standard, Boundary, Duplicates, Edge)
    ];

    let mut passed = 0usize;
    let total = test_cases.len();
    let mut summary_rows: Vec<(usize, &str, String, String)> = Vec::with_capacity(total);

    for (idx, (name, input, expected)) in test_cases.iter().enumerate() {
        let test_num = idx + 1;
        println!("{BOLD}▶ Running Test {test_num}/{total}: {name}{RESET}");
        let input_viz = visualize_state("Input", input);
        println!("{input_viz}");

        let start = Instant::now();
        let exec_result = catch_unwind(AssertUnwindSafe(|| {
            // Learner's println! logs inside Section 3 print cleanly in order here!
            Solution::solve(*input)
        }));
        let elapsed_us = start.elapsed().as_micros();

        match exec_result {
            Ok(actual) => {
                match validate_invariants(&actual, expected) {
                    Ok(()) => {
                        println!("  {GREEN}✅ PASS ({elapsed_us} µs) — Observed: {actual:?}{RESET}\n");
                        passed += 1;
                        summary_rows.push((test_num, name, format!("{GREEN}PASS{RESET}"), format!("{elapsed_us} µs")));
                    }
                    Err(reason) => {
                        let exp_viz = visualize_state("Expected", expected);
                        let act_viz = visualize_state("Observed", &actual);
                        render_failure_diagnostic(test_num, name, &input_viz, &exp_viz, &act_viz, &reason);
                        println!();
                        summary_rows.push((test_num, name, format!("{RED}FAIL{RESET}"), format!("{elapsed_us} µs")));
                    }
                }
            }
            Err(panic_payload) => {
                let msg = extract_panic_msg(panic_payload);
                let exp_viz = visualize_state("Expected", expected);
                let act_viz = format!("  {RED}💥 PANIC / UNIMPLEMENTED: {msg}{RESET}");
                render_failure_diagnostic(test_num, name, &input_viz, &exp_viz, &act_viz, &msg);
                println!();
                summary_rows.push((test_num, name, format!("{YELLOW}PANIC{RESET}"), "—".to_string()));
            }
        }
    }

    println!("{CYAN}┌──────┬──────────────────────────────────┬──────────┬────────────┐{RESET}");
    println!("{CYAN}│ Test │ Scenario                         │ Status   │ Latency    │{RESET}");
    println!("{CYAN}├──────┼──────────────────────────────────┼──────────┼────────────┤{RESET}");
    for (num, name, status, time_str) in &summary_rows {
        println!("│ {:>4} │ {:<32} │ {:<17} │ {:<10} │", num, name, status, time_str);
    }
    println!("{CYAN}└──────┴──────────────────────────────────┴──────────┴────────────┘{RESET}");
    println!("\n{BOLD}Final Score: {passed}/{total} Tests Passed{RESET}\n");

    passed == total
}

fn main() {
    if !run_benchmark() {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn benchmark_suite() {
        assert!(
            super::run_benchmark(),
            "Benchmark suite failed — inspect the ANSI diagnostic panels above."
        );
    }
}
```

### 🔗 Mandatory `Cargo.toml` Binary Registration
Every time you create a new `.rs` file, you **MUST** immediately register it as a `[[bin]]` entry in `DSA_RUST/Cargo.toml` and run `cargo check --bin <bin_name>` to verify zero compiler warnings:
```toml
[[bin]]
name = "lc215_kth_largest"
path = "06_heaps/code/top_k/05_lc215_kth_largest.rs"
```

---

## 🔍 6. The 6-Step Code Review, Chakravyuh Decoder & 6-Point Sync Protocol

Whenever the learner shares Rust code or a compiler/test error, execute Steps 1–5. Once the code passes all tests and LeetCode acceptance, you **MUST** automatically execute Step 6 (6-Point Sync):

1. **🧠 Reconstruct Mental Model:** State what the learner intended algorithmically and in terms of Rust ownership/borrowing.
2. **🔧 Compiler Chakravyuh Decode:**
   - Translate the exact `rustc` error code (`E0507`, `E0716`, `E0499`, `E0502`, `E0277`, `E0252`) into plain English.
   - **Expose Circular `rustc` Suggestions:** `rustc` only looks 1 step ahead (e.g., suggesting `.as_ref()` on a `RefCell` guard in a loop, which triggers `E0716 temporary value dropped while borrowed`, which then blocks loop mutation). Explain *why* the compiler's hint is a trap and show the true systems idiom.
3. **🧪 Edge-Case & Systems Performance Audit:**
   - Check empty inputs, 1-element bounds, `usize` index `0` subtraction underflow (`mid - 1`), and stateful struct reuse.
   - Flag **Pythonic Memory Bombs in Rust** (e.g., `Vec<String>` + `.join()`, `BinaryHeap::from(vec![0; 26])` pushing 26 dead zeros, or multiple `.borrow()` calls in the same expression).
4. **🔬 Visual Root-Cause Diagnosis:** Draw a fenced ASCII stack/heap/guard-lifetime trace isolating the exact line where the invariant or borrow broke.
5. **🎯 Progressive Hinting (Learner Owns the Fix):** Give a targeted directional hint so the learner edits Section 3 themselves. Output a clean, comment-stripped `impl Solution` block **in chat only** when requested for LeetCode submission.
6. **📝 MANDATORY 6-Point Post-Problem Synchronization State Machine:**
   > **STOP CONDITION:** A problem is **NOT complete** until all 6 items below are executed on disk/memory and reported in a final confirmation table:
   - [ ] **Sync 1 — Problem `.rs` File Verified:** `cargo test --bin <name> -- --nocapture` passes 100% with all learner comments, ASCII diagrams, and `println!` logs preserved intact.
   - [ ] **Sync 2 — Tier 2 Variation Note (`V1–V9` Write-Behind):** Create or update `<topic>/notes/<domain>/0X_<variation>.md` (or `patterns/rust_ergonomics/`) with the Dual Invariant Matrix, `Doubts from the Dialogue`, and the **Dual Learner Pitfall Archive** (Part A: Math/Algorithmic + Part B: Exact `rustc` Error & 10s Mantra Fix).
   - [ ] **Sync 3 — Tier 1 Cheat Sheet Trap & Library Feed (`C9–C10`):** Add the condensed 3-part pitfall (`Assumed → Reality → 10s Fix`) and solved problem link into `<topic>/notes/<domain>/cheat_sheet.md`.
   - [ ] **Sync 4 — Domain Navigation Index:** Update `<topic>/notes/<domain>/README.md`.
   - [ ] **Sync 5 — Topic & Root Dashboards (Tier 00 Visual Contract & Unit Bar Law):**
     1. **`<topic>/README.md`:** Increment `X / Y` topic counter in Executive Header. Update the exact Domain row's `X / Y [█..░..]` factual unit bar (1 character block = 1 unit) and `Next Up` list. Mark the problem `✅ Mastered` in the Unified Problem Catalog (Block 4).
     2. **`DSA_RUST/README.md`:** Update the Unified ASCII Journey Bar totals. Update the Master Progress Table row for this topic (`Progress (X / Y [█..░..])` factual unit bar + `Confidence` squares). Refresh the Active Frontier Domain Snapshot with current per-domain `X / Y [█..░..]` factual unit bars and next-up problems.
   - [ ] **Sync 6 — Dedicated Memory MCP Log:** Append the session breakthrough, conquered `rustc` errors, and Rust Mantras to `Session Activity Log — DSA_RUST` *(never touching `DSA_PYTHON` or `learn_rust` logs!)*.

---

## 🛡️ 7. The 9 High-Frequency Rust DSA Ergonomic Traps (Mandatory Guardrails)

Proactively warn against and decode these 9 traps whenever they apply:

| # | Trap Category | Why It Fails / Compiler Blind Spot | The Idiomatic 10-Second Rust Mantra Fix |
|---|---|---|---|
| **1** | **`Option` Precedence & Move Trap (`E0507`)** | `&self.head.unwrap()` parses as `&(self.head.unwrap())` because `.` binds tighter than `&`, trying to move `self.head` out of `&self`. | Peel before unwrapping: **`self.head.as_ref().unwrap()`** or `if let Some(h) = &self.head`. |
| **2** | **`RefCell` Guard vs `.as_ref()` Loop Chakravyuh (`E0716`)** | `curr.borrow().next.as_ref()` ties the reference to a temporary `Ref` guard that dies at `;`, blocking `curr = ...` reassignment. | Never carry `.as_ref()` out of `RefCell::borrow()`! Clone the `Rc`: **`let next = curr.borrow().next.clone();`** (8-byte pointer copy; guard drops immediately). |
| **3** | **Overlapping `RefCell` Borrows (`BorrowMutError` Panic)** | Holding `let mut b = node.borrow_mut();` across a statement that borrows a neighbor or calls a helper touching `node` panics at runtime. | Scope borrows tightly using lexical blocks `{ let b = node.borrow(); ... }` or bind extracted fields to local variables before mutating. |
| **4** | **Pointer Splicing / Disconnecting Nodes (`E0507`)** | Cannot write `let next = node.next; node.next = None;` behind `&mut` without moving out of a borrowed reference. | Use **`let next = node.next.take();`** — atomically swaps `None` in and gives full ownership of the old value. |
| **5** | **`usize` Index Underflow Panic** | Slice indices are `usize` (unsigned). When `mid == 0` or `right == 0`, `mid - 1` panics with integer underflow! | Use half-open ranges `[left, right)`, **`mid.checked_sub(1)`**, `saturating_sub(1)`, or `while idx > 0` guards. |
| **6** | **Fixed-Array Zero Pollution in `BinaryHeap::from`** | `let counts = vec![0; 26]; BinaryHeap::from(counts)` pushes all 26 zeros into the heap, causing 26 phantom loop iterations! | Filter positive counts before heapifying: **`counts.into_iter().filter(\|&c\| c > 0).collect::<BinaryHeap<_>>()`**. |
| **7** | **Dual-Structure Loop Condition (`&&` vs `\|\|`)** | Writing `while !heap.is_empty() && !cooldown_q.is_empty()` exits on Tick 0 when `cooldown_q` starts empty, or stops early during idle ticks! | Continue while **EITHER** structure holds work: **`while !heap.is_empty() \|\| !cooldown_q.is_empty()`**. |
| **8** | **Pythonic `Vec<String>` Memory Bomb & `Write` Collision (`E0252`)** | Allocating thousands of `String` items + `.join(",")` wastes heap allocations; `use std::fmt::Write;` collides with `std::io::Write`. | Use a single `String` buffer with **`use std::fmt::Write as _;`** and **`let _ = write!(buf, "{},", val);`**. |
| **9** | **Recursive Closure Capture Trap (`E0382` / `E0499`)** | Closures (`\|x\|`) cannot easily recurse while capturing `&mut` outer state (`path`, `res`). | Always use a **nested `fn dfs(...)`** for recursion and pass `&mut Vec<T>` / `&mut String` explicitly as parameters. |

---

## 🎓 8. Rust Concept Availability Boundary (`learn_rust` Manifest Gate)

Every explanation, note, and test harness MUST stay strictly within the learner's unlocked `learn_rust` syntax:

- **🟢 Unlocked & Mastered (Topics 00–07):** Primitives, Ownership & Borrowing (`&T`, `&mut T`, slices `&[T]`, lifetimes `'a`), Structs & Enums (`match`, `if let`, `while let`, `let ... else`), Traits & Generics (`Ord`, `PartialOrd`, `Eq`, `PartialEq`, `Hash`, `Default`, `From`/`Into`, `Display`, `Debug`), Error Handling (`Result`, `Option`, `?`), Collections & Iterators (`Vec`, `VecDeque`, `BinaryHeap`, `HashMap`, `BTreeMap`, `HashSet`, `Reverse`, closures, iterator adapters), Smart Pointers (`Box`, `Rc`, `Weak`, `RefCell`, `Cell`, `Cow`, `Deref`, `Drop`), Modules & Cargo (`Cargo.toml`, `[[bin]]`, `#[cfg(test)]`).
- **⛔ Strictly Banned in Learner Solutions (Topics 08–12):** `unsafe {}`, raw pointers (`*const T`, `*mut T`), `Arc`/`Mutex` concurrency in single-threaded DSA, `macro_rules!`, procedural macros, external crates (`itertools`, `petgraph`, `ordered-float`)—unless explicitly marked as a `⏳ Deferred Preview` in Section C11/M8 of a reference sheet.

---

## 🧬 9. Git Commit Protocol & Version Control Conventions

> **The One Law:** Git history in `DSA_RUST` is a certified, test-passing engineering journal.

1. **Two Legal Commit Triggers:**
   - **Verified Problem / Drill Checkpoint (`feat(topic-06): master lc215 kth largest` or `feat(drill-lc206)`):** Only after `cargo test -- --nocapture` is 100% green AND all 6 items of the **6-Point Post-Problem Sync (§6.6)** are completed on disk.
   - **Topic Completion Commit (`feat(topic-06): complete heaps master guide, cheat sheets, and all problems`):** When a full topic is 100% complete.
2. **Pre-Mint Ritual:**
   ```bash
   cargo test -- --nocapture       # 1. All visual benchmark suites 100% green
   cargo clippy                    # 2. Check idiomatic Rust lints (never strip learner comments/prints!)
   git status                      # 3. Verify all 6-Point Sync files (note, cheat sheet, READMEs) are present
   git add -A && git commit        # 4. Commit to master (never amend/rebase published history)
   ```
3. **Sacred History Rule:** Never strip the learner's inline comments, ASCII traces, or `println!` debugging statements before committing—they are part of the permanent learning record.