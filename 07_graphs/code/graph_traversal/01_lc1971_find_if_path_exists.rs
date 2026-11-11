#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #1971 — Find if Path Exists in Graph (Easy / Foundation)
//! Topic / Domain: Topic 07 (Graphs) / Domain 1: Graph Traversal
//!
//! Problem Statement:
//!   There is a bi-directional graph with `n` vertices, where each vertex is
//!   labeled from `0` to `n - 1` (0-indexed). The edges in the graph are represented
//!   as a 2D integer array `edges`, where each `edges[i] = [ui, vi]` denotes a
//!   bi-directional edge between vertex `ui` and vertex `vi`. Every vertex pair is
//!   connected by at most one edge, and no vertex has an edge to itself.
//!
//!   You want to determine if there is a valid path that exists from vertex `source`
//!   to vertex `destination`.
//!
//! Algorithmic Invariants:
//!   - Connectivity Invariant: If a path exists, a systematic traversal (DFS or BFS)
//!     starting from `source` will encounter `destination` in finite steps.
//!   - Visited Invariant: To prevent infinite ping-pong loops across two-way edges,
//!     a vertex must be marked as visited immediately upon being reached.
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - Contiguous Index Arena: `let mut graph: Vec<Vec<usize>> = vec![vec![]; n];`
//!     eliminates all pointer indirection and `Rc<RefCell<Node>>` borrow-checking friction.
//!   - Safe Casting: Input values are `i32` but vector indexing requires `usize`.
//!     Cast cleanly at boundaries: `edge[0] as usize`.
//!   - Sized Visited Table: `vec![false; n]` gives O(1) L1-cache friendly lookups.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 01_lc1971_find_if_path_exists
//! ============================================================================

use std::{
    collections::{HashSet, VecDeque},
    ops::Index,
};

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #1971 uses bare integer indices for graph nodes; no custom struct needed)

// ==============================================================================
// SECTION 2: RICH TUI DIAGNOSTICS, VISUALIZERS & INVARIANT VALIDATORS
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

    pub fn extract_source_window(file_path: &str, target_line: u32) -> String {
        let Ok(content) = fs::read_to_string(file_path) else {
            return format!("  (Source file `{file_path}` unavailable)");
        };
        let lines: Vec<&str> = content.lines().collect();
        let idx = (target_line as usize).saturating_sub(1);
        let start = idx.saturating_sub(2);
        let end = (idx + 3).min(lines.len());

        let mut out = String::new();
        for i in start..end {
            let line_no = i + 1;
            let code = lines[i];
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
            Cell::new("Target Query")
                .fg(Color::Yellow)
                .add_attribute(Attribute::Bold),
            Cell::new(step_description)
                .fg(Color::Cyan)
                .add_attribute(Attribute::Bold),
        ]);
        diag.add_row(vec![
            Cell::new("Expected Output")
                .fg(Color::Yellow)
                .add_attribute(Attribute::Bold),
            Cell::new(expected_output)
                .fg(Color::Green)
                .add_attribute(Attribute::Bold),
        ]);
        diag.add_row(vec![
            Cell::new("Actual Observed")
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
                Cell::new("Graph State Topology")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

pub mod graph_visualizers {
    use owo_colors::OwoColorize;

    /// Renders an intuitive visual ASCII snapshot of the graph and query endpoints
    pub fn visualize_path_query(
        n: i32,
        edges: &[Vec<i32>],
        source: i32,
        destination: i32,
    ) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "  Query: Path from {} ──?──► {}\n",
            format!("[Node {source}]").bold().bright_cyan(),
            format!("[Node {destination}]").bold().bright_green()
        ));
        out.push_str(&format!(
            "  Total Vertices (V): {}, Total Edges (E): {}\n",
            n.to_string().bold().bright_yellow(),
            edges.len().to_string().bold().bright_yellow()
        ));

        // Build temporary adjacency list for visual inspection
        let n_usize = n as usize;
        let mut adj = vec![vec![]; n_usize];
        for edge in edges {
            let u = edge[0] as usize;
            let v = edge[1] as usize;
            if u < n_usize && v < n_usize {
                adj[u].push(v);
                adj[v].push(u);
            }
        }

        out.push_str("  Adjacency Arena (Lockers & Neighbors):\n");
        let display_limit = 8.min(n_usize);
        for u in 0..display_limit {
            let marker = if u as i32 == source {
                "(START)".bold().bright_cyan().to_string()
            } else if u as i32 == destination {
                "(TARGET)".bold().bright_green().to_string()
            } else {
                String::new()
            };

            let neighbors_str = if adj[u].is_empty() {
                "[ Ø (Isolated) ]".dimmed().to_string()
            } else {
                format!("{:?}", adj[u])
            };

            out.push_str(&format!(
                "    Locker {:>2} {marker:^10} ──► {}\n",
                u.bold().bright_white(),
                neighbors_str.bright_yellow()
            ));
        }
        if n_usize > display_limit {
            out.push_str(&format!(
                "    ... and {} more vertices\n",
                (n_usize - display_limit).dimmed()
            ));
        }

        out.trim_end().to_string()
    }

    /// Invariant validator checking structural path validity
    pub fn validate_path_invariants(
        n: i32,
        edges: &[Vec<i32>],
        source: i32,
        destination: i32,
        actual: bool,
        expected: bool,
    ) -> Result<(), String> {
        if actual != expected {
            return Err(format!(
                "Connectivity mismatch: expected path_exists = {expected}, but observed {actual}."
            ));
        }
        if source == destination && !actual {
            return Err(
                "Self-path invariant violated: source == destination must always return true!"
                    .to_string(),
            );
        }
        Ok(())
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (SACRED ZONE)
// ==============================================================================
//
// Architectural Blueprint:
// 1. Edge Case: If `source == destination`, you are already there! Return true.
// 2. Build the Adjacency List:
//    - Allocate `let mut graph: Vec<Vec<usize>> = vec![vec![]; n as usize];`
//    - For each edge [u, v]: push `v as usize` to `graph[u as usize]`,
//      AND push `u as usize` to `graph[v as usize]`. (Two-way road!)
// 3. Prepare the Visited Notepad:
//    - `let mut visited = vec![false; n as usize];`
// 4. Traverse with DFS (or BFS):
//    - Mark current node as visited on your notepad.
//    - If current node == destination, return true!
//    - For each neighbor in graph[current]:
//      If neighbor is not visited, explore it. If that returns true, return true!
// 5. If traversal exhausts all connected neighbors without hitting destination, return false.

//NOTE:-****
//      solution 1 for basic very first mental model !! for graph DFS
//      ****
// pub struct Solution;
//
// impl Solution {
//     pub fn valid_path(n: i32, edges: Vec<Vec<i32>>, source: i32, destination: i32) -> bool {
//         // un directed graoh is mentioned (A-><-B) two way !!
//
//         if source == destination {
//             return true;
//         }
//
//         // buld the adjacent list
//         let mut adj_vec = vec![Vec::<usize>::new(); n as usize];
//         for bucket in edges.iter() {
//             let u = bucket[0] as usize;
//             let v = bucket[1] as usize;
//
//             adj_vec[u].push(v);
//             adj_vec[v].push(u);
//         }
//
//         // classic graph traversal DFS !!
//         let mut visited = std::collections::HashSet::<i32>::new();
//
//         Self::dsf_recur(source as usize, &mut visited, &adj_vec);
//         visited.contains(&destination)
//     }
//
//     fn dsf_recur(node: usize, visited_set: &mut HashSet<i32>, adjacency_list: &Vec<Vec<usize>>) {
//         // return if the node is already visited
//         if visited_set.contains(&(node as i32)) {
//             return;
//         }
//         // mark the current node's bucket as visited
//         visited_set.insert(node as i32);
//         // move to the related node for further depth ! who presents in the current node bucket !
//         for connected_node in &adjacency_list[node] {
//             Self::dsf_recur(*connected_node, visited_set, adjacency_list);
//         }
//     }
// }
//

//NOTE:- solution 2 for better approach short circuit bubble up and cache hot visted_set masking
//checks !!
//

pub struct Solution;

impl Solution {
    pub fn valid_path(n: i32, edges: Vec<Vec<i32>>, source: i32, destination: i32) -> bool {
        // un directed graoh is mentioned (A-><-B) two way !!

        if source == destination {
            return true;
        }

        // build the adjacent list
        let mut adj_vec = vec![Vec::<usize>::new(); n as usize];
        for bucket in edges.iter() {
            let u = bucket[0] as usize;
            let v = bucket[1] as usize;

            adj_vec[u].push(v);
            adj_vec[v].push(u);
        }

        // classic graph traversal DFS !!
        let mut visited = vec![false; n as usize];

        // use sort circuit that if any of the bucket found destination return towards up !!
        Self::dsf_recur(source as usize, &mut visited, &adj_vec, destination)
    }

    fn dsf_recur(
        node: usize,
        visited_set: &mut Vec<bool>,
        adjacency_list: &Vec<Vec<usize>>,
        destination: i32,
    ) -> bool {
        // what if the current node is the destination !!
        if (node as i32) == destination {
            return true;
        }

        // mark the node's as visited
        visited_set[node] = true;

        for connected_node in &adjacency_list[node] {
            // grab the connected nodes present in the bucket of that particular node !!
            // if those are not visited yet !!
            if !visited_set[*connected_node] {
                // add sort circuit logic that if we found the destination return using bubble up
                // true !!
                // THE SHORT-CIRCUIT: If child found the path, STOP! Do not visit other neighbors!
                if Self::dsf_recur(*connected_node, visited_set, adjacency_list, destination) {
                    return true;
                }
            }
        }

        // now whole DFS got exhausted mark it false !!
        false
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

#[derive(Clone)]
struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    n: i32,
    edges: Vec<Vec<i32>>,
    source: i32,
    destination: i32,
    expected: bool,
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use graph_visualizers::*;
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #1971: Find if Path Exists in Graph (Easy / Foundation)",
        &format!(
            "{}\n{}",
            "Verifying Type-1 (Node-Edge) Adjacency List Ingestion, Visited Notepads & DFS Reachability"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 01_lc1971_find_if_path_exists`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases: Vec<BenchmarkCase> = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Triangle Cycle Graph with direct & indirect path",
            n: 3,
            edges: vec![vec![0, 1], vec![1, 2], vec![2, 0]],
            source: 0,
            destination: 2,
            expected: true,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Disconnected Components (Two Isolated Islands)",
            n: 6,
            edges: vec![vec![0, 1], vec![0, 2], vec![3, 5], vec![5, 4], vec![4, 3]],
            source: 0,
            destination: 5,
            expected: false,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Trivial Base Case: source == destination (Single Node)",
            n: 1,
            edges: vec![],
            source: 0,
            destination: 0,
            expected: true,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Long Linear Path Graph (Chain 0 -> 1 -> 2 -> 3 -> 4)",
            n: 5,
            edges: vec![vec![0, 1], vec![1, 2], vec![2, 3], vec![3, 4]],
            source: 0,
            destination: 4,
            expected: true,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Star Network with Completely Isolated Target",
            n: 5,
            edges: vec![vec![0, 1], vec![0, 2], vec![0, 3]],
            source: 1,
            destination: 4,
            expected: false,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Cyclic Diamond Topology (Multiple converging paths)",
            n: 4,
            edges: vec![vec![0, 1], vec![0, 2], vec![1, 3], vec![2, 3]],
            source: 0,
            destination: 3,
            expected: true,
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
            Cell::new("Endpoints")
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

        let input_snapshot = visualize_path_query(tc.n, &tc.edges, tc.source, tc.destination);
        print_panel(
            &format!("🔍 Input Graph State — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let edges_clone = tc.edges.clone();
        let n = tc.n;
        let src = tc.source;
        let dst = tc.destination;

        let exec_res = run_captured(|| Solution::valid_path(n, edges_clone, src, dst));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_path_invariants(
                    tc.n,
                    &tc.edges,
                    tc.source,
                    tc.destination,
                    actual,
                    tc.expected,
                );
                let is_match = actual == tc.expected && inv_res.is_ok();

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        actual.to_string().bold().bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("{} ──► {}", tc.source, tc.destination)),
                        Cell::new(format!("CORRECT ({actual})")).fg(Color::Green),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("PASSED")
                            .fg(Color::Green)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                } else {
                    println!(
                        "  {} {} — Expected: {}, Observed: {}",
                        "✖ FAILED:".bold().bright_red(),
                        tc.id.bold(),
                        tc.expected.to_string().bright_green(),
                        actual.to_string().bright_red()
                    );
                    render_failure_diagnostic(
                        tc.id,
                        &format!("Find path from {} to {}", tc.source, tc.destination),
                        &tc.expected.to_string(),
                        &actual.to_string(),
                        &input_snapshot,
                        inv_res.err().as_deref(),
                        None,
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("{} ──► {}", tc.source, tc.destination)),
                        Cell::new(format!("Exp: {}, Got: {actual}", tc.expected)).fg(Color::Red),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("FAILED")
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                }
            }
            Err(crash) => {
                println!(
                    "  {} {} — PANIC: {}",
                    "✖ CRASHED:".bold().bright_red(),
                    tc.id.bold(),
                    crash.message.bold().bright_red()
                );
                render_failure_diagnostic(
                    tc.id,
                    &format!("Find path from {} to {}", tc.source, tc.destination),
                    &tc.expected.to_string(),
                    "CRASH / UNWOUND",
                    &input_snapshot,
                    None,
                    Some(&crash),
                );
                summary_table.add_row(vec![
                    Cell::new(tc.id)
                        .fg(Color::Cyan)
                        .add_attribute(Attribute::Bold),
                    Cell::new(tc.description),
                    Cell::new(format!("{} ──► {}", tc.source, tc.destination)),
                    Cell::new(format!("PANIC: {}", crash.message)).fg(Color::Red),
                    Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                    Cell::new("CRASH")
                        .fg(Color::Red)
                        .add_attribute(Attribute::Bold)
                        .set_alignment(CellAlignment::Center),
                ]);
            }
        }
    }

    println!("\n{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 ALL BENCHMARK TESTS PASSED!",
            &format!(
                "Successfully verified {}/{} test cases in {} µs total.\nAll invariants, visited protections, and edge conditions validated.",
                passed_count, total_count, 0
            ),
            Color::Green,
        );
    } else {
        print_panel(
            "⚠️ BENCHMARK SUITE INCOMPLETE",
            &format!(
                "Passed {}/{} test cases. Review the rich diagnostic panels above for stack trace, expected targets, and failing source lines.",
                passed_count, total_count
            ),
            Color::Yellow,
        );
    }

    all_passed
}

// ==============================================================================
// 🚀 SECTION 5: ENTRY POINT BINARY
// ==============================================================================

fn main() -> std::process::ExitCode {
    if run_benchmark_tests() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
