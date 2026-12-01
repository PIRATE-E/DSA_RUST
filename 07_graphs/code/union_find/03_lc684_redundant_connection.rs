#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANTS & RUST ERGONOMIC MANTRAS
//! ============================================================================
//! Problem:   LeetCode #684 — Redundant Connection (Medium)
//! Domain:    Topic 07 (Graphs) / Domain 4: Union-Find (Chapter 4A Extra Rep)
//! Target:    https://leetcode.com/problems/redundant-connection/
//!
//! Problem Statement:
//!   In this problem, a **tree** is an undirected graph that is connected and
//!   has NO cycles.
//!
//!   You are given a graph that started as a tree with `n` nodes labeled from
//!   **`1` to `n`**, with **ONE additional edge** added. The added edge connects
//!   two different existing vertices (`1 <= ai < bi <= n`) and was not already
//!   present.
//!
//!   The graph is given as an array `edges` of length `n` where
//!   `edges[i] = [ai, bi]` means there is an undirected road between `ai` and `bi`.
//!
//!   Return an edge `[ai, bi]` that can be removed so that the resulting graph
//!   is a valid tree of `n` nodes. If multiple edges belong to the cycle, return
//!   the edge that occurs **LAST** in the `edges` input list.
//!
//! Constraints:
//!   - n == edges.len()
//!   - 3 <= n <= 1000
//!   - edges[i].len() == 2
//!   - 1 <= ai < bi <= edges.len()   <-- NOTE: 1-INDEXED NODE LABELS!
//!   - ai != bi
//!   - No duplicate edges, and the graph is guaranteed connected.
//!
//! Complexity Targets:
//!   - Time:  O(N * alpha(N))  — Single left-to-right pass over `edges` (`N` edges).
//!     The very first edge whose endpoints ALREADY share the same root is
//!     the cycle-closer!
//!   - Space: O(N)             — `parent` (and optional `rank`) of length `N + 1`.
//!
//! Core Algorithmic Invariants:
//!   1. Tree Edge Count Law:
//!      A connected tree of `n` nodes has strictly `n - 1` edges. Since `edges`
//!      has length `n`, there is ALWAYS **exact 1 redundant cycle-closing edge**.
//!   2. Cycle-Closing Edge = Last Edge of the Cycle:
//!      Because we process `edges` strictly left-to-right starting from `n`
//!      isolated nodes, the FIRST edge `(u, v)` we see where `find(u) == find(v)`
//!      is guaranteed to be the **LAST** edge of the cycle in input order!
//!      (Why? Every earlier edge of the cycle had NOT closed the loop yet!)
//!   3. `union(u, v) -> bool` Return Value Is the Star Here:
//!      On #547 we read `count`. On #684 we listen to `if !uf.union(u, v)`!
//!      When `union(u, v)` returns `false`, `(u, v)` just formed a redundant loop.
//!
//! Rust Ergonomics & 1-Indexing Trap:
//!   - Nodes are `1..=n` (NOT `0..n`). Either:
//!     - (a) Allocate `UnionFind::new(n + 1)` (index `0` sits harmlessly unused), OR
//!     - (b) Subtract `1` on ingest (`edge[0] as usize - 1`).
//!
//!     Using `n + 1` avoids index math noise completely!
//!   - Cast input `i32` -> `usize` once when unpacking `(edge[0] as usize, edge[1] as usize)`
//!     and return `edge.clone()` (or `vec![edge[0], edge[1]]`) directly.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 03_lc684_redundant_connection
//! ============================================================================

// ==============================================================================
// 📦 SECTION 1: DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// WHAT: LC #684 passes `Vec<Vec<i32>>` directly and returns `Vec<i32>`, so LeetCode
//       defines no custom helper struct outside `Solution`.
// WHY:  Writing your own `UnionFind` (or `find`/`union` helpers) inside Section 3
//       keeps your Section 3 code 100% ready to paste straight into LeetCode.

// ==============================================================================
// 🛠️ SECTION 2: RICH TUI DIAGNOSTICS, VISUALIZERS & INVARIANT VALIDATORS
// ==============================================================================

pub mod rich_console {
    use comfy_table::{
        Attribute, Cell, Color, ContentArrangement, Table, modifiers::UTF8_ROUND_CORNERS,
        presets::UTF8_FULL,
    };
    use owo_colors::OwoColorize;
    use similar::{ChangeTag, TextDiff};
    use std::cell::RefCell;
    use std::fs;
    use std::panic::{self, AssertUnwindSafe};

    /// Captures exact panic message, file:line:col, and source-code window.
    #[derive(Debug, Clone, Default)]
    pub struct CrashDiagnostic {
        pub message: String,
        pub file: String,
        pub line: u32,
        pub col: u32,
        pub source_window: String,
    }

    thread_local! {
        static LAST_CRASH: RefCell<Option<CrashDiagnostic>> = const { RefCell::new(None) };
    }

    /// Reads the `.rs` file around `target_line` and builds a 5-line highlighted snippet.
    pub fn extract_source_window(file_path: &str, target_line: u32) -> String {
        let Ok(content) = fs::read_to_string(file_path) else {
            return format!("  (Source file `{file_path}` unavailable)");
        };
        let lines: Vec<&str> = content.lines().collect();
        let idx = (target_line as usize).saturating_sub(1);
        let start = idx.saturating_sub(2);
        let end = (idx + 3).min(lines.len());

        let mut out = String::new();
        for (i, code) in lines.iter().enumerate().take(end).skip(start) {
            let line_no = i + 1;
            if line_no == target_line as usize {
                out.push_str(&format!(
                    "  {} {:>4} │ {}\n",
                    ">>>".bold().bright_red(),
                    line_no.bold().bright_yellow(),
                    code.bold().bright_white()
                ));
            } else {
                out.push_str(&format!(
                    "      {:>4} │ {}\n",
                    line_no.dimmed(),
                    code.dimmed()
                ));
            }
        }
        out.trim_end().to_string()
    }

    /// Installs a silent panic hook recording crash location and source snippet.
    pub fn install_panic_hook() {
        panic::set_hook(Box::new(|info| {
            let message = if let Some(s) = info.payload().downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "Unexpected runtime panic".to_string()
            };

            let (file, line, col, source_window) = if let Some(loc) = info.location() {
                let f = loc.file().to_string();
                let l = loc.line();
                let c = loc.column();
                let win = extract_source_window(&f, l);
                (f, l, c, win)
            } else {
                ("unknown".to_string(), 0, 0, String::new())
            };

            LAST_CRASH.with(|cell| {
                *cell.borrow_mut() = Some(CrashDiagnostic {
                    message,
                    file,
                    line,
                    col,
                    source_window,
                });
            });
        }));
    }

    /// Executes learner code inside `catch_unwind`, returning `Ok(R)` or `Err(CrashDiagnostic)`.
    pub fn run_captured<F, R>(f: F) -> Result<R, CrashDiagnostic>
    where
        F: FnOnce() -> R,
    {
        LAST_CRASH.with(|cell| *cell.borrow_mut() = None);
        match panic::catch_unwind(AssertUnwindSafe(f)) {
            Ok(res) => Ok(res),
            Err(_) => {
                let diag = LAST_CRASH
                    .with(|cell| cell.borrow_mut().take())
                    .unwrap_or_else(|| CrashDiagnostic {
                        message: "Unknown runtime panic".to_string(),
                        ..Default::default()
                    });
                Err(diag)
            }
        }
    }

    /// Renders a UTF-8 rounded-corner panel via `comfy_table`.
    pub fn print_panel(title: &str, body: &str, border_color: Color) {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic);

        if !title.is_empty() {
            table.set_header(vec![
                Cell::new(title)
                    .fg(border_color)
                    .add_attribute(Attribute::Bold),
            ]);
        }
        table.add_row(vec![Cell::new(body)]);
        println!("{table}");
    }

    /// Produces a colored inline diff between Expected and Observed strings using `similar`.
    pub fn format_diff(expected: &str, actual: &str) -> String {
        let diff = TextDiff::from_words(expected, actual);
        let mut out = String::new();
        for change in diff.iter_all_changes() {
            match change.tag() {
                ChangeTag::Equal => out.push_str(&format!("{}", change.value().dimmed())),
                ChangeTag::Delete => out.push_str(&format!(
                    "{}",
                    format!("[-{}]", change.value()).bold().bright_green()
                )),
                ChangeTag::Insert => out.push_str(&format!(
                    "{}",
                    format!("[+{}]", change.value()).bold().bright_red()
                )),
            }
        }
        out
    }

    /// Renders a structured failure diagnostic panel with diff, invariant alert, and source crash window.
    pub fn render_failure_diagnostic(
        test_id: &str,
        step_description: &str,
        expected_output: &str,
        actual_output: &str,
        state_snapshot: &str,
        invariant_error: Option<&str>,
        crash: Option<&CrashDiagnostic>,
    ) {
        let mut diag = Table::new();
        diag.load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec![
                Cell::new(format!("❌ TEST FAILED: {test_id}"))
                    .fg(Color::Red)
                    .add_attribute(Attribute::Bold),
                Cell::new("DIAGNOSTIC DETAILS — EXPECTED TARGET VS. INNER ACTUAL REALITY")
                    .fg(Color::Yellow)
                    .add_attribute(Attribute::Bold),
            ]);

        diag.add_row(vec![
            Cell::new("Failing Input / Scenario")
                .fg(Color::Yellow)
                .add_attribute(Attribute::Bold),
            Cell::new(step_description)
                .fg(Color::Cyan)
                .add_attribute(Attribute::Bold),
        ]);
        diag.add_row(vec![
            Cell::new("Expected Target")
                .fg(Color::Yellow)
                .add_attribute(Attribute::Bold),
            Cell::new(expected_output)
                .fg(Color::Green)
                .add_attribute(Attribute::Bold),
        ]);
        diag.add_row(vec![
            Cell::new("Inner Actual Reality")
                .fg(Color::Yellow)
                .add_attribute(Attribute::Bold),
            Cell::new(actual_output)
                .fg(Color::Red)
                .add_attribute(Attribute::Bold),
        ]);

        if expected_output != actual_output && crash.is_none() {
            diag.add_row(vec![
                Cell::new("Token Diff (-Exp / +Act)").fg(Color::Yellow),
                Cell::new(format_diff(expected_output, actual_output)),
            ]);
        }

        if let Some(inv) = invariant_error {
            diag.add_row(vec![
                Cell::new("Broken Invariant")
                    .fg(Color::Red)
                    .add_attribute(Attribute::Bold),
                Cell::new(inv).fg(Color::Red).add_attribute(Attribute::Bold),
            ]);
        }

        if let Some(c) = crash {
            diag.add_row(vec![
                Cell::new("Panic / Exception")
                    .fg(Color::Red)
                    .add_attribute(Attribute::Bold),
                Cell::new(&c.message)
                    .fg(Color::Red)
                    .add_attribute(Attribute::Bold),
            ]);
            diag.add_row(vec![
                Cell::new("Crash Location")
                    .fg(Color::Yellow)
                    .add_attribute(Attribute::Bold),
                Cell::new(format!("{}:{}:{}", c.file, c.line, c.col))
                    .fg(Color::Magenta)
                    .add_attribute(Attribute::Bold),
            ]);
            if !c.source_window.is_empty() {
                diag.add_row(vec![
                    Cell::new("Failing Source Code")
                        .fg(Color::Cyan)
                        .add_attribute(Attribute::Bold),
                    Cell::new(&c.source_window),
                ]);
            }
        }

        if !state_snapshot.is_empty() {
            diag.add_row(vec![
                Cell::new("Edge Stream Snapshot")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

pub mod redundant_edge_visualizers {
    use owo_colors::OwoColorize;

    /// Renders the 1-indexed edge stream (`edges.len() == N` nodes labeled `1..=N`).
    pub fn visualize_edge_stream(edges: &[Vec<i32>]) -> String {
        let n = edges.len();
        let mut out = String::new();
        out.push_str(&format!(
            "  Nodes: {} (labeled 1..={n}) | Incoming Edges: {} (Tree needs {})\n",
            n.bold().cyan(),
            n.bold().yellow(),
            n.saturating_sub(1).bold().green()
        ));

        if n > 12 {
            let head: Vec<String> = edges
                .iter()
                .take(8)
                .map(|e| format!("[{},{}]", e[0], e[1]))
                .collect();
            let tail: Vec<String> = edges
                .iter()
                .skip(n.saturating_sub(3))
                .map(|e| format!("[{},{}]", e[0], e[1]))
                .collect();
            out.push_str(&format!(
                "  Edge Stream (N={n}): {} ... {}",
                head.join(" -> ").cyan(),
                tail.join(" -> ").bright_yellow()
            ));
            return out;
        }

        out.push_str("  Step │ Edge [u, v] │ Note\n");
        out.push_str("  ─────┼─────────────┼──────────────────────────────────────────────\n");
        for (idx, e) in edges.iter().enumerate() {
            let step = idx + 1;
            let edge_str = format!("[{}, {}]", e[0], e[1]);
            out.push_str(&format!(
                "  {:>4} │ {:<11} │ {}\n",
                step.dimmed(),
                edge_str.bold().cyan(),
                "1-indexed undirected road".dimmed()
            ));
        }
        out.trim_end().to_string()
    }

    /// Validates that the returned edge has length 2, exists in `edges`, and matches the last cycle-closer.
    pub fn validate_redundant_edge_invariants(
        edges: &[Vec<i32>],
        actual: &[i32],
        expected: &[i32],
    ) -> Result<(), String> {
        if actual.len() != 2 {
            return Err(format!(
                "Invalid output shape: expected a 2-element edge [u, v], got len={} ({actual:?}).",
                actual.len()
            ));
        }

        if !edges.iter().any(|e| e.as_slice() == actual) {
            return Err(format!(
                "Returned edge {actual:?} does NOT exist in input `edges` (remember: 1-indexed [u, v], and preserve [u, v] order!)."
            ));
        }

        if actual != expected {
            return Err(format!(
                "Wrong edge selected: got {actual:?}, expected {expected:?} (remember: return the edge appearing LAST in input that closes the cycle!)."
            ));
        }

        Ok(())
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (SACRED ZONE — WRITE YOUR LOGIC HERE)
// ==============================================================================
//
// Architectural Blueprint (First Principles -> Live Cycle Detection with DSU):
//
// 1. Watch Out for `1`-Based Node Labels (`1..=n`)!
//    - In LC #547, cities were `0..n`. Here, nodes are `1..=edges.len()`!
//    - Easiest Rust defense: initialize `parent` of length `n + 1` (`(0..=n).collect()`),
//      where index `0` simply sits unused and nodes `1..=n` map directly with ZERO `- 1` bugs!
//
// 2. Make `union(u, v)` Return a `bool` (Did a New Merge Happen?):
//    - `true`  ──► `u` and `v` were in DIFFERENT components -> merged safely into one tree branch!
//    - `false` ──► `u` and `v` ALREADY share the same root (`boss_of_u == boss_of_v`)!
//                  Adding road `[u, v]` connects two already-connected nodes = CYCLE CLOSED!
//
// 3. Walk `edges` Left-to-Right:
//    - For each `edge` in `&edges`:
//        let u = edge[0] as usize;
//        let v = edge[1] as usize;
//        if !union(u, v, ...) { return edge.clone(); }  // First loop-closer IS the last cycle edge!
//
// ==============================================================================

pub struct Solution;

#[inline]
pub fn find(x: usize, parent: &mut Vec<usize>) -> usize {
    if parent[x] == x {
        return x;
    }

    let boss_of_x = find(parent[x], parent); // grab the top most boss then comes down !!
    parent[x] = boss_of_x;
    boss_of_x
}

#[inline]
pub fn union(u: usize, v: usize, parent: &mut Vec<usize>, rank: &mut Vec<usize>) -> bool {
    // find the boss of (x and y)

    let boss_of_x = find(u, parent);
    let boss_of_y = find(v, parent);

    if boss_of_x == boss_of_y {
        // cycle they were already related in same tree or graph group !!
        return false;
    }

    // now because they are different group they sould merge based on the rank decision tree
    if rank[boss_of_x] > rank[boss_of_y] {
        parent[boss_of_y] = boss_of_x;
    } else if rank[boss_of_y] > rank[boss_of_x] {
        parent[boss_of_x] = boss_of_y;
    } else if rank[boss_of_x] == rank[boss_of_y] {
        parent[boss_of_y] = boss_of_x;
        rank[boss_of_x] += 1;
    }
    // because now the groups being merged we have to update the islands !!
    true
}

impl Solution {
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        let mut parent: Vec<usize> = (0..=edges.len()).collect();
        let mut rank = vec![0usize; edges.len() + 1];

        for bucket in edges {
            let u: usize = bucket[0] as usize;
            let v: usize = bucket[1] as usize;

            if !union(u, v, &mut parent, &mut rank) {
                return bucket;
            }
        }
        vec![]
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    operations_trace: &'static str,
    edges: Vec<Vec<i32>>,
    expected: Vec<i32>,
}

fn build_large_cycle_stress(n: usize) -> Vec<Vec<i32>> {
    let mut edges = Vec::with_capacity(n);
    for i in 1..n {
        edges.push(vec![i as i32, (i + 1) as i32]);
    }
    // Closing edge connecting root 1 and tail n -> creates 1 giant cycle of n nodes
    edges.push(vec![1, n as i32]);
    edges
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use owo_colors::OwoColorize;
    use redundant_edge_visualizers::*;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #684: Redundant Connection (Medium · Domain 4 Union-Find)",
        &format!(
            "{}\n{}",
            "Verifying 1-Indexed Undirected Cycle Detection & Last-Edge Guarantee"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 03_lc684_redundant_connection`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "LC Example 1 (Simple 3-Node Triangle)",
            operations_trace: "[1,2] merge -> [1,3] merge -> [2,3] hits same root -> return [2,3]",
            edges: vec![vec![1, 2], vec![1, 3], vec![2, 3]],
            expected: vec![2, 3],
        },
        BenchmarkCase {
            id: "TC-02",
            description: "LC Example 2 (Cycle Edge Appears Before Tail Edge [1,5])",
            operations_trace: "[1,2], [2,3], [3,4] -> [1,4] closes cycle BEFORE [1,5] is reached!",
            edges: vec![vec![1, 2], vec![2, 3], vec![3, 4], vec![1, 4], vec![1, 5]],
            expected: vec![1, 4],
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Boundary Minimum (N = 3 Reordered Edges)",
            operations_trace: "[1,3], [2,3] -> [1,2] closes triangle last",
            edges: vec![vec![1, 3], vec![2, 3], vec![1, 2]],
            expected: vec![1, 2],
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Two Disjoint Chains Merging Then Closing Loop",
            operations_trace: "{1-2-3} and {4-5-6} merge at [3,6], then [1,4] closes 6-node cycle!",
            edges: vec![
                vec![1, 2],
                vec![4, 5],
                vec![2, 3],
                vec![5, 6],
                vec![3, 6],
                vec![1, 4],
            ],
            expected: vec![1, 4],
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Middle Cycle Followed by Extra Tree Branches",
            operations_trace: "[1,4], [3,4] -> [1,3] closes loop early; [1,2] and [4,5] follow",
            edges: vec![vec![1, 4], vec![3, 4], vec![1, 3], vec![1, 2], vec![4, 5]],
            expected: vec![1, 3],
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Scale Stress Test (N = 1000 Max Constraint Chain + Closing Edge)",
            operations_trace: "1-2-3-...-1000 chain + [1,1000] cycle closer (deep path compression check)",
            edges: build_large_cycle_stress(1000),
            expected: vec![1, 1000],
        },
    ];

    let mut summary_table = Table::new();
    summary_table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Test Case")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Description")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Operations / Edge Stream Trace")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Observed vs Expected")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Latency")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Status")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
        ]);

    let mut passed_count = 0usize;
    let total_count = cases.len();

    for tc in &cases {
        println!(
            "\n{} {} — {}",
            "▶ Running".bold().bright_yellow(),
            tc.id.bold().bright_white(),
            tc.description.bright_cyan()
        );

        let input_snapshot = visualize_edge_stream(&tc.edges);
        print_panel(
            &format!("🔍 Edge Stream — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let edges_clone = tc.edges.clone();
        let exec_res = run_captured(|| Solution::find_redundant_connection(edges_clone));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_redundant_edge_invariants(&tc.edges, &actual, &tc.expected);
                let is_match = actual == tc.expected && inv_res.is_ok();

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        format!("{actual:?}").bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(tc.operations_trace),
                        Cell::new(format!("CORRECT ({actual:?})")).fg(Color::Green),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("PASSED")
                            .fg(Color::Green)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                } else {
                    let inv_err = inv_res.err();
                    render_failure_diagnostic(
                        tc.id,
                        tc.operations_trace,
                        &format!("{:?}", tc.expected),
                        &format!("{actual:?}"),
                        &input_snapshot,
                        inv_err.as_deref(),
                        None,
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(tc.operations_trace),
                        Cell::new(format!("FAIL (got {actual:?}, exp {:?})", tc.expected))
                            .fg(Color::Red),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("FAILED")
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                }
            }
            Err(crash) => {
                render_failure_diagnostic(
                    tc.id,
                    tc.operations_trace,
                    &format!("{:?}", tc.expected),
                    "RUNTIME PANIC / UNIMPLEMENTED",
                    &input_snapshot,
                    None,
                    Some(&crash),
                );
                summary_table.add_row(vec![
                    Cell::new(tc.id)
                        .fg(Color::Yellow)
                        .add_attribute(Attribute::Bold),
                    Cell::new(tc.description),
                    Cell::new(tc.operations_trace),
                    Cell::new(format!("PANIC: {} (line {})", crash.message, crash.line))
                        .fg(Color::Yellow),
                    Cell::new("—").set_alignment(CellAlignment::Center),
                    Cell::new("FAILED")
                        .fg(Color::Red)
                        .add_attribute(Attribute::Bold)
                        .set_alignment(CellAlignment::Center),
                ]);
            }
        }
    }

    println!(
        "\n{}",
        "📊 LC #684 BENCHMARK EXECUTION SUMMARY"
            .bold()
            .bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — Live Undirected Cycle Detection Verified!",
            &format!(
                "{}",
                format!("🎉 ALL {passed_count}/{total_count} LC #684 BENCHMARK TESTS PASSED!")
                    .bold()
                    .bright_green()
            ),
            Color::Green,
        );
    } else {
        print_panel(
            "⚠️ Execution Status — Action Required",
            &format!(
                "{}\n{}",
                format!("{passed_count}/{total_count} Tests Passed — Review the Red Diagnostic Panels Above.")
                    .bold()
                    .bright_yellow(),
                "Compare Expected Target vs. Inner Actual Reality, Token Diff, and Crash Source Line."
                    .dimmed()
            ),
            Color::Yellow,
        );
    }

    all_passed
}

// ==============================================================================
// 🚪 SECTION 5: CLI ENTRYPOINT
// ==============================================================================

fn main() -> std::process::ExitCode {
    if run_benchmark_tests() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
