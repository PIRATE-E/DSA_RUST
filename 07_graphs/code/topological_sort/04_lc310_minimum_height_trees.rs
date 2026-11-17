#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #310 — Minimum Height Trees (Medium)
//! Topic / Domain: Topic 07 (Graphs) / Domain 2: Topological Sort & DAG Processing
//!
//! Problem Statement:
//!   A tree is an undirected graph in which any two vertices are connected by
//!   exactly one path. In other words, any connected graph without simple cycles
//!   is a tree.
//!
//!   Given a tree of `n` nodes labeled from `0` to `n - 1`, and an array of
//!   `n - 1` `edges` where `edges[i] = [a_i, b_i]` indicates that there is an
//!   undirected edge between the two nodes `a_i` and `b_i` in the tree, you can
//!   choose any node of the tree as the root. When you select a node `x` as the
//!   root, the result tree has height `h`. Among all possible rooted trees, those
//!   with minimum height (i.e. `min(h)`) are called minimum height trees (MHTs).
//!
//!   Return a list of all MHT root labels. You can return the result in any order.
//!
//! Algorithmic Invariants (Engine 3: Concept 3E — Inward Leaf Peeling / Reverse Topo BFS):
//!   - The Centroid Theorem: A tree has at most TWO centroids (centers).
//!     - If the longest diameter path has an odd number of nodes, there is exactly 1 center.
//!     - If the longest diameter path has an even number of nodes, there are exactly 2 centers.
//!     - Therefore, the answer set always has length 1 or 2 (`1 <= centroids.len() <= 2`).
//!   - The Reverse Kahn's Analogy (Inward Peeling):
//!     - Standard Kahn's: Starts at nodes with in-degree 0 (sources) and moves forward.
//!     - Inward Leaf Peeling: Starts at nodes with degree 1 (leaves) and moves inward
//!       toward the core center, peeling off the perimeter layer by layer!
//!   - The Wavefront Shrink Law:
//!     - At each wave, identify all current leaves (nodes with `degree == 1`).
//!     - Simultaneously peel all leaves in the current wave and reduce their neighbors'
//!       degrees by 1.
//!     - Decrement the total remaining node count by the wave size: `remaining -= wave_size`.
//!     - Push any neighbor whose degree drops to 1 into the next wave queue.
//!   - The Termination Anchor:
//!     - Continue peeling while `remaining > 2`.
//!     - When `remaining <= 2`, the nodes currently remaining are the tree centroids!
//!   - The Trivial Base Case:
//!     - If `n == 1`, `edges` is empty. The root is trivially `vec![0]`.
//!     - If `n == 2`, the roots are trivially `vec![0, 1]`.
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - Flat Degree Array vs. In-Place Graph Mutation:
//!     Instead of mutating `Vec<HashSet<usize>>` in-place (which incurs hash overhead and
//!     borrow-checker contention), maintain a static adjacency list `Vec<Vec<usize>>` and
//!     a separate flat `degree: Vec<usize>` array. Decrementing indices in a flat array
//!     is zero-allocation and blazingly fast.
//!   - Wavefront Queue (`VecDeque<usize>`):
//!     Use `std::collections::VecDeque` to process wave layers cleanly using
//!     `let wave_len = queue.len()`.
//!   - Result Sorting for Determinism:
//!     While LeetCode accepts results in any order, sorting `centroids.sort()` guarantees
//!     deterministic diagnostic comparison and invariant checks.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 04_lc310_minimum_height_trees
//! ============================================================================

use std::time::Instant;

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #310 operates on primitive integers and nested vectors:
//  fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32>)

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
        tree_snapshot: &str,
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
            "{}\n{}",
            "Tree Topology & Node Degrees:".bold().cyan(),
            tree_snapshot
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
            "Centroid Result Diff".bold().bright_magenta(),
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

pub mod tree_visualizers {
    use owo_colors::OwoColorize;

    /// Renders undirected tree topology, node degrees, and highlights initial degree-1 leaves.
    pub fn visualize_tree_topology(n: i32, edges: &[Vec<i32>]) -> String {
        let n_usize = n as usize;
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n_usize];
        let mut degrees = vec![0usize; n_usize];

        for edge in edges {
            let u = edge[0] as usize;
            let v = edge[1] as usize;
            if u < n_usize && v < n_usize {
                adj[u].push(v);
                adj[v].push(u);
                degrees[u] += 1;
                degrees[v] += 1;
            }
        }

        let mut out = String::new();
        out.push_str(&format!(
            "  Total Nodes (V): {} | Total Edges (E = V-1): {}\n",
            n.bold().cyan(),
            edges.len().bold().yellow()
        ));
        out.push_str("  ─────────────────────────────────────────────────────────────\n");
        out.push_str("  Node │ Degree │ Role / Classification      │ Undirected Neighbors\n");
        out.push_str("  ─────┼────────┼────────────────────────────┼────────────────────────\n");

        let mut initial_leaves = Vec::new();

        for i in 0..n_usize {
            let deg = degrees[i];
            let role_badge = if n <= 2 {
                format!("{:>2} [TRIVIAL ROOT]", deg)
                    .bold()
                    .bright_green()
                    .to_string()
            } else if deg == 1 {
                initial_leaves.push(i);
                format!("{:>2} [LEAF: DEGREE-1]", deg)
                    .bold()
                    .bright_green()
                    .to_string()
            } else if deg == 0 {
                format!("{:>2} [ISOLATED NODE]", deg)
                    .bold()
                    .bright_yellow()
                    .to_string()
            } else {
                format!("{:>2} (Internal Branch)", deg).dimmed().to_string()
            };

            let neighbors_str = if adj[i].is_empty() {
                "  · (None)".dimmed().to_string()
            } else {
                let nbrs: Vec<String> = adj[i].iter().map(|v| format!("N{v}")).collect();
                format!("  ─── [{}]", nbrs.join(", ").cyan())
            };

            out.push_str(&format!(
                "  {:>4} │ {:<26} │ {}\n",
                format!("N{i}").bold(),
                role_badge,
                neighbors_str
            ));
        }

        out.push_str("  ─────────────────────────────────────────────────────────────\n");
        if initial_leaves.is_empty() && n > 2 {
            out.push_str(&format!(
                "  Initial Wave-0 Leaves: {}\n",
                "None (Invalid Tree or Cyclic Graph!)".bright_red()
            ));
        } else {
            let leaves_str: Vec<String> = initial_leaves.iter().map(|l| format!("N{l}")).collect();
            out.push_str(&format!(
                "  Initial Wave-0 Leaves (Ready for Peel): [{}]\n",
                leaves_str.join(", ").bold().bright_green()
            ));
        }

        out
    }

    /// Validates the fundamental structural invariants of the Centroid Theorem.
    pub fn validate_mht_invariants(
        n: i32,
        edges: &[Vec<i32>],
        actual: &[i32],
        expected: &[i32],
    ) -> Result<(), String> {
        // 1. Centroid Count Theorem: A tree must have between 1 and 2 centroids.
        if actual.is_empty() {
            return Err(
                "Returned centroid list is empty! A valid tree must have 1 or 2 centers."
                    .to_string(),
            );
        }
        if actual.len() > 2 {
            return Err(format!(
                "Centroid count violation! Observed {} centroids ({:?}). A tree mathematically has at most 2 centroids.",
                actual.len(),
                actual
            ));
        }

        // 2. Node range check: Every returned centroid must be in 0..n
        for &node in actual {
            if node < 0 || node >= n {
                return Err(format!(
                    "Returned node ID {} is outside valid node range 0..{}",
                    node, n
                ));
            }
        }

        // 3. Duplicate check
        if actual.len() == 2 && actual[0] == actual[1] {
            return Err(format!(
                "Duplicate centroid node ID {} detected in answer array",
                actual[0]
            ));
        }

        // 4. Exact Set Match Against Expected
        let mut actual_sorted = actual.to_vec();
        actual_sorted.sort_unstable();
        let mut expected_sorted = expected.to_vec();
        expected_sorted.sort_unstable();

        if actual_sorted != expected_sorted {
            return Err(format!(
                "Centroid set mismatch! Expected {:?}, but observed {:?}",
                expected_sorted, actual_sorted
            ));
        }

        Ok(())
    }
}

// ==============================================================================
// 🧠 SECTION 3: LEARNER WORKSPACE (SACRED LAW — IMPLEMENTATION STUB)
// ==============================================================================

use std::collections::VecDeque;
pub struct Solution;

impl Solution {
    /// Returns all Minimum Height Tree (MHT) root labels in any order.
    ///
    /// # Implementation Invariants to Honor (Engine 3: Inward Leaf Peeling):
    /// 1. Base Case:
    ///    - If `n <= 2`, return all nodes `(0..n).collect()` directly.
    /// 2. Graph & Degree Arena Construction:
    ///    - Build an undirected adjacency list `adj: Vec<Vec<usize>>` and a flat
    ///      `degree: Vec<usize>` array.
    /// 3. Initial Leaf Identification:
    ///    - Collect all nodes with `degree[i] == 1` into a queue (`VecDeque<usize>`).
    /// 4. Inward Peeling Loop:
    ///    - Track `remaining_nodes = n as usize`.
    ///    - While `remaining_nodes > 2`:
    ///      - `let wave_size = queue.len();`
    ///      - `remaining_nodes -= wave_size;`
    ///      - Drain the current wave of leaves:
    ///        - For each leaf, visit each `neighbor in &adj[leaf]`.
    ///        - Decrement `degree[neighbor] -= 1`.
    ///        - If `degree[neighbor] == 1`, push `neighbor` into the next wave.
    /// 5. Remaining Nodes:
    ///    - The nodes left in `queue` when the loop exits are the tree centroids!
    ///    - Convert them to `i32` and return.
    pub fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        // [SACRED LEARNER WORKSPACE]
        // Learner writes 100% of the algorithmic logic below.
        //
        // we got n nodes and edge list we have to figure out the centroids because the making the
        // root node to centroids would cause the tree to be get half in hight as possible !!
        // centroids could be 1<= cn <= 2: for even 2 for odd 1
        // we would use kahn's algorithm to track the exact order of every in degree getting 1
        // we have to peal off the in degree of 1
        // and the result vector could contains only 1 or 2 max as the root node candidates !!
        //

        // guard edge case of if there is total n <= 2 means they cannt be re shuffle they are
        // exactly the centroids so return them as it is !!
        if n <= 2 {
            return (0..n).collect();
        }

        let mut adj_vec: Vec<Vec<usize>> = vec![vec![]; n as usize];
        // because centroids are the actual root nodes cause least hight
        // and their could be only 2 centroids in any A Cyclic tree !!
        let mut res_vec = Vec::<i32>::with_capacity(3);

        // well even tho graph is undirected means total_degree == in-degree but i would
        // be explicit just count in-degree
        let mut in_degree = vec![0usize; n as usize];
        // wave_queue containing the nodes(u) of in-degree == 1
        let mut wave_queue = VecDeque::<i32>::new();

        for bucket in edges.iter() {
            let u = bucket[0];
            let v = bucket[1];

            adj_vec[u as usize].push(v as usize);
            adj_vec[v as usize].push(u as usize);

            in_degree[u as usize] += 1;
            in_degree[v as usize] += 1;
        }

        // -- now we have to go inward from outer most leafs nodes to centroids (innder layers)
        // to do that we need to first grab the nodes with in-degree of 1
        // and add then into the wave_queue reject them and then adjust the -=1 to the in-degree of
        // neighbors
        // then do that until the innerlayers (n - processed_nodes(in-degree = 1)) is <= 2
        //
        // 0 -> 1 -> 2 -> 3 -> 4 centroids = [2] (even n)
        // 0 -> 1 -> 2 -> 3 -> 4 -> 5 centroids = [2,3] (odd n)
        //
        //

        // starter of leaf nodes to be added in the wave_queue
        //

        for (inx, degree) in in_degree.iter().enumerate() {
            if *degree as u8 == 1u8 {
                wave_queue.push_back(inx as i32);
            }
        }

        // kahns algorithm for in-degree = 1 instead of in-degree = 0

        let mut processed_nodes: usize = 0;
        while n as usize - processed_nodes > 2 {
            processed_nodes += wave_queue.len();
            // pill of the outer leafs of in-degree = 1
            for _ in 0..wave_queue.len() {
                let outer_leaf = wave_queue.pop_front().unwrap();
                // now because outer layer of leaf got pilled of there are new leafs as
                // out leafs by making them in-degree -= 1 and adding them if they got in-degree==1
                for inner_neib in &adj_vec[outer_leaf as usize] {
                    in_degree[*inner_neib] -= 1;

                    if in_degree[*inner_neib] == 1 {
                        wave_queue.push_back(*inner_neib as i32);
                    }
                }
            }
        }
        wave_queue.into_iter().collect::<Vec<i32>>()
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    n: i32,
    edges: Vec<Vec<i32>>,
    expected: Vec<i32>,
}

pub fn run_benchmark() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use owo_colors::OwoColorize;
    use rich_console::*;
    use tree_visualizers::*;

    install_panic_hook();

    // 1. Top Title Panel
    print_panel(
        "🦀 LeetCode #310: Minimum Height Trees (Medium)",
        &format!(
            "{}\n{}\n{}",
            "Engine 3 / Concept 3E — Inward Leaf Peeling (Degree-1 Topological BFS)"
                .bold()
                .cyan(),
            "Algorithmic Invariant: A tree has at most 2 centroids. Peel degree-1 leaves inward until remaining <= 2."
                .dimmed(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 04_lc310_minimum_height_trees`)".dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Star Tree (Odd Diameter, 1 Centroid at Core)",
            n: 4,
            edges: vec![vec![1, 0], vec![1, 2], vec![1, 3]],
            expected: vec![1],
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Branching Tree (Even Diameter, 2 Centroids [3, 4])",
            n: 6,
            edges: vec![vec![3, 0], vec![3, 1], vec![3, 2], vec![3, 4], vec![5, 4]],
            expected: vec![3, 4],
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Trivial Single-Node Tree (n = 1, No Edges)",
            n: 1,
            edges: vec![],
            expected: vec![0],
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Minimal Two-Node Tree (n = 2, Both are Centroids)",
            n: 2,
            edges: vec![vec![0, 1]],
            expected: vec![0, 1],
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Linear 5-Node Chain (0-1-2-3-4, Odd Diameter, Center [2])",
            n: 5,
            edges: vec![vec![0, 1], vec![1, 2], vec![2, 3], vec![3, 4]],
            expected: vec![2],
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Symmetric Branching Tree (Odd Diameter, Unique Center [1])",
            n: 7,
            edges: vec![
                vec![0, 1],
                vec![1, 2],
                vec![1, 3],
                vec![2, 4],
                vec![3, 5],
                vec![3, 6],
            ],
            expected: vec![1],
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
            Cell::new("Nodes / Edges")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Expected Centroids")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Observed Centroids")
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

        // Section 2 Visualizer rendering
        let tree_snapshot = visualize_tree_topology(tc.n, &tc.edges);
        print_panel(
            &format!("🔍 Input Tree Topology — {} ({})", tc.id, tc.description),
            &tree_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = Instant::now();
        let n_val = tc.n;
        let edges_clone = tc.edges.clone();
        let exec_res = run_captured(|| Solution::find_min_height_trees(n_val, edges_clone));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(mut actual) => {
                actual.sort_unstable();
                let mut expected_sorted = tc.expected.clone();
                expected_sorted.sort_unstable();

                let inv_res = validate_mht_invariants(tc.n, &tc.edges, &actual, &expected_sorted);
                let is_match = actual == expected_sorted && inv_res.is_ok();

                let obs_str = format!("{actual:?}");
                let exp_str = format!("{expected_sorted:?}");

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Centroids: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        obs_str.bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("V={}, E={}", tc.n, tc.edges.len())),
                        Cell::new(&exp_str).fg(Color::Green),
                        Cell::new(&obs_str).fg(Color::Green),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("PASSED")
                            .fg(Color::Green)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                } else {
                    let inv_err = inv_res.err();
                    render_diagnostic_diff(
                        tc.id,
                        tc.description,
                        &exp_str,
                        &obs_str,
                        &tree_snapshot,
                        inv_err.as_deref(),
                        None,
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("V={}, E={}", tc.n, tc.edges.len())),
                        Cell::new(&exp_str).fg(Color::Green),
                        Cell::new(&obs_str).fg(Color::Red),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("FAILED")
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                }
            }
            Err(crash) => {
                let exp_str = format!("{:?}", tc.expected);
                render_diagnostic_diff(
                    tc.id,
                    tc.description,
                    &exp_str,
                    "RUNTIME PANIC / UNIMPLEMENTED",
                    &tree_snapshot,
                    None,
                    Some(&crash),
                );
                summary_table.add_row(vec![
                    Cell::new(tc.id)
                        .fg(Color::Yellow)
                        .add_attribute(Attribute::Bold),
                    Cell::new(tc.description),
                    Cell::new(format!("V={}, E={}", tc.n, tc.edges.len())),
                    Cell::new(&exp_str).fg(Color::Green),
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
        "📊 BENCHMARK EXECUTION SUMMARY".bold().bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — Centroid Invariants Verified",
            &format!(
                "{}",
                format!(
                    "🎉 ALL {passed_count}/{total_count} BENCHMARK TEST CASES PASSED SUCCESSFULLY!"
                )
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
                "Compare Expected Centroids vs. Inner Actual Reality, Token Diff, and Crash Source Line."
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
    if run_benchmark() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
