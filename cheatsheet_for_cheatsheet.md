# 📜 Master Guide & Cheat Sheet Law — The Fused Gold-Standard Authoring Rules for `DSA_RUST` (v1.0)

> **What this file is:** THE canonical template and authoring law for every Topic Umbrella Master Guide (`Tier 0`) and Domain / Ergonomic Cheat Sheet (`Tier 1`) in `DSA_RUST`. Any AI agent or human who authors, audits, or repairs a reference sheet in `DSA_RUST` MUST obey this document before touching a single line.
> **Why this fused law exists:** `DSA_RUST` sits at the intersection of two upstream repositories: `DSA_PYTHON` (governed by the `DSA_PYTHON` Cheat Sheet Law) and `learn_rust` (governed by the `learn_rust` Master Guide & Cheat Sheet Law and `CONCEPT_MANIFEST.md`). Previously, `DSA_RUST` lacked a dedicated `reports/cheatsheet_for_cheatsheet.md` file and instead inlined a compressed `learn_rust`-only skeleton inside `DSA_RUST/AGENTS.md` §4. That caused a severe pedagogical regression in New Frontier topics like `07_graphs/notes/graphs_umbrella_master_guide.md`: the sheets jumped straight into Rust syntax and problem routing without first teaching the **Data Structure itself** (terminology, anatomy, physical mental model, and input-to-memory representation construction).
> **The Core Fusion Principle:** Every `DSA_RUST` reference sheet MUST fuse **`DSA_PYTHON`'s First-Principles Data Structure Derivation, Terminology Glossary, Disqualification Matrix, and "The Way" Formula Bank** with **`learn_rust`'s Ownership/Borrowing Matrices, CPython ↔ Rust Memory Layout Contrasts, Compiler Chakravyuh Decoders, and `CONCEPT_MANIFEST.md` Gating**.
> **Precedence order:** `DSA_RUST/AGENTS.md` (constitution, amended by this file for §4) → **this file** (`reports/cheatsheet_for_cheatsheet.md`, the sheet law) → `learn_rust/CONCEPT_MANIFEST.md` (syntax gate).

---

## 🔬 PART 0 — Root-Cause Audit: Why `DSA_RUST` Sheets Felt Hollow Compared to `DSA_PYTHON` and `learn_rust`

A line-by-line audit across `learn_rust`, `DSA_PYTHON`, and `DSA_RUST` reveals four structural defects in how `DSA_RUST` sheets were authored:

| Audit Dimension | What `DSA_PYTHON` Does Right | What `learn_rust` Does Right | What Went Wrong in `DSA_RUST` |
| :--- | :--- | :--- | :--- |
| **1. Data Structure First-Principles & Terminology** | Explains the **data structure itself from zero** before any problem: physical metaphor, structural anatomy, and every keyword (e.g., `tree_patterns_master_guide.md` defines Root, Internal Nodes, Leaves, Path, Subtree self-similarity $Tree(T) = Root + Tree(T_L) + Tree(T_R)$, and draws the tree anatomy in `U5`). | Assumes the learner already knows the Python construct (`dict`, `class`, `try/except`) and immediately bridges to Rust compile-time mechanics via `M3: Python ↔ Rust Rosetta Stone`. | Copied `learn_rust`'s `M1–M8` skeleton into `graphs_umbrella_master_guide.md`. Never defined what a **Graph** is (Vertex $V$, Edge $E$, Directed vs. Undirected, Weighted, Indegree/Outdegree, Cycle, DAG) or **why/how an Adjacency List (`Vec<Vec<usize>>`) is built from raw edges**. |
| **2. Primitive Operations & Construction Contract** | Dedicates `D3: Primitive Operations & Complexity Contract` to the base operations of the data structure itself (`Push`, `Pop`, `Peek`, `Enqueue`, `Dequeue` in `stack_patterns_master_guide.md` and `queue_patterns_master_guide.md`). | Dedicates `C4: Invariant & Operations Matrix` to Rust receiver modes (`&self`, `&mut self`, `self`) and aliasing rules (`Read ⇒ Shared`, `Write ⇒ Exclusive`). | `graph_traversal/cheat_sheet.md` skipped base graph operations (building adjacency lists from edge pairs, querying degrees, representing weighted edges) and jumped straight to BFS/DFS algorithm invariants. |
| **3. Formula Bank ("The Way") & Disqualification Matrix** | Mandates `U6: Disqualification Matrix` ("When to AVOID and why it fails mathematically") and `D7: Formula & Invariant Bank (The "Way")` so the learner can hand-write equations and state transitions into memory before reading code. | Focuses on syntax banks (`C7`) and compiler error tables (`C9`) because language constructs do not have multi-step mathematical recurrences. | Topic 06 (`heaps_umbrella_master_guide.md`) used `DSA_PYTHON` headings (`U1–U8`, even leaving a copy-paste typo `"Before writing import heapq"`!), while Topic 07 (`graphs_umbrella_master_guide.md`) switched to `learn_rust` headings (`M1–M8`) and **dropped both the Disqualification Matrix and the Formula/"Way" Bank**! |
| **4. Mode A vs. Mode B Cognitive Calibration** | All topics (00–12) are taught from first principles because `DSA_PYTHON` is the learner's first DSA pass. | All topics (00–13) are taught from Python runtime anchors because `learn_rust` is a language mastery workspace. | `DSA_RUST/AGENTS.md` defines `Mode A` (Topics 00–05: mastered in Python) and `Mode B` (Topics 06–12: New DSA Frontier), but gave **both modes the exact same `learn_rust` sheet skeleton**, causing Mode B sheets to assume the learner already knew Graphs! |

---

## 🌳 PART 1 — The Four-Tier `DSA_RUST` Sheet Tree & Ownership Matrix

Every reference file in `DSA_RUST` lives at **one exact tier** (`One Fact, One Home`). Every piece of knowledge is owned by exactly one tier; other tiers link to it using repo-relative paths and never duplicate it.

```text
Title: DSA_RUST Four-Tier Reference Sheet Hierarchy
========================================================================================
TIER 00 — ROOT & TOPIC DASHBOARDS (README.md, <topic>/README.md)
  Job: Progress truth (solved counts, Mode A/B tags, status badges) + discovery links.
  Never holds: Teaching content, formulas, or code templates.
  │
  ├── TIER 0 — TOPIC UMBRELLA MASTER GUIDE (<topic>/notes/00_<topic>_master_guide.md)
  │     Job: FIRST-PRINCIPLES DATA STRUCTURE FOUNDATION + WHOLE-TOPIC ROUTING.
  │     1. Makes the learner 100% comfortable with the Data Structure itself:
  │        what it is, physical metaphor, complete terminology glossary, visual
  │        anatomy, and how raw problem inputs map to Rust memory representations.
  │     2. Bridges CPython runtime pointers to Rust contiguous/smart-pointer layouts.
  │     3. Routes any interview prompt to its owning Pattern Domain in 30 seconds,
  │        and proves when each domain is mathematically disqualified.
  │     Fixed 10-Section Skeleton (U1–U10) · Target: 200–320 lines.
  │     │
  │     ├── TIER 1 — DOMAIN / ERGONOMIC WAR CHEST CHEAT SHEET
  │     │     Two homes, identical 14-section skeleton (D1–D14):
  │     │       • In-domain:     <topic>/notes/<domain>/cheat_sheet.md
  │     │       • Cross-cutting: patterns/rust_ergonomics/NN_<name>_cheat_sheet.md
  │     │                        patterns/dsa_cheat_sheets/NN_<name>_cheat_sheet.md
  │     │     Job: SELF-CONTAINED WAR CHEST for ONE pattern domain or ergonomic family.
  │     │     1. Explains the domain's core concept, terminology, and physical metaphors.
  │     │     2. Defines primitive operations + Dual Invariants (Algorithmic + Rust Borrow).
  │     │     3. Gives the 30s Archetype Decision Tree, Archetype Matrix (with Requirement
  │     │        column), and Formula / State-Machine Bank ("The Way") BEFORE code.
  │     │     4. Provides Manifest-verified Rust templates, Stack/Heap visual traces,
  │     │        Compiler Chakravyuh decoders, and the 3-part Dual Trap Archive.
  │     │     Fixed 14-Section Skeleton (D1–D14) · Target: 250–450 lines.
  │     │     │
  │     │     └── TIER 2 — DEDICATED VARIATION NOTE (<topic>/notes/<domain>/0X_<slug>.md)
  │     │           Job: WRITE-BEHIND DEEP-DIVE CERTIFICATE for ONE problem variation.
  │     │           Authored strictly AFTER the learner solves the problem in Section 3.
  │     │           Captures full derivations, line-by-line traces, Q&A doubts from chat,
  │     │           and the full Dual Learner Pitfall Archive (feeding condensed traps up
  │     │           to Tier 1 D11 and solved rows up to Tier 1 D13).
  │     │           Fixed 9-Section Skeleton (V1–V9).
========================================================================================
```

### 1.1 The Fused Ownership Matrix — What Lives Where

| Knowledge Layer | Source Origin | Tier 0 Umbrella (`U1–U10`) | Tier 1 Domain Sheet (`D1–D14`) | Tier 2 Variation Note (`V1–V9`) |
| :--- | :--- | :---: | :---: | :---: |
| **Data structure definition, terminology glossary & anatomy diagram** | `DSA_PYTHON` (`U1`, `U5`) | ✅ **OWNS** (Topic-wide DS foundation) | Domain-specific terms only (`D2`) | — |
| **Input-to-Memory Representation Blueprint** (e.g., Edge List → Adjacency List `Vec<Vec<usize>>`) | **New Fusion Requirement** | ✅ **OWNS** (`U2` / `U3`) | Domain state structs (`D3`) | Problem-specific parse trace |
| **Topic-level CPython ↔ Rust Rosetta Stone & Memory Layout** | `learn_rust` (`M3`) + `DSA_PYTHON` (`U6`) | ✅ **OWNS** (`U4`) | Family-specific delta (`D8`) | Benchmark derivation (`V8`) |
| **Grand Strategy Taxonomy & Cognitive Learning Curve** | `DSA_PYTHON` (`U2`, `U4`) + `learn_rust` (`M6`) | ✅ **OWNS** (Across all domains, `U5`) | Mini-curve of domain archetypes (`D4`) | — |
| **30-Second Decision Tree** | Both Laws | ✅ **OWNS** (Prompt → **DOMAIN**, `U6`) | ✅ **OWNS** (Prompt → **ARCHETYPE + Rust Type**, `D5`) | — |
| **Mathematical Disqualification Matrix** ("When to AVOID & why it fails") | `DSA_PYTHON` (`U6`) | ✅ **OWNS** (Cross-domain disqualifiers, `U7`) | Archetype disqualifiers (`D6`) | — |
| **Dual Invariant Matrix** (Algorithmic Invariant + Rust Borrow Contract) | `learn_rust` (`M5`, `C4`) + `DSA_PYTHON` (`D6`) | ✅ **OWNS** (Domain scale, `U7`) | ✅ **OWNS** (Archetype scale + **Requirement col**, `D6`) | Full proof & guard lifetimes (`V3`) |
| **Formula, State-Machine & "The Way" Bank** (Plain English → Math/Steps) | `DSA_PYTHON` (`D7`) | — (Forbidden at Tier 0) | ✅ **OWNS** (Every archetype's "Way", `D7`) | Full step-by-step derivation (`V3`, `V4`) |
| **Idiomatic Rust Code Templates (`<= 25` lines)** | `DSA_PYTHON` (`D8`) + `learn_rust` (`C7`) | 🚫 **FORBIDDEN** (Except 5-line DS representation init in `U2`) | ✅ **OWNS** (Pattern skeletons, `D9`) | Annotated problem blueprint (`V5`) |
| **Compiler Diagnostics & Chakravyuh Decoder (`rustc` error codes)** | `learn_rust` (`M7`, `C9`) + `DSA_RUST` (`AGENTS.md` §7) | ✅ **OWNS** (Topic survey, `U8`) | ✅ **OWNS** (Exact domain diagnostics, `D10`) | Full session error walkthrough (`V7B`) |
| **Dual Trap Archive** (`Assumed → Reality → 10s Mantra Fix`) | `DSA_PYTHON` (`D10`) + `learn_rust` (`C10`) | 🚫 **FORBIDDEN** (Route only) | ✅ **OWNS** (Condensed `>= 4` traps: Algo + Rust, `D11`) | ✅ **OWNS** (Full session scar history, `V7`) |
| **Solved Problem Library** (1-line mental model + Rust Mantra + links) | `DSA_PYTHON` (`D11`) | 🚫 **FORBIDDEN** (Counts only in `U9`) | ✅ **OWNS** (Owning domain's problems, `D13`) | Links back to Tier 1 (`V1`, `V9`) |
| **Curated Learning Sources & `CONCEPT_MANIFEST.md` Deferral Map** | `learn_rust` (`M2`, `M8`, `C2`, `C11`) | ✅ **OWNS** (`U9`, `U10`) | ✅ **OWNS** (`D12`, `D13`) | ✅ **OWNS** (Video timestamps, `V1`) |

### 1.2 File Naming Law (Closing the `06_heaps` vs. `07_graphs` Drift)

To eliminate the naming split between `heaps_umbrella_master_guide.md`, `graphs_umbrella_master_guide.md`, and `AGENTS.md` §4.1 (`00_<topic>_master_guide.md`):
- **Tier 0 Topic Umbrella Master Guide:** `<topic>/notes/00_<topic>_umbrella_master_guide.md` *(existing `heaps_umbrella_master_guide.md` and `graphs_umbrella_master_guide.md` are canonical Tier 0 umbrellas; when migrated or instantiated, alias or standardize to `00_<topic>_umbrella_master_guide.md` and update `README.md` relative links in the same commit)*.
- **Tier 1 In-Domain Cheat Sheet:** `<topic>/notes/<domain>/cheat_sheet.md`.
- **Tier 1 Cross-Cutting Cheat Sheet:** `patterns/rust_ergonomics/NN_<slug>_cheat_sheet.md` or `patterns/dsa_cheat_sheets/NN_<slug>_cheat_sheet.md`.
- **Tier 2 Variation Note:** `<topic>/notes/<domain>/0X_<variation_slug>.md` (authored strictly write-behind after problem completion).

---

## 🗂️ PART 2 — Tier 0 Skeleton: The Topic Umbrella Master Guide (`U1–U10`)

Every Topic Umbrella Master Guide in `DSA_RUST` MUST contain **all 10 sections below in this exact order and with these exact headers**. Target length: **200–320 lines**.

> **The Golden Rule of Tier 0 (`U1` + `U2` + `U3` Before Everything Else):** Never throw a learner into a Python ↔ Rust Rosetta Stone (`U4`) or a 30-second routing tree (`U6`) before making them 100% comfortable with **what the data structure is, what its vocabulary means, how it looks physically, and how raw problem inputs become a data structure in memory (`U1` + `U2` + `U3`)**.

```markdown
# 🗂️ <Topic> Umbrella Master Guide — First-Principles Anatomy, 30s Routing & Rust Systems Paradigm

> **Primary Objective:** Within 30 seconds of reading any <Topic> interview prompt, visualize the underlying data structure from first principles, select its zero-cost Rust memory representation, route to the exact pattern domain, and know which approaches are mathematically disqualified.
> **Teaching Mode:** <⚡ Mode A (Fast-Track Rust Drill — DSA Mastered in Python) OR 🎓 Mode B (Full Hybrid Teaching — New DSA Frontier)>
> **Python ↔ Rust Anchor:** <1-sentence contrast between how CPython represents this structure on the heap vs. how Rust lays it out in contiguous/smart-pointer memory>

## 🧠 U1. First-Principles Data Structure Anatomy & Terminology Glossary
## 🏗️ U2. Memory Representations & Raw-Input Construction Blueprints
## ⚙️ U3. Primitive Data Structure Operations & Complexity Contract
## 🐍 U4. CPython ↔ Rust Systems Rosetta Stone & Visual Memory Layout
## 📈 U5. Grand Strategy Taxonomy & Cognitive Learning Curve (All Domains)
## 🧭 U6. 30-Second Unified Prompt-to-Domain Decision Tree
## ⚡ U7. Domain Contrast, Dual Invariant & Mathematical Disqualification Matrix
## 🛡️ U8. Compiler Enforcement, Chakravyuh & Runtime Panic Map
## 🗺️ U9. Curated Learning Sources, Domain Registry & Ownership Boundaries
## ⏳ U10. Concept Manifest Boundaries & Deferral Map
```

### 2.1 Section-by-Section Law for Tier 0 (`U1–U10`)

| ID | Section Header | Mandatory Contents & Pedagogical Role | Mode A (Topics 00–05) vs. Mode B (Topics 06–12) Calibration |
| :--- | :--- | :--- | :--- |
| **U1** | `🧠 U1. First-Principles Data Structure Anatomy & Terminology Glossary` | 1. **Structural Contrast:** 2–3 sentences contrasting this data structure against earlier structures (e.g., Linear 1-predecessor/1-successor vs. Tree hierarchical 1-parent/N-children vs. Graph arbitrary $V, E$ network with cycles and multi-parent convergence).<br>2. **1:1 Physical Metaphor:** Concrete real-world system (e.g., Corporate Org Chart for Trees, City Highway & Flight Network for Graphs, Emergency Triage Podium for Heaps).<br>3. **Complete Terminology Glossary Table:** Every foundational keyword (`Vertex/Node`, `Edge`, `Directed/Undirected`, `Weighted/Unweighted`, `Indegree/Outdegree`, `Path`, `Cycle`, `DAG`, `Connected Component`, `Leaf`, `Height`, `Depth`, etc.) defined in plain English (`4–12 words`) + mathematical notation.<br>4. **Cross-Cutting Anatomical ASCII Diagram:** Fenced ` ```text ` diagram labeling every anatomical part of the data structure. | **Mode B (Topics 06–12):** Full first-principles derivation (40–60 lines) assuming zero prior familiarity with the data structure.<br>**Mode A (Topics 00–05):** Concise 20-line structural recap linking back to the `DSA_PYTHON` umbrella + spotlighting how Rust's type system models the anatomy. |
| **U2** | `🏗️ U2. Memory Representations & Raw-Input Construction Blueprints` | **Answers "How do we actually represent and build this data structure from raw problem inputs?"**<br>1. Compare the 2–4 canonical ways problems hand you data (e.g., for Graphs: **Edge List** `[[u, v]]`, **Adjacency List** `Vec<Vec<usize>>`, **Weighted Adjacency List** `Vec<Vec<(usize, u64)>>`, **Adjacency Matrix** `Vec<Vec<i32>>`, and **Implicit 2D Grid** `grid[r][c]`; for Trees: `Option<Rc<RefCell<TreeNode>>>` vs. flat index arena; for Heaps: 0-indexed array math `2i+1, 2i+2`).<br>2. Explain *why* each representation is named what it is (e.g., why it is called an *Adjacency List*: index `u` owns a list of vertices immediately *adjacent* to `u`).<br>3. Show a fenced ASCII transformation diagram + minimal 10-line Rust initialization snippet converting raw LeetCode input into the working structure. | **Mandatory in BOTH Modes.** Even in Mode A, converting LeetCode inputs or manipulating `Option<Box<ListNode>>` / `Option<Rc<RefCell<TreeNode>>>` is the #1 source of Rust friction. |
| **U3** | `⚙️ U3. Primitive Data Structure Operations & Complexity Contract` | One table of the **fundamental operations on the data structure itself** (before any domain algorithm):<br>Columns: `Operation` · `Formal Name` · `What It Does` · `Time / Space Target` · `Idiomatic Rust Syntax` · `Borrow Mode (Read &T vs Write &mut T)` · `Python Equivalent`. | **Mandatory in BOTH Modes.** Establishes the O(1)/O(log N)/O(deg(u)) building blocks used by every downstream domain. |
| **U4** | `🐍 U4. CPython ↔ Rust Systems Rosetta Stone & Visual Memory Layout` | 1. **Rosetta Stone Table (`>= 6` rows):** `Python Idiom / Runtime` · `Rust Zero-Cost Idiom` · `Memory & Runtime Reality (CPython heap/refcount/GIL cost vs. Rust compile-time/cache-line reality)`.<br>2. **Fenced ASCII Memory Comparison Diagram:** Side-by-side layout of CPython (`PyObject*` pointer chasing) vs. Rust (`Vec<T>`, `VecDeque<T>`, `BinaryHeap<T>`, `Rc<RefCell<T>>` stack/heap layout). | **Mandatory in BOTH Modes.** Positioned at `U4` so the learner already understands the data structure (`U1–U3`) before comparing runtime memory layouts. |
| **U5** | `📈 U5. Grand Strategy Taxonomy & Cognitive Learning Curve (All Domains)` | 1. **Architectural Taxonomy Tree (` ```text `):** Visual map breaking the topic into its `N` pattern domains and listing the core archetypes inside each pillar.<br>2. **Cognitive Difficulty Curve (` ```text `):** `Complexity ▲` vs. `Phases ──►` plotting all domains in exact study order with anchor LC numbers.<br>3. **Strategic Phase Rationale:** 2–3 lines per phase explaining *why* Domain A is prerequisite to Domain B. | **Mandatory in BOTH Modes.** Gives the learner a complete mental map of the topic before solving Problem 1. |
| **U6** | `🧭 U6. 30-Second Unified Prompt-to-Domain Decision Tree` | One fenced ` ```text ` ASCII tree (`<= 40` lines) with 3–5 top-level questions routing any interview prompt to its owning **Domain Name + Tier 1 `cheat_sheet.md` path** (never raw code—that belongs in Tier 1). | **Mandatory in BOTH Modes.** |
| **U7** | `⚡ U7. Domain Contrast, Dual Invariant & Mathematical Disqualification Matrix` | Fuses `DSA_PYTHON` `U3/U6` and `learn_rust` `M5` into two coordinated tables:<br>1. **Dual Invariant Matrix:** `Domain` · `Guiding Algorithmic Invariant` · `Rust Ownership & Borrow Mode` · `Fatal Pythonic Trap` · `Time & Space Target`.<br>2. **Mathematical Disqualification Matrix:** `Domain` · `When to USE (Trigger Keywords)` · `When to AVOID (Disqualifiers)` · **`Why It Fails Mathematically`** · `Optimal Replacement`. | **Mandatory in BOTH Modes.** The *"Why It Fails Mathematically"* column is non-negotiable—it teaches the learner how to defend their choice in an SDE interview. |
| **U8** | `🛡️ U8. Compiler Enforcement, Chakravyuh & Runtime Panic Map` | Table of the topic's top 4–6 compiler/runtime traps:<br>Columns: `Exact Error / Panic Code` (`E0502`, `E0507`, `E0499`, `E0716`, `BorrowMutError`, `usize` underflow) · `Rule Violated / Chakravyuh Cause` · `Runtime Bug Prevented` · `10-Second Rust Mantra Fix`. | **Mandatory in BOTH Modes.** Treats `rustc` as co-teacher. |
| **U9** | `🗺️ U9. Curated Learning Sources, Domain Registry & Ownership Boundaries` | 1. **Curated Learning Sources (3–5 links):** Validated video/book/std-doc links with 1-line *"Why this source"*.<br>2. **Domain Registry Table:** `Domain` · `Tier 1 Cheat Sheet Link` · `# Archetypes` · `# Solved` · `Status (🟢/🟡/⏳)`.<br>3. **Cross-Domain Ownership Boundaries:** Explicit single-owner declarations for any problem that touches multiple domains (preventing double-counting). | **Mandatory in BOTH Modes.** |
| **U10** | `⏳ U10. Concept Manifest Boundaries & Deferral Map` | Table of any advanced Rust features (`unsafe`, raw pointers, `Arc`/`Mutex`, external crates like `petgraph`) or esoteric algorithms touched by this topic, marked `⏳ Deferred until <Topic>` or `❌ Avoided in Interviews` with the idiomatic `std` alternative. | **Mandatory in BOTH Modes.** Enforces `learn_rust/CONCEPT_MANIFEST.md`. |

---

## 🧮 PART 3 — Tier 1 Skeleton: The Domain / Ergonomic War Chest (`D1–D14`)

Every Tier 1 Cheat Sheet (`<topic>/notes/<domain>/cheat_sheet.md` or `patterns/*/*_cheat_sheet.md`) MUST contain **all 14 sections below in this exact order and with these exact headers**. Target length: **250–450 lines**.

> **The Golden Rule of Tier 1 (`D1` → `D5` → `D6` Before `D8` Code):** A Tier 1 Cheat Sheet is a self-contained war chest for **one** pattern domain. It must first explain the domain's physical mental model and terminology (`D1`), primitive operations (`D2`), progression (`D3`), routing (`D4`), archetype requirements (`D5`), and **the step-by-step mathematical/pointer recipe ("The Way", `D6`)** *before* showing Rust code templates (`D8`). Code never substitutes for explaining "The Way."

```markdown
# 🧩 <Domain / Family> Master Cheat Sheet — SDE Taxonomy, "The Way" & 30-Second Rust Invariants

> **Primary Objective:** Within 30 seconds of reading any <Domain> prompt, identify the exact archetype, state its mathematical invariant ("The Way") and Rust ownership contract, and execute the clean O(?) implementation from memory without compiler fights.
> **Master Guide:** [../00_<topic>_umbrella_master_guide.md](../00_<topic>_umbrella_master_guide.md) · **Domain Index:** [README.md](README.md)

## 🧠 D1. Core Mental Paradigm & Physical Metaphor Register (Domain Concept First)
## ⚙️ D2. Primitive Operations, Rust Ownership & Complexity Contract
## 📈 D3. Archetype Difficulty Curve & Progression Rationale
## 🧭 D4. 30-Second Prompt-to-Archetype Decision Tree
## ⚡ D5. Dual Archetype & Invariant Matrix (Algorithmic + Rust Borrow + Requirement)
## 📐 D6. Formula, State-Machine & "The Way" Bank (Plain English Before Math)
## 🐍 D7. CPython ↔ Rust Family Bridge & Visual Memory Model
## 🛠️ D8. Idiomatic Rust Syntax Bank (Manifest-Verified Templates)
## 🛡️ D9. Compiler Diagnostics & Chakravyuh Decoder Table
## ⚠️ D10. Condensed Dual Trap Archive (Algorithmic + Rust Traps in 3-Part Form)
## 📺 D11. Curated Learning Sources
## 🏆 D12. Domain Problem Library & Mastery Tracker
## ⏳ D13. Deferred Concepts (Manifest Boundary)
## 📎 D14. Tier 2 Variation Notes Directory
```

### 3.1 Section-by-Section Law for Tier 1 (`D0–D14`)

| ID | Section Header | Source Origin | Mandatory Contents & Quality Bar |
| :--- | :--- | :--- | :--- |
| **D0** | Title + 30s Promise + Tier Links | Both Laws (`D1` + `C1`) | Domain name; ONE blockquote promising archetype selection + "The Way" + zero-cost Rust execution in **30 seconds**; repo-relative up-link to Tier 0 Umbrella and sibling link to `README.md`. |
| **D1** | `🧠 D1. Core Mental Paradigm & Physical Metaphor Register` | `DSA_PYTHON` `D2` + `learn_rust` `C6` | 1. **Domain Concept & Vocabulary First:** 1–2 paragraphs explaining *what* this domain does from first principles, defining all domain-specific terms inline (`4–10 words` in parentheses on first use), and contrasting it against sibling domains (like `monotonic_stack_vs_queue.md`'s Retrospective Horizon vs. Rolling Window).<br>2. **Physical Metaphor Register:** One 1:1 physical analogy per mechanism in the domain (e.g., Pond Ripple for BFS, Spelunker's Thread for DFS, VIP Wristband at Queue Entry for Visited-at-Push). No technical formula before its physical metaphor! |
| **D2** | `⚙️ D2. Primitive Operations, Rust Ownership & Complexity Contract` | `DSA_PYTHON` `D3` + `learn_rust` `C4` | Table of the domain's core operations:<br>Columns: `Operation` · `Formal Name` · `What It Does` · `Complexity Target` · `Idiomatic Rust API & Receiver (&self / &mut self)` · `Python Equivalent`.<br>Must explicitly state the `Read ⇒ Shared Aliasing (&T)` vs. `Write ⇒ Exclusive Access (&mut T)` law. |
| **D3** | `📈 D3. Archetype Difficulty Curve & Progression Rationale` | `DSA_PYTHON` `D4` + `learn_rust` `C11` | Fenced ` ```text ` ASCII progression curve (`<= 25` lines) plotting all archetypes of THIS domain from `Phase 1 (Gentle)` to `Phase K (Steep / Boss)` with LC anchors, followed by a 1–2 line rationale per phase explaining why each archetype builds on the previous one. |
| **D4** | `🧭 D4. 30-Second Prompt-to-Archetype Decision Tree` | `DSA_PYTHON` `D5` + `learn_rust` `C3` | Fenced ` ```text ` ASCII decision tree (`<= 40` lines). Leaves MUST name: (1) Exact Archetype number & title, (2) Exact Rust container/type signature (e.g., `VecDeque<usize>`, `BinaryHeap<Reverse<(u64, usize)>>`), (3) 1-line mechanism, and (4) Anchor LC numbers. |
| **D5** | `⚡ D5. Dual Archetype & Invariant Matrix` | `DSA_PYTHON` `D6` + `learn_rust` `C4` | Two-part matrix covering every archetype in the domain:<br>• **5.1 Algorithmic Target & Requirement Matrix:** `Archetype` · `Trigger Keywords` · `Core Algorithmic Invariant` · **`Structural / Sentinel / Wrapper Requirement`** *(Mandatory column from `DSA_PYTHON` `D6`, e.g., "Visited marked at push time", "Padded 0-height sentinel", "Store indices not values", "`Reverse<T>` wrapper")* · `Complexity` · `Anchor Problems`.<br>• **5.2 Rust Ownership & Borrowing Matrix:** `Variable / Structure` · `Ownership / Borrow Mode` · `Lifetime / Guard Scope` · `Why This Model`. |
| **D6** | `📐 D6. Formula, State-Machine & "The Way" Bank` | `DSA_PYTHON` `D7` (The Crown Jewel) | **Previously missing in `DSA_RUST` Topic 07!** For EVERY archetype in the domain, provide:<br>1. **Plain-English Mechanism Sentence:** State how the archetype works in one clear sentence (no orphan formulas!).<br>2. **The Mathematical Equation / State-Machine Transition / Pointer Dance:** Display LaTeX (`$$...$$`) or numbered state-machine steps (`Phase 1 → Phase 2 → Phase 3`) that the learner can write by hand from memory.<br>3. **Base Case / Sentinel / Target Matrix Setup:** Explicit initialization state (and for complement/lookup problems, the **Universal Target Matrix**: $\text{Target} = 0 \implies \text{Lookup} == \text{Storage}$ vs. $\text{Target} \ne 0 \implies \text{Lookup} \ne \text{Storage}$). |
| **D7** | `🐍 D7. CPython ↔ Rust Family Bridge & Visual Memory Model` | `learn_rust` `C5` + `C8` + `DSA_PYTHON` `D9` | 1. **Family-Specific CPython ↔ Rust Delta Table:** Contrasts Python's runtime behavior for this specific family against Rust's compile-time/memory behavior.<br>2. **Fenced ` ```text ` Visual Memory & State Evolution Diagram:** Shows BOTH the physical Rust Stack/Heap/Guard layout AND a step-by-step state evolution trace (`Step 0 → Step 1 → Step 2`) of the data structure during execution. |
| **D8** | `🛠️ D8. Idiomatic Rust Syntax Bank (Manifest-Verified Templates)` | `DSA_PYTHON` `D8` + `learn_rust` `C7` | One minimal, self-contained runnable Rust pattern skeleton (`<= 25` lines) per archetype.<br>• Every invariant line MUST carry an inline comment.<br>• Every Rust adapter used (`.as_ref()`, `.take()`, `entry()`, `Reverse`, `Write as _`) MUST include its **4–12 word plain-English mantra**.<br>• Must pass the `CONCEPT_MANIFEST.md` Gate (Topics 00–07/08 unlocked syntax only). |
| **D9** | `🛡️ D9. Compiler Diagnostics & Chakravyuh Decoder Table` | `learn_rust` `C9` + `DSA_RUST` `AGENTS.md` §6.2 | Table decoding the exact `rustc` errors and circular compiler suggestions for this domain:<br>Columns: `Exact Diagnostic / Panic` · `Why It Happens / Circular Compiler Chakravyuh` · `Plain-English Mantra & 10-Second Fix`. |
| **D10** | `⚠️ D10. Condensed Dual Trap Archive (3-Part Form)` | `DSA_PYTHON` `D10` + `learn_rust` `C10` | Minimum **4 traps** per sheet, explicitly covering **both** Algorithmic/Mathematical traps and Rust Ergonomic traps, written in strict 3-part format:<br>• **What You Assumed (Mistake)**<br>• **What Mathematical Invariant / Compiler Saw (Why It Fails)**<br>• **10-Second Recall Mantra Fix** |
| **D11** | `📺 D11. Curated Learning Sources` | `learn_rust` `C2` | 2–4 validated links (NeetCode, William Fiset, Striver, Abdul Bari, Jon Gjengset, Rust Book/Std Docs) with a 1-line focus takeaway per link. |
| **D12** | `🏆 D12. Domain Problem Library & Mastery Tracker` | `DSA_PYTHON` `D11` | Table of all problems owned by THIS domain:<br>Columns: `#` · `Problem` · `LeetCode ID` · `Difficulty` · `Archetype` · `1-Line Mental Model & Key Rust Mantra` · `Code File Link` · `Tier 2 Note Link` · `Status (🟢/⏳)`. |
| **D13** | `⏳ D13. Deferred Concepts (Manifest Boundary)` | `learn_rust` `C11` | Lists any adjacent concepts or crates (`petgraph`, `rayon`, `unsafe`, advanced CP algorithms) deferred to future topics with `⏳ Deferred` markers. |
| **D14** | `📎 D14. Tier 2 Variation Notes Directory` | `DSA_PYTHON` `D12` + `learn_rust` `C12` | Bullet list linking down to every Tier 2 variation note (`0X_<variation>.md`) in the domain with a 1-line scope summary. Unsolved variations are marked `⏳ Planned (Write-Behind)`. |

---

## 📄 PART 4 — Tier 2 Interface: Write-Behind Variation Notes (`V1–V9`)

Tier 2 notes (`<topic>/notes/<domain>/0X_<variation>.md`) remain governed by `DSA_RUST/AGENTS.md` §4.3 (`V1–V9` Write-Behind Certificate) and are **never pre-generated before the learner solves the problem**. Tier 2 interacts with Tier 1 and Tier 0 through three mandatory Write-Behind sync feeds (Step 6 of the 6-Point Post-Problem Sync):

1. **Formula & Invariant Feed (`V3` → `D6`):** Any new mathematical edge-case invariant or state-machine nuance discovered while solving the problem is distilled into `D6 (Formula, State-Machine & "The Way" Bank)`.
2. **Dual Pitfall Feed (`V7` → `D9` / `D10`):** Every real algorithmic bug (`V7 Part A`) and `rustc` borrow-checker Chakravyuh (`V7 Part B`) encountered by the learner in Section 3 is condensed into its 3-part recall form in `D10 (Condensed Dual Trap Archive)` and `D9 (Compiler Diagnostics Table)`.
3. **Problem Library & Counter Feed (`V1` → `D12` → `U9` → `README.md`):** The solved `.rs` file and new Tier 2 note are linked in `D12`, and the solved counter increments in `U9`, `<topic>/README.md`, and root `DSA_RUST/README.md`.

---

## ✍️ PART 5 — Universal Writing & Pedagogical Laws (The Expressiveness Contract)

Every section of every sheet in `DSA_RUST` MUST obey these 12 writing laws. A sheet that has all the right headers but violates these rules is **defective**:

1. **Data Structure First, Algorithm Second, Rust Syntax Third:** Never introduce an algorithm (e.g., Dijkstra, Kahn's TopoSort, Monotonic Stack) or a Rust container (`BinaryHeap<Reverse<T>>`, `Vec<Vec<usize>>`) without first explaining the underlying data structure, its vocabulary terms, and its physical mental model.
2. **Physical Metaphor Before Mathematics or Code:** Every abstract structure and every algorithmic mechanism must open with a concrete 1:1 physical analogy (e.g., Corporate Org Chart, Pond Ripple, VIP Wristband at Queue Entry, Wishbone Mountain Ridge) whose parts map directly onto the data movement.
3. **No Orphan Formulas:** Every mathematical equation (`$$...$$`) or index calculation (`(i - 1) / 2`, `(head + count - 1) % K`, `W = R - L - 1`) MUST be preceded by a plain-English sentence stating what it computes and why it holds.
4. **Plain English Before Code ("The Way" Rule):** Code illustrates; it never replaces explanation. The learner must be able to read `D6 ("The Way")` and hand-write the algorithm's logic on paper before looking at `D8 (Syntax Bank)`.
5. **Inline Jargon & Rust Mantra Definitions (4–12 Words):** Every technical DSA term (e.g., *in-degree*, *topological ordering*, *relaxation*, *cut property*) and every Rust adapter (`.as_ref()`, `.take()`, `std::mem::replace`, `Reverse<T>`, `entry()`, `Write as _`) gets a 4–12 word plain-English meaning in parentheses on first mention.
6. **Dual Invariant Awareness Everywhere:** Every domain and archetype must state BOTH:
   - **The Algorithmic Invariant:** What mathematical property remains true at the start and end of every loop iteration or recursive call.
   - **The Rust Ownership & Borrow Invariant:** `Operation = Read ⇒ Shared Aliasing (&T)` vs. `Operation = Write ⇒ Exclusive Access (&mut T)` (plus guard drop points when `RefCell` is used).
7. **Target Matrix & Disqualification Awareness:**
   - For complement, prefix-sum, or modular lookup patterns, state whether $\text{Target} = 0 \implies \text{Lookup Key} == \text{Storage Key}$ or $\text{Target} \ne 0 \implies \text{Lookup Key} \ne \text{Storage Key}$.
   - Always state when a pattern is **mathematically disqualified** (e.g., why Dijkstra fails on negative weights; why BFS fails on weighted graphs; why Sliding Window fails with negative numbers).
8. **Answer First & Self-Contained Sections:** Open every section with 1–2 sentences carrying the core takeaway. Never write *"as mentioned above"*—each section must be 100% self-contained for 30-second recall after months away.
9. **One Rule Per Bullet & Scannable Tables:** Never pack multiple rules into a single paragraph-bullet. Keep table cells concise (`<= 2` lines per cell).
10. **Fenced Monospace ASCII Diagrams Only (` ```text `):** Never use Mermaid in reference sheets. Every ASCII diagram must open with a `Title:` line inside a ` ```text ` code fence and show structural/spatial information that prose alone did not already say.
11. **Strictly Repo-Relative Verified Links:** Every inter-document link in `DSA_RUST` files on disk must be a repo-relative path (`./01_x.md`, `../00_graphs_umbrella_master_guide.md`), never an unclickable `file:///` or `/home/...` path.
12. **The `CONCEPT_MANIFEST.md` Gate:** Every Rust type, method, trait, and operator in `U2`, `U3`, `U4`, and `D8` must belong to the cumulative unlocked topics in `learn_rust/CONCEPT_MANIFEST.md` (Topics 00–07 mastered, Topic 08 active). Future or banned constructs (`unsafe`, raw pointers, external crates) are quarantined strictly to `U10` / `D13`.

---

## 🛠️ PART 6 — Exemplar Repair Blueprint: How `07_graphs` Umbrella (`U1–U3`) Should Be Written Under This Law

To demonstrate the exact difference between the old `07_graphs/notes/graphs_umbrella_master_guide.md` (which skipped explaining Graphs) and this fused law, below is the canonical **Sections `U1–U3` Blueprint for Topic 07 (`Graphs`)** ready to drop into `07_graphs/notes/00_graphs_umbrella_master_guide.md`:

### Exemplar `U1`: First-Principles Graph Anatomy & Terminology Glossary

In **Linear Data Structures** (Arrays, Linked Lists, Stacks, Queues), every element has at most **1 predecessor and 1 successor**. In **Trees** (`DSA_PYTHON/05_trees`), hierarchy branches strictly downward: every node has **exactly 1 parent** (except the Root, which has 0), **0 or more children**, and **zero cycles** ($E = V - 1$).

A **Graph** $G = (V, E)$ removes all hierarchy restrictions. Any node can connect to **any other node** in any direction, form closed loops (**cycles**), have **multiple parents**, or float in completely separate islands (**disconnected components**). Every Tree is a special restricted Graph (connected, undirected, acyclic), but not every Graph is a Tree.

- **Physical Metaphor — The Global Flight & Highway Network:**
  - **Vertices / Nodes ($V$):** Airports or cities (`0, 1, 2, ..., n - 1`).
  - **Edges ($E$):** Flights or highways connecting two cities `(u, v)`.
  - **Undirected Edge (`u <──► v`):** A two-way highway between Kanpur and Delhi—if you can drive from `u` to `v`, you can drive back from `v` to `u`.
  - **Directed Edge (`u ──► v`):** A one-way flight or a Cargo crate dependency (`A` must compile before `B`)—going from `u` to `v` does NOT let you go from `v` to `u`.
  - **Edge Weight ($w$):** The toll cost, distance in kilometers, or flight duration on edge `(u, v)`.

| Graph Term | Plain-English Meaning (4–12 Words) | Mathematical / Structural Property |
| :--- | :--- | :--- |
| **Vertex (`u`, `v`)** | A single node or intersection in the network. | Total count $V = \|V\|$ (usually labeled $0 \dots N-1$). |
| **Edge (`(u, v)`)** | A connection linking vertex `u` to vertex `v`. | Total count $E = \|E\|$; in simple graphs $0 \le E \le V(V-1)$. |
| **Adjacent (Neighbors)** | Two vertices directly connected by a single edge. | `v` is adjacent to `u` iff $(u, v) \in E$. |
| **Degree (`deg(u)`)** | Number of edges touching vertex `u` (undirected). | Sum of all degrees $= 2E$ (every edge has 2 endpoints). |
| **In-Degree (`in_deg[u]`)** | Number of incoming arrows pointing **into** `u` (`x ──► u`). | In prerequisite problems: how many dependencies `u` is waiting on! |
| **Out-Degree (`out_deg[u]`)** | Number of outgoing arrows leaving **from** `u` (`u ──► y`). | Equals `graph[u].len()` in a directed adjacency list. |
| **Path** | Sequence of edges connecting a start node to a target. | Simple path: no repeated vertices along the walk. |
| **Cycle** | A path that starts and ends at the exact same vertex. | Prevents valid topological ordering; causes infinite loops without `visited`. |
| **DAG (Directed Acyclic Graph)** | Directed graph with one-way arrows and **zero cycles**. | The ONLY graph family that admits a valid Topological Sort. |
| **Connected Component** | An isolated island of nodes reachable from one another. | Undirected graph has $k \ge 1$ disjoint islands (LC #200, LC #547). |
| **Sparse vs. Dense Graph** | Few connections ($E \ll V^2$) vs. nearly all-to-all ($E \approx V^2$). | Sparse $\implies$ Adjacency List (`Vec<Vec<usize>>`); Dense $\implies$ Matrix. |

```text
Title: Visual Anatomy of Trees vs. Undirected Graphs vs. Directed Acyclic Graphs (DAG)
========================================================================================
1. TREE (Strict Hierarchy)     2. UNDIRECTED GRAPH (2-Way + Cycle)   3. DIRECTED GRAPH / DAG (1-Way)
        [0] (Root)                  [0] ─── [1]     [4]                 [0] ──► [1]
       /   \                         │     / │       │                   │       │
     [1]   [2]                       │   /   │       │ (Island 2)        ▼       ▼
    /                               [2] ─── [3]     [5]                 [2] ──► [3]
  [3] (Leaf)
• 1 parent per node            • Cycle: 0-1-2-0 & 1-2-3-1           • In-degree[3] = 2 (from 1, 2)
• Acyclic, Connected           • 2 Connected Components             • Out-degree[0] = 2 (to 1, 2)
• E = V - 1 (3 = 4 - 1)        • Two-way edges: (u,v) and (v,u)     • Multi-parent convergence at [3]
========================================================================================
```

### Exemplar `U2`: Memory Representations & Raw-Input Construction Blueprints

In LeetCode and production systems, a graph is rarely handed to you ready-to-traverse. You are given a **raw input format** (usually an **Edge List** `edges = [[0, 1], [0, 2], [1, 2]]` or a **2D Grid** `grid[r][c]`) and you must build the **Adjacency List** yourself before running BFS, DFS, TopoSort, or Dijkstra.

- **Why is it called an "Adjacency List"?**
  Because for every vertex `u` from `0` to `n - 1`, `graph[u]` stores a **list of all vertices immediately adjacent to `u`** (its 1-hop neighbors). Instead of scanning all $E$ edges on every step ($\mathcal{O}(E)$ per node), `graph[u]` hands you `u`'s exact neighbors in $\mathcal{O}(\text{deg}(u))$ time!

```text
Title: Raw Edge List Input ──► Contiguous Rust Adjacency List (Vec<Vec<usize>>)
========================================================================================
RAW LEETCODE INPUT: n = 4, edges = [[0, 1], [0, 2], [1, 2], [2, 3]] (Undirected)

STEP 1: Allocate n=4 empty neighbor buckets:  let mut graph = vec![vec![]; n];
STEP 2: For each [u, v], push v into graph[u] AND (if undirected) u into graph[v]:

  Vertex u (Index)    Adjacent Neighbors Bucket (graph[u])
  ┌──────────────┐    ┌─────────────┐
  │ graph[0]     ├───►│ [ 1, 2 ]    │  (0 connects to 1 and 2)
  ├──────────────┤    ├─────────────┤
  │ graph[1]     ├───►│ [ 0, 2 ]    │  (1 connects to 0 and 2)
  ├──────────────┤    ├─────────────┤
  │ graph[2]     ├───►│ [ 0, 1, 3 ] │  (2 connects to 0, 1, and 3)
  ├──────────────┤    ├─────────────┤
  │ graph[3]     ├───►│ [ 2 ]       │  (3 connects only to 2)
  └──────────────┘    └─────────────┘
========================================================================================
```

| Representation | Rust Type Signature | Space Cost | Neighbor Lookup | Edge Check `(u,v)` | When to Choose in Interviews |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1. Unweighted Adjacency List** | `Vec<Vec<usize>>` | $\mathcal{O}(V + E)$ | $\mathcal{O}(\text{deg}(u))$ ⚡ | $\mathcal{O}(\text{deg}(u))$ | **Default (90% of problems):** BFS, DFS, Kahn's TopoSort on unweighted graphs. |
| **2. Weighted Adjacency List** | `Vec<Vec<(usize, u64)>>` | $\mathcal{O}(V + E)$ | $\mathcal{O}(\text{deg}(u))$ ⚡ | $\mathcal{O}(\text{deg}(u))$ | **Weighted Shortest Path / Prim's MST:** Stores `(neighbor_id, weight)` tuples. |
| **3. Raw Edge List** | `Vec<(u64, usize, usize)>` | $\mathcal{O}(E)$ | $\mathcal{O}(E)$ ❌ | $\mathcal{O}(E)$ | **Kruskal's MST & Bellman-Ford:** Sort edges by weight `(w, u, v)` or relax all edges. |
| **4. Adjacency Matrix** | `Vec<Vec<i32>>` | $\mathcal{O}(V^2)$ | $\mathcal{O}(V)$ | $\mathcal{O}(1)$ ⚡ | **Dense graphs ($V \le 400$):** Floyd-Warshall all-pairs shortest path or given matrix input. |
| **5. Implicit 2D Grid** | `&[Vec<char>]` / `&[Vec<i32>]` | $\mathcal{O}(1)$ extra | $\mathcal{O}(1)$ (4 dirs) | $\mathcal{O}(1)$ | **Grid Islands / Rotten Oranges:** Every cell `(r, c)` is a vertex; `up/down/left/right` are edges! |

```rust
// Canonical 10-Second Graph Construction Blueprints from Raw LeetCode Edge Lists:
pub fn build_graphs(n: usize, edges: &[Vec<i32>], weighted: &[Vec<i32>]) {
    // 1. UNDIRECTED Unweighted Graph: push BOTH directions (u -> v and v -> u)
    let mut undir_graph: Vec<Vec<usize>> = vec![vec![]; n];
    for edge in edges {
        let (u, v) = (edge[0] as usize, edge[1] as usize);
        undir_graph[u].push(v);
        undir_graph[v].push(u);
    }

    // 2. DIRECTED Unweighted Graph + In-Degree Array (for Kahn's TopoSort)
    let mut dir_graph: Vec<Vec<usize>> = vec![vec![]; n];
    let mut in_degree: Vec<u32> = vec![0; n];
    for edge in edges {
        let (u, v) = (edge[0] as usize, edge[1] as usize); // u -> v
        dir_graph[u].push(v);
        in_degree[v] += 1; // v gains 1 incoming prerequisite!
    }

    // 3. WEIGHTED Directed Graph (for Dijkstra): stores (neighbor, weight)
    let mut weight_graph: Vec<Vec<(usize, u64)>> = vec![vec![]; n];
    for edge in weighted {
        let (u, v, w) = (edge[0] as usize, edge[1] as usize, edge[2] as u64);
        weight_graph[u].push((v, w));
    }
}
```

---

## 🚚 PART 7 — `DSA_RUST` Migration & Alignment Work Order (`06_heaps` & `07_graphs`)

To bring the existing `DSA_RUST` repository into 100% compliance with this fused law without losing a single line of existing work:

| Priority | Target File(s) in `DSA_RUST` | Current State Defect | Required Action Under This Fused Law |
| :--- | :--- | :--- | :--- |
| **P0 (Foundation)** | `DSA_RUST/reports/cheatsheet_for_cheatsheet.md` & `DSA_RUST/AGENTS.md` §4 | `reports/` folder is missing on disk; `AGENTS.md` §4 inlines the old `learn_rust`-only `M1–M8` / `C1–C12` headers. | Place this file at `DSA_RUST/reports/cheatsheet_for_cheatsheet.md` and update `AGENTS.md` §4 to reference `U1–U10` (Tier 0) and `D1–D14` (Tier 1). |
| **P1 (Active Topic 07 — Graphs)** | `07_graphs/notes/graphs_umbrella_master_guide.md` | Uses `M1–M8`; skips Graph anatomy, terminology glossary, adjacency list derivation, and Disqualification Matrix. | Upgrade to `U1–U10`: prepend the Exemplar `U1–U3` sections above, add the Mathematical Disqualification Matrix in `U7`, and keep all existing Rosetta/Curve/Compiler tables intact. |
| **P1 (Active Topic 07 Domain Sheets)** | `graph_traversal/cheat_sheet.md`, `topological_sort/cheat_sheet.md`, `shortest_path/cheat_sheet.md`, `union_find/cheat_sheet.md`, `mst_advanced/cheat_sheet.md` | Uses `C1–C12`; missing `D1` domain concept intro, `D2` primitive operations table, `D3` difficulty curve, `D5` requirement column, and `D6` Formula/"The Way" Bank. | Upgrade to `D1–D14`: add `D1` domain concept primer above the metaphors, add `D2` operations contract, add `D3` mini progression curve, and add `D6` ("The Way" Formula/State-Machine Bank) before `D8` Rust templates. |
| **P2 (Completed Topic 06 — Heaps)** | `06_heaps/notes/heaps_umbrella_master_guide.md` & 4 domain sheets (`heap_fundamentals`, `top_k_elements`, `two_heaps`, `k_way_merge`) | Uses `DSA_PYTHON` `U1–U8` / `D1–D11` headers; missing `U8`/`D9` Compiler Diagnostics table, `U9`/`D11` Curated Sources, `U10`/`D13` Deferred Concepts, and has `"Before writing import heapq"` typo in `heaps_umbrella_master_guide.md`. | Preserve 100% of the existing paradigms, formulas, templates, traps, and 12 solved problem links; add the missing Rust Compiler Diagnostics (`U8`/`D9`), Curated Sources (`U9`/`D11`), and Deferral sections (`U10`/`D13`), and fix the `import heapq` typo to `use std::collections::BinaryHeap`. |
| **P3 (Mode A Topics 00–05 & Future Mode B Topics 08–12)** | `05_trees/` through `12_sorting_searching/` | Not yet instantiated with Tier 0/Tier 1 sheets. | Whenever a topic is activated, follow the **New Topic Instantiation Checklist (Part 8)** below using `U1–U10` and `D1–D14` from day one. |

---

## 🆕 PART 8 — New Topic Instantiation Checklist (`DSA_RUST`)

Whenever activating a new topic folder in `DSA_RUST` (whether a Mode B New Frontier topic `08_tries`–`12_sorting_searching` or a Mode A Rust Ergonomics Drill topic `00_fundamentals`–`05_trees`), execute these steps **before** scaffolding the first `.rs` problem file:

```text
Title: DSA_RUST New Topic Activation Protocol (Mandatory Sequence)
========================================================================================
[ ] 1. Check Mode & Manifest Gate:
       • Identify Mode A (Topics 00–05) vs. Mode B (Topics 06–12).
       • Verify all planned Rust types/methods against learn_rust/CONCEPT_MANIFEST.md.
[ ] 2. Author Tier 0 Topic Umbrella (<topic>/notes/00_<topic>_umbrella_master_guide.md):
       • Must follow U1–U10 in exact order.
       • U1 & U2 MUST explain the Data Structure itself, its terminology glossary,
         anatomical ASCII diagram, and how raw problem inputs map to Rust memory
         BEFORE U4 (Rosetta Stone) or U6 (Decision Tree).
[ ] 3. Author Tier 1 Domain War Chests (<topic>/notes/<domain>/cheat_sheet.md):
       • Must follow D1–D14 in exact order for each domain in U9.
       • D6 (Formula, State-Machine & "The Way" Bank) MUST precede D8 (Rust Templates).
       • Mark unsolved problems and Tier 2 notes honestly with ⏳.
[ ] 4. Verify Repo-Relative Links:
       • Ensure all links between root README.md, <topic>/README.md, Tier 0, and
         Tier 1 are strictly repo-relative and resolve cleanly.
[ ] 5. Grow via Write-Behind 6-Point Sync (AGENTS.md §6.6):
       • As each problem is solved in Section 3, author its Tier 2 note (V1–V9) and
         feed its formulas/pitfalls/links up into Tier 1 (D6, D9, D10, D12) and Tier 0 (U9).
========================================================================================
```