#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANTS & RUST ERGONOMIC MANTRAS
//! ============================================================================
//! Problem:   LeetCode #547 — Number of Provinces (Medium)
//! Domain:    Topic 07 (Graphs) / Domain 4: Union-Find (Chapter 4A)
//! Target:    https://leetcode.com/problems/number-of-provinces/
//!
//! Problem Statement:
//!   There are `n` cities. Some of them are connected, while some are not.
//!   If city `a` is connected directly with city `b`, and city `b` is connected
//!   directly with city `c`, then city `a` is connected indirectly with city `c`.
//!
//!   A **province** is a group of directly or indirectly connected cities and
//!   no other cities outside of the group.
//!
//!   You are given an `n x n` matrix `is_connected` where:
//!     - `is_connected[i][j] == 1` if city `i` and city `j` are directly connected
//!     - `is_connected[i][j] == 0` otherwise.
//!   Return the total number of provinces.
//!
//! Constraints:
//!   - 1 <= n <= 200
//!   - n == is_connected.len() == is_connected[i].len()
//!   - is_connected[i][j] is 1 or 0
//!   - is_connected[i][i] == 1  (every city is connected to itself)
//!   - is_connected[i][j] == is_connected[j][i]  (symmetric / undirected graph!)
//!
//! Complexity Targets:
//!   - Time:  O(N^2 * alpha(N))  — Visit the upper triangle `j > i` (~N^2 / 2 pairs);
//!     each `union(i, j)` runs in amortized O(alpha(N)) <= 4 operations.
//!   - Space: O(N)               — Only `parent` and `rank` vectors of size `N`!
//!     (Zero adjacency-list conversion `Vec<Vec<usize>>` needed!)
//!
//! Core Algorithmic Invariants:
//!   1. Symmetry Invariant (`is_connected[i][j] == is_connected[j][i]`):
//!      Because connections are two-way and `i == j` is always 1 (self-loop),
//!      you only ever need to scan the strict upper triangle: `for j in (i + 1)..n`.
//!   2. Province == Connected Component == `uf.count()`:
//!      Start with `n` separate cities (`count = n`). Every successful `union(i, j)`
//!      between two previously separate provinces merges them and drops `count` by 1.
//!   3. Redundant Edge Guard:
//!      Even in a dense cluster (cycle `0-1`, `1-2`, `0-2`), calling `uf.union(0, 2)`
//!      when already connected MUST NOT decrement `count`!
//!
//! Rust Ergonomics & Hidden Mantras:
//!   - Zero `AdjList` Reallocation: Read straight from `&is_connected[i][j]`; do NOT
//!     copy an `n x n` matrix into `Vec<Vec<usize>>`.
//!   - Pure `usize` Indexing: `let n = is_connected.len();` keeps every index (`i`, `j`)
//!     in `usize` with zero `as usize` casts until returning `uf.count() as i32`.
//!   - Sequential Borrow Split (`E0499` Defense): Inside your `UnionFind::union`,
//!     bind `let root_x = self.find(x);` and `let root_y = self.find(y);` on
//!     separate lines before mutating `self.parent`.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 02_lc547_number_of_provinces
//! ============================================================================

// ==============================================================================
// 📦 SECTION 1: DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// WHAT: LC #547 receives a standard `Vec<Vec<i32>>` adjacency matrix directly, so
//       LeetCode provides no pre-built custom node struct here.
// WHY:  Keeping Section 1 free of algorithmic code lets you implement your own
//       reusable `UnionFind` struct inside Section 3 so your solution matches
//       what you paste directly into LeetCode!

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
                Cell::new("Matrix & Edge Snapshot")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

pub mod province_visualizers {
    use owo_colors::OwoColorize;

    /// Renders the `n x n` symmetric matrix + unique upper-triangle edges (`j > i`).
    pub fn visualize_connectivity_matrix(is_connected: &[Vec<i32>]) -> String {
        let n = is_connected.len();
        let mut edges = Vec::new();
        for (i, row) in is_connected.iter().enumerate() {
            for (j, &val) in row.iter().enumerate().skip(i + 1) {
                if val == 1 {
                    edges.push(format!("{i}──{j}"));
                }
            }
        }

        let mut out = String::new();
        out.push_str(&format!(
            "  Cities (N): {} | Upper-Triangle Roads Found: {}\n",
            n.bold().cyan(),
            edges.len().bold().yellow()
        ));

        if n > 12 {
            let preview: Vec<&str> = edges.iter().take(12).map(String::as_str).collect();
            out.push_str(&format!(
                "  (Large N={n} matrix omitted; first edges: [{} ...])",
                preview.join(", ").cyan()
            ));
            return out;
        }

        out.push_str("       ");
        for c in 0..n {
            out.push_str(&format!("C{c:<2} "));
        }
        out.push('\n');

        for (i, row) in is_connected.iter().enumerate() {
            out.push_str(&format!("  C{:<2} │", i.bold()));
            for (j, &val) in row.iter().enumerate() {
                if i == j {
                    // Self-loop diagonal (always 1)
                    out.push_str(&format!(" {}  ", "1".dimmed()));
                } else if j > i && val == 1 {
                    // Upper-triangle active edge (the ONLY cells DSU needs to inspect!)
                    out.push_str(&format!(" {}  ", "1".bold().bright_green()));
                } else if val == 1 {
                    // Symmetric mirror in lower triangle
                    out.push_str(&format!(" {}  ", "1".dimmed()));
                } else {
                    out.push_str(&format!(" {}  ", "0".dimmed()));
                }
            }
            out.push('\n');
        }

        let edge_line = if edges.is_empty() {
            "(None — all cities are isolated provinces)"
                .dimmed()
                .to_string()
        } else {
            edges.join(", ").cyan().to_string()
        };
        out.push_str(&format!("  Unique Edges (j > i): {edge_line}"));
        out
    }

    /// Checks structural bounds & province count invariants before/against expected output.
    pub fn validate_province_invariants(
        is_connected: &[Vec<i32>],
        actual: i32,
        expected: i32,
    ) -> Result<(), String> {
        let n = is_connected.len() as i32;
        if actual < 1 || actual > n {
            return Err(format!(
                "Impossible province count {actual}! With N={n} non-empty cities, provinces MUST satisfy 1 <= provinces <= {n}."
            ));
        }

        // Check if matrix has zero off-diagonal 1s -> every city must be its own province!
        let has_any_road = is_connected
            .iter()
            .enumerate()
            .any(|(i, row)| row.iter().enumerate().skip(i + 1).any(|(_, &v)| v == 1));
        if !has_any_road && actual != n {
            return Err(format!(
                "No roads exist (`is_connected[i][j] == 0` for all i != j), so all {n} cities are isolated -> expected {n}, got {actual}."
            ));
        }

        if actual != expected {
            return Err(format!(
                "Province count mismatch: expected {expected} connected component(s), observed {actual}."
            ));
        }
        Ok(())
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (SACRED ZONE — WRITE YOUR LOGIC HERE)
// ==============================================================================
//
// Architectural Blueprint (First Principles -> Union-Find):
//
// 1. Model the Cities as Disjoint Sets:
//    - Each city `0..n` starts in its own 1-city province (`count = n`).
//    - Reuse your clean `UnionFind` struct (`parent`, `rank`, `count`) right here
//      inside Section 3 (just like you mastered in `01_scratch_dsu.rs`!).
//      TIP: Keeping `struct UnionFind` here makes Section 3 100% copy-pasteable
//           straight into LeetCode!
//
// 2. Scan ONLY the Upper Triangle of `is_connected`:
//    - Why? Because `is_connected[i][i] == 1` (city connected to itself -> useless)
//      and `is_connected[i][j] == is_connected[j][i]` (symmetric two-way road!).
//    - Loop `for i in 0..n` and `for j in (i + 1)..n`:
//        if `is_connected[i][j] == 1`:
//            `uf.union(i, j);`
//
// 3. Read the Live Answer:
//    - Every time two separate provinces merge, `uf.count` drops by 1.
//    - Redundant edges (cycles inside an already-merged province) leave `uf.count` unchanged.
//    - Return `uf.count() as i32`!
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
pub fn union(u: usize, v: usize, parent: &mut Vec<usize>, counts: &mut i32) {
    let boss_of_u = find(u, parent);
    let boss_of_v = find(v, parent);

    if boss_of_u == boss_of_v {
        // cycle they were already related in same tree or graph group !!
        return;
    }
    // because the question constraints are N = 200 i would not consider to
    // create rank or manage rank !! i would merge them un conditionally !
    parent[boss_of_v] = boss_of_u;

    *counts -= 1;
}

impl Solution {
    pub fn find_circle_num(is_connected: Vec<Vec<i32>>) -> i32 {
        let mut parent: Vec<usize> = (0..is_connected.len()).collect();
        let mut distinct_groups: i32 = parent.len() as i32;

        for (node, nodes_related) in is_connected.iter().enumerate() {
            for connection_nodes in nodes_related.iter().enumerate() {
                if node == connection_nodes.0 {
                    // because question says (u related to u) is also valid
                    continue;
                }
                if *connection_nodes.1 == 1 {
                    union(node, connection_nodes.0, &mut parent, &mut distinct_groups);
                }
            }
        }

        distinct_groups
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    operations_trace: &'static str,
    is_connected: Vec<Vec<i32>>,
    expected: i32,
}

fn build_ring_provinces_stress(num_provinces: usize, ring_size: usize) -> Vec<Vec<i32>> {
    let n = num_provinces * ring_size;
    let mut mat = vec![vec![0; n]; n];
    for (i, row) in mat.iter_mut().enumerate() {
        row[i] = 1;
    }
    for p in 0..num_provinces {
        let base = p * ring_size;
        for k in 0..ring_size {
            let u = base + k;
            let v = base + ((k + 1) % ring_size);
            mat[u][v] = 1;
            mat[v][u] = 1;
        }
    }
    mat
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use owo_colors::OwoColorize;
    use province_visualizers::*;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #547: Number of Provinces (Medium · Domain 4 Union-Find)",
        &format!(
            "{}\n{}",
            "Verifying Symmetric Matrix Ingestion, Cycle Guarding & O(N) DSU Space"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 02_lc547_number_of_provinces`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "LC Example 1 (Two Provinces: {0,1} and {2})",
            operations_trace: "n=3, union(0,1) -> count drops 3 -> 2",
            is_connected: vec![vec![1, 1, 0], vec![1, 1, 0], vec![0, 0, 1]],
            expected: 2,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "LC Example 2 (All Disconnected Singletons)",
            operations_trace: "n=3, no off-diagonal 1s -> 3 separate provinces",
            is_connected: vec![vec![1, 0, 0], vec![0, 1, 0], vec![0, 0, 1]],
            expected: 3,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Boundary Minimum (Single City N = 1)",
            operations_trace: "n=1, matrix=[[1]] -> 1 province",
            is_connected: vec![vec![1]],
            expected: 1,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Dense Cycle Guard (4-City Ring 0-1-2-3-0)",
            operations_trace: "4 unions incl. redundant 0-3 cycle -> count must stay 1 (not 0!)",
            is_connected: vec![
                vec![1, 1, 0, 1],
                vec![1, 1, 1, 0],
                vec![0, 1, 1, 1],
                vec![1, 0, 1, 1],
            ],
            expected: 1,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Interleaved Clusters ({0,2,4}, {1,3}, {5})",
            operations_trace: "n=6, edges (0,2), (2,4), (1,3) -> non-adjacent IDs form 3 provinces",
            is_connected: vec![
                vec![1, 0, 1, 0, 0, 0],
                vec![0, 1, 0, 1, 0, 0],
                vec![1, 0, 1, 0, 1, 0],
                vec![0, 1, 0, 1, 0, 0],
                vec![0, 0, 1, 0, 1, 0],
                vec![0, 0, 0, 0, 0, 1],
            ],
            expected: 3,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Scale Stress Test (N = 200 Max Constraint: 4 Disjoint 50-City Rings)",
            operations_trace: "200x200 symmetric matrix (40,000 cells, 200 edges) -> 4 provinces",
            is_connected: build_ring_provinces_stress(4, 50),
            expected: 4,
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
            Cell::new("Operations / Matrix Trace")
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

        let input_snapshot = visualize_connectivity_matrix(&tc.is_connected);
        print_panel(
            &format!("🔍 Matrix State — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let matrix_clone = tc.is_connected.clone();
        let exec_res = run_captured(|| Solution::find_circle_num(matrix_clone));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_province_invariants(&tc.is_connected, actual, tc.expected);
                let is_match = actual == tc.expected && inv_res.is_ok();

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        format!("{actual}").bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(tc.operations_trace),
                        Cell::new(format!("CORRECT ({actual})")).fg(Color::Green),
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
                        &format!("{}", tc.expected),
                        &format!("{actual}"),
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
                        Cell::new(format!("FAIL (got {actual}, exp {})", tc.expected))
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
                    &format!("{}", tc.expected),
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
        "📊 LC #547 BENCHMARK EXECUTION SUMMARY"
            .bold()
            .bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — Chapter 4A Union-Find Mastery Verified!",
            &format!(
                "{}",
                format!("🎉 ALL {passed_count}/{total_count} LC #547 BENCHMARK TESTS PASSED!")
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
