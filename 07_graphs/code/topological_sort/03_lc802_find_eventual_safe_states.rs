#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #802 — Find Eventual Safe States (Medium)
//! Topic / Domain: Topic 07 (Graphs) / Domain 2: Topological Sort & DAG Processing
//!
//! Problem Statement:
//!   There is a directed graph of `n` nodes labeled from `0` to `n - 1`. The graph
//!   is represented by a 0-indexed 2D integer array `graph` where `graph[i]` is an
//!   integer array of nodes adjacent to node `i`, meaning there is a directed edge
//!   from node `i` to each node in `graph[i]`.
//!
//!   A node is a terminal node if there are no outgoing edges (`graph[i].is_empty()`).
//!   A node is a safe node if every possible path starting from that node leads to
//!   a terminal node (or another safe node).
//!
//!   Return an array containing all the safe nodes of the graph. The answer should
//!   be sorted in ascending order.
//!
//! Algorithmic Invariants (Engine 3: Concept 3C — 3-State Directed DFS):
//!   - The Terminal Anchor: Any node with `graph[i].is_empty()` has out-degree 0;
//!     it trivially terminates every path and is guaranteed SAFE.
//!   - The Path-Safety Law: A node is safe IF AND ONLY IF every outgoing neighbor
//!     leads exclusively to safe nodes. If even ONE outgoing branch leads into a
//!     cycle, the starting node is UNSAFE.
//!   - The 3-State Tri-Coloring Invariant:
//!     - State 0 (Unvisited / White): Node has not yet been visited.
//!     - State 1 (Visiting / Gray / In-Stack): Node is on the active DFS recursion stack.
//!     - State 2 (Safe / Black / Done): Node and its entire reachable subtree are confirmed cycle-free.
//!   - The Back-Edge Trap (Cycle Detection):
//!     - When exploring neighbor `v` from `u`:
//!       - If `state[v] == 1`, `v` is an ancestor on the current DFS path ──► BACK-EDGE!
//!         A directed cycle is detected! Node `u` is UNSAFE.
//!       - If `state[v] == 2`, `v` is already known to be safe ──► proceed to next neighbor.
//!       - If `state[v] == 0`, recurse into `v`. If `dfs(v)` returns false ──► node `u` is UNSAFE.
//!     - If all neighbors return true ──► mark `state[u] = 2` (Safe) and return true.
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - Explicit State Representations: Use `u8` or an enum `enum State { Unvisited, Visiting, Safe }`
//!     in a flat `Vec<u8>` to minimize cache misses and branch overhead.
//!   - DFS Helper Lifetime & Borrowing: Avoid capturing `graph` by value; borrow `graph: &[Vec<i32>]`
//!     and pass `state: &mut Vec<u8>` to prevent repeated cloning.
//!   - Result Filtering: Pre-allocate `Vec::with_capacity(n)` and filter nodes where `state[i] == 2`.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 03_lc802_find_eventual_safe_states
//! Run via Cargo Test Harness:
//!   cargo test --bin 03_lc802_find_eventual_safe_states -- --nocapture
//! ============================================================================

use std::time::Instant;

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #802 operates on primitives and vectors: graph: Vec<Vec<i32>>, returns Vec<i32>)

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
                    "     {:>4} │ {}\n",
                    line_no.dimmed(),
                    code.dimmed()
                ));
            }
        }
        out
    }

    pub fn install_panic_hook() {
        panic::set_hook(Box::new(|info| {
            let message = if let Some(s) = info.payload().downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "Explicit panic or todo!() reached".to_string()
            };

            let (file, line, col) = if let Some(loc) = info.location() {
                (loc.file().to_string(), loc.line(), loc.column())
            } else {
                ("unknown".to_string(), 0, 0)
            };

            let source_window = extract_source_window(&file, line);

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
        let result = panic::catch_unwind(AssertUnwindSafe(f));
        match result {
            Ok(val) => Ok(val),
            Err(_) => {
                let diag = LAST_CRASH.with(|cell| cell.borrow_mut().take());
                Err(diag.unwrap_or_else(|| CrashDiagnostic {
                    message: "Unknown panic without location".to_string(),
                    file: "unknown".to_string(),
                    line: 0,
                    col: 0,
                    source_window: "  (No source available)".to_string(),
                }))
            }
        }
    }

    pub fn print_panel(title: &str, content: &str, border_color: Color) {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic);

        table.set_header(vec![
            Cell::new(title)
                .fg(border_color)
                .add_attribute(Attribute::Bold),
        ]);
        table.add_row(vec![Cell::new(content)]);
        println!("{table}");
    }

    pub fn render_diagnostic_diff(
        test_id: &str,
        test_desc: &str,
        expected_desc: &str,
        observed_desc: &str,
        graph_snapshot: &str,
        error_context: Option<&str>,
        crash: Option<&CrashDiagnostic>,
    ) {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic);

        table.set_header(vec![
            Cell::new(format!("🚨 DIAGNOSTIC FAILURE PANEL — {test_id}"))
                .fg(Color::Red)
                .add_attribute(Attribute::Bold),
        ]);

        table.add_row(vec![Cell::new(format!(
            "{} {}",
            "Test Description:".bold(),
            test_desc.yellow()
        ))]);

        table.add_row(vec![Cell::new(format!(
            "{} \n{}",
            "Graph Topology & Outgoing Edges:".bold().cyan(),
            graph_snapshot
        ))]);

        let diff = TextDiff::from_lines(expected_desc, observed_desc);
        let mut diff_str = String::new();
        for change in diff.iter_all_changes() {
            let sign = match change.tag() {
                ChangeTag::Delete => "- ".red().to_string(),
                ChangeTag::Insert => "+ ".green().to_string(),
                ChangeTag::Equal => "  ".dimmed().to_string(),
            };
            diff_str.push_str(&format!("{}{}", sign, change.value()));
        }

        table.add_row(vec![Cell::new(format!(
            "{} (Green = Expected, Red = Observed):\n{}",
            "Sequence Diff".bold().bright_magenta(),
            diff_str.trim_end()
        ))]);

        if let Some(err) = error_context {
            table.add_row(vec![Cell::new(format!(
                "{} {}",
                "Structural Invariant Violation:".bold().bright_red(),
                err.bright_yellow()
            ))]);
        }

        if let Some(c) = crash {
            table.add_row(vec![Cell::new(format!(
                "{} {}\nLocation: {}:{}:{}\n\nSource Crash Window:\n{}",
                "Runtime Crash:".bold().bright_red(),
                c.message.bold().bright_white(),
                c.file.dimmed(),
                c.line.yellow(),
                c.col.yellow(),
                c.source_window
            ))]);
        }

        println!("\n{table}\n");
    }
}

pub mod graph_visualizers {
    use super::rich_console::print_panel;
    use comfy_table::Color;
    use owo_colors::OwoColorize;

    /// Renders directed graph topology, showing outgoing paths and terminal status.
    pub fn visualize_directed_graph(graph: &[Vec<i32>]) -> String {
        let n = graph.len();
        let mut out = String::new();
        out.push_str(&format!(
            "  Total Nodes: {} | Outgoing Edge Density: {}\n",
            n.bold().cyan(),
            graph.iter().map(|e| e.len()).sum::<usize>().bold().yellow()
        ));
        out.push_str("  ─────────────────────────────────────────────────────────────\n");
        out.push_str("  Node │ Out-Degree │ Outgoing Directed Edges (Neighbors)\n");
        out.push_str("  ─────┼────────────┼────────────────────────────────────────────\n");

        for i in 0..n {
            let out_deg = graph[i].len();
            let status_badge = if out_deg == 0 {
                format!("{:>2} [TERMINAL SINK]", 0)
                    .bold()
                    .bright_green()
                    .to_string()
            } else {
                format!("{:>2} (Branching)", out_deg).dimmed().to_string()
            };

            let edges_str = if graph[i].is_empty() {
                "  · (None / Terminal Node ──► 100% Safe Anchor)"
                    .bright_green()
                    .to_string()
            } else {
                let targets: Vec<String> = graph[i].iter().map(|v| format!("Node {v}")).collect();
                format!("  ──► [{}]", targets.join(", ").cyan())
            };

            out.push_str(&format!(
                "  {:>4} │ {:<18} │ {}\n",
                format!("N{i}").bold(),
                status_badge,
                edges_str
            ));
        }

        out.trim_end().to_string()
    }

    pub fn display_graph_panel(title: &str, graph: &[Vec<i32>]) {
        let viz = visualize_directed_graph(graph);
        print_panel(title, &viz, Color::Yellow);
    }

    /// Structural Invariant Validator for Eventual Safe States:
    /// Validates that:
    /// 1. The observed vector is strictly sorted in ascending order.
    /// 2. All node IDs are within `0..n`.
    /// 3. There are no duplicate node IDs.
    /// 4. Matches the mathematically expected set of safe nodes.
    pub fn validate_eventual_safe_nodes(
        graph: &[Vec<i32>],
        observed: &[i32],
        expected: &[i32],
    ) -> Result<(), String> {
        let n = graph.len();

        // 1. Range check
        for &node in observed {
            if node < 0 || node as usize >= n {
                return Err(format!(
                    "Observed node ID {} outside valid graph range 0..{}",
                    node, n
                ));
            }
        }

        // 2. Ascending order & Uniqueness check
        for i in 1..observed.len() {
            if observed[i] <= observed[i - 1] {
                if observed[i] == observed[i - 1] {
                    return Err(format!(
                        "Duplicate node ID {} detected in returned safe array",
                        observed[i]
                    ));
                } else {
                    return Err(format!(
                        "Returned safe nodes are not in strictly ascending order: {} followed by {}",
                        observed[i - 1],
                        observed[i]
                    ));
                }
            }
        }

        // 3. Exact match against expected target
        if observed != expected {
            return Err(format!(
                "Safe node set mismatch! Expected {:?}, but observed {:?}",
                expected, observed
            ));
        }

        Ok(())
    }
}

// ==============================================================================
// 🧠 SECTION 3: LEARNER WORKSPACE (SACRED LAW — IMPLEMENTATION STUB)
// ==============================================================================

pub struct Solution;

impl Solution {
    /// Returns all eventual safe nodes of the directed graph sorted in ascending order.
    ///
    /// # Implementation Invariants to Honor (3-State Directed DFS / Tri-Coloring):
    /// 1. State Modeling:
    ///    - 0 / Unvisited (White): Node has not yet been processed.
    ///    - 1 / Visiting  (Gray) : Node is in the active DFS call stack (current path ancestor).
    ///    - 2 / Safe      (Black): Node and all its descendants are confirmed cycle-free.
    /// 2. Cycle Detection (The Back-Edge Rule):
    ///    - If a neighbor is in State 1 (Visiting), a cycle is detected! Node is UNSAFE ──► return false.
    ///    - If a neighbor is in State 2 (Safe), skip it as it's already verified safe.
    ///    - If a neighbor is in State 0 (Unvisited), recurse. If child returns false, this node is UNSAFE.
    /// 3. Safe Promotion:
    ///    - If all outgoing edges successfully finish without hitting a cycle, mark node as State 2 (Safe).
    /// 4. Result Collection:
    ///    - Collect all node IDs with State 2 in ascending order (`0..n`).
    pub fn eventual_safe_nodes(graph: Vec<Vec<i32>>) -> Vec<i32> {
        // we would use 3-State DFS to determine the cycle !!
        // 0 - not visited;
        // 1 - current visiting or current cycle detected;
        // 2 - already visited as safe !!
        // maintain visited[u] only instead of visited set !!
        // dont need to create adjacent list because the problem already given us adjacent_list !!
        // then pick first u do dfs then call all the neighbor into dfs with him !!
        // --
        //

        // determine that current visited_state_rope[u] is 0,1,2 ?
        let mut visited_state_rope: Vec<usize> = vec![0; graph.len()];

        // we have to run on each node in adjacent_list because their could few nodes could hide
        // behind the cycled nodes to figure out them we need whole graph to be in dfs atleast even
        // tho dfn(u) would eventually caught up dfs(v) but the cycled nodes could stand wall for
        // those are not cycled !! got shadowed by the cycle one's ..

        let mut has_cycle: bool = false;
        for u in 0..graph.len() {
            // only run the dfs on those are not visited or cycled !!
            if visited_state_rope[u] == 0 {
                let res_u = Self::dfs_3_state_eval(u, &graph, &mut visited_state_rope);
                has_cycle = res_u;
            }
        }

        // now collect those got visited state of 2 from the graph !!

        // return the safe nodes (visited == 2)
        visited_state_rope
            .iter()
            .enumerate()
            .filter(|(node, state)| **state == 2)
            .map(|(node, state)| node as i32)
            .collect()
    }

    fn dfs_3_state_eval(
        node: usize,
        adjacent_list: &Vec<Vec<i32>>,
        visited_state: &mut Vec<usize>,
    ) -> bool {
        if visited_state[node] == 1 {
            return true; // bubble up because we are in back tracking !!
        }
        if visited_state[node] == 2 {
            return false; // already checked and verified no cycles on that rope !!
        }

        visited_state[node] = 1; // tie the rope moment we arrive on new Unvisited node from 0->1!!

        for neighbor in &adjacent_list[node] {
            let neib_res = Self::dfs_3_state_eval(*neighbor as usize, adjacent_list, visited_state);
            if neib_res {
                return true;
            }
            visited_state[*neighbor as usize] = 2; // mark that neighbor that doesnt cause us any cycle !!
        }
        visited_state[node] = 2; // now this node and all the connected nodes are checked and verified 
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
    graph: Vec<Vec<i32>>,
    expected: Vec<i32>,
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
        "🦀 LeetCode #802: Find Eventual Safe States (Medium / 3-State Directed DFS)",
        &format!(
            "{}\n{}",
            "Verifying Engine 3: 3-State Directed DFS Cycle Detection & Safe Node Filtering"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 03_lc802_find_eventual_safe_states`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases: Vec<BenchmarkCase> = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "LeetCode Example 1: 7-Node Graph with 3-Node Cycle (0->1->3->0)",
            graph: vec![
                vec![1, 2], // 0 -> 1, 2
                vec![2, 3], // 1 -> 2, 3
                vec![5],    // 2 -> 5 (safe)
                vec![0],    // 3 -> 0 (cycle with 0, 1)
                vec![5],    // 4 -> 5 (safe)
                vec![],     // 5 (terminal)
                vec![],     // 6 (terminal)
            ],
            expected: vec![2, 4, 5, 6],
        },
        BenchmarkCase {
            id: "TC-02",
            description: "LeetCode Example 2: Graph with Self-Loop (1->1) and Cycle (0->3->0)",
            graph: vec![vec![1, 2, 3, 4], vec![1, 2], vec![3, 4], vec![0, 4], vec![]],
            expected: vec![4],
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Completely Acyclic Tree DAG: All Paths Lead to Terminal Node 3",
            graph: vec![
                vec![1, 2], // 0 -> 1, 2
                vec![3],    // 1 -> 3
                vec![3],    // 2 -> 3
                vec![],     // 3 (terminal)
            ],
            expected: vec![0, 1, 2, 3],
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Completely Closed 3-Node Cycle: Zero Terminal Anchors",
            graph: vec![
                vec![1], // 0 -> 1
                vec![2], // 1 -> 2
                vec![0], // 2 -> 0
            ],
            expected: vec![],
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Disconnected Components: Node 0 in Self-Loop, Nodes 1 and 2 Safe",
            graph: vec![
                vec![0], // 0 -> 0 (self loop, unsafe)
                vec![],  // 1 (terminal, safe)
                vec![1], // 2 -> 1 (leads to terminal, safe)
            ],
            expected: vec![1, 2],
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Single Solitary Terminal Node with No Outgoing Edges",
            graph: vec![vec![]],
            expected: vec![0],
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Single Node with Self-Loop (Cannot Terminate)",
            graph: vec![vec![0]],
            expected: vec![],
        },
        BenchmarkCase {
            id: "TC-08",
            description: "Forked Path: Node 0 Branches to Safe Sink 2 and Cycle Node 1",
            graph: vec![
                vec![1, 2], // 0 -> 1 (unsafe) and 2 (safe) ──► 0 is UNSAFE!
                vec![1],    // 1 -> 1 (self loop, unsafe)
                vec![3],    // 2 -> 3 (safe)
                vec![],     // 3 (terminal, safe)
            ],
            expected: vec![2, 3],
        },
    ];

    let total_count = cases.len();
    let mut passed_count = 0;

    let mut summary_table = Table::new();
    summary_table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic);

    summary_table.set_header(vec![
        Cell::new("Test ID")
            .fg(Color::Cyan)
            .add_attribute(Attribute::Bold),
        Cell::new("Description").add_attribute(Attribute::Bold),
        Cell::new("Nodes").add_attribute(Attribute::Bold),
        Cell::new("Observed Result").add_attribute(Attribute::Bold),
        Cell::new("Latency").add_attribute(Attribute::Bold),
        Cell::new("Status").add_attribute(Attribute::Bold),
    ]);

    for tc in &cases {
        println!(
            "\n{} Running {} — {}",
            "▶".bold().bright_blue(),
            tc.id.bold().yellow(),
            tc.description
        );

        display_graph_panel(&format!("🔍 Graph Topology — {}", tc.id), &tc.graph);

        let input_snapshot = visualize_directed_graph(&tc.graph);
        let expected_desc = format!("{:?}", tc.expected);

        let start_time = Instant::now();
        let result = run_captured(|| Solution::eventual_safe_nodes(tc.graph.clone()));
        let elapsed_us = start_time.elapsed().as_micros();

        match result {
            Ok(observed) => {
                let observed_desc = format!("{:?}", observed);
                match validate_eventual_safe_nodes(&tc.graph, &observed, &tc.expected) {
                    Ok(()) => {
                        println!(
                            "  {} {} — Valid Safe Nodes: {:?} ({} µs)",
                            "✔ PASSED:".bold().bright_green(),
                            tc.id,
                            observed.cyan(),
                            elapsed_us
                        );
                        passed_count += 1;
                        summary_table.add_row(vec![
                            Cell::new(tc.id)
                                .fg(Color::Cyan)
                                .add_attribute(Attribute::Bold),
                            Cell::new(tc.description),
                            Cell::new(tc.graph.len().to_string()),
                            Cell::new(observed_desc).fg(Color::Green),
                            Cell::new(format!("{elapsed_us} µs"))
                                .set_alignment(CellAlignment::Right),
                            Cell::new("PASSED")
                                .fg(Color::Green)
                                .add_attribute(Attribute::Bold)
                                .set_alignment(CellAlignment::Center),
                        ]);
                    }
                    Err(err_msg) => {
                        println!(
                            "  {} {} — {}",
                            "✖ FAILED:".bold().bright_red(),
                            tc.id,
                            err_msg.bright_red()
                        );
                        render_diagnostic_diff(
                            tc.id,
                            tc.description,
                            &expected_desc,
                            &observed_desc,
                            &input_snapshot,
                            Some(&err_msg),
                            None,
                        );
                        summary_table.add_row(vec![
                            Cell::new(tc.id)
                                .fg(Color::Cyan)
                                .add_attribute(Attribute::Bold),
                            Cell::new(tc.description),
                            Cell::new(tc.graph.len().to_string()),
                            Cell::new(format!("Mismatch: {:?}", observed)).fg(Color::Red),
                            Cell::new(format!("{elapsed_us} µs"))
                                .set_alignment(CellAlignment::Right),
                            Cell::new("FAILED")
                                .fg(Color::Red)
                                .add_attribute(Attribute::Bold)
                                .set_alignment(CellAlignment::Center),
                        ]);
                    }
                }
            }
            Err(crash) => {
                println!(
                    "  {} {} — PANIC: {}",
                    "✖ CRASHED:".bold().bright_red(),
                    tc.id,
                    crash.message.bold().bright_red()
                );
                render_diagnostic_diff(
                    tc.id,
                    tc.description,
                    &expected_desc,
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
                    Cell::new(tc.graph.len().to_string()),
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
                "Successfully verified {}/{} test cases in {} µs total.\nAll 3-state directed DFS safe states, self-loops, and back-edges validated.",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_all_benchmarks() {
        assert!(run_benchmark_tests());
    }
}
