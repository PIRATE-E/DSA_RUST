#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #1091 — Shortest Path in Binary Matrix (Medium)
//! Topic / Domain: Topic 07 (Graphs) / Domain 1: Graph Traversal & BFS Wavefront
//!
//! Problem Statement:
//!   Given an `n x n` binary matrix `grid`, return the length of the shortest
//!   clear path in the matrix. If there is no clear path, return `-1`.
//!
//!   A clear path in a binary matrix is a path from the top-left cell `(0, 0)`
//!   to the bottom-right cell `(n - 1, n - 1)` such that:
//!     - All the visited cells of the path are `0`.
//!     - All adjacent cells of the path are 8-directionally connected (i.e.,
//!       they are different and share an edge or a corner).
//!
//!   The length of a clear path is the number of visited cells of this path.
//!
//! Algorithmic Invariants (Engine 2: 8-Directional BFS Wavefront):
//!   - The Entry & Exit Gate Invariant:
//!     If `grid[0][0] != 0` or `grid[n - 1][n - 1] != 0`, no clear path can exist
//!     ──► return `-1` immediately.
//!   - Trivial Single-Cell Matrix ($n = 1$):
//!     If `n == 1` and `grid[0][0] == 0`, the start cell is already the destination
//!     ──► return `1`.
//!   - 8-Directional Neighborhood Topology:
//!     From `(r, c)`, explore all 8 offsets `(dr, dc)` where `dr, dc \in {-1, 0, 1}`
//!     and `(dr, dc) != (0, 0)`.
//!   - Unweighted BFS Shortest-Path Optimality:
//!     Every 8-directional step has uniform weight $w = 1$. Concentric ripple expansion
//!     (BFS) guarantees that the first time `(n - 1, n - 1)` is reached, its distance
//!     is mathematically guaranteed to be minimal.
//!   - Enqueue-Time In-Place Sinking (Hospital Wristband Law):
//!     Mark `grid[nr][nc] = 1` (or distance) at the exact moment of enqueuing.
//!     Never defer marking to dequeue time; doing so causes exponential queue bloat
//!     and redundant state expansions ($O(8^D)$).
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - Static 8-Direction Offset Array:
//!     Use `const DIRS: [(i32, i32); 8] = [(-1,-1), (-1,0), (-1,1), (0,-1), (0,1), (1,-1), (1,0), (1,1)];`
//!     to express 8-directional moves cleanly without nested loops.
//!   - Signed vs. Unsigned Boundary Arithmetic:
//!     Convert `(r as i32 + dr, c as i32 + dc)` to handle negative offsets safely,
//!     then guard `nr >= 0 && nr < n as i32 && nc >= 0 && nc < n as i32` before casting
//!     back to `usize` for grid indexing.
//!   - Ring Buffer Queue:
//!     Use `std::collections::VecDeque<(usize, usize, i32)>` or level-by-level
//!     wavefront freezing `let wave_len = queue.len();`.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 04_lc1091_shortest_path_in_binary_matrix
//! ============================================================================

use std::collections::VecDeque;
use std::time::Instant;

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #1091 operates on 2D vector primitives: grid: Vec<Vec<i32>>)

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
        grid_snapshot: &str,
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
            "Binary Grid Layout & Topology:".bold().cyan(),
            grid_snapshot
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
            "Shortest Path Length Diff".bold().bright_magenta(),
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

pub mod grid_visualizers {
    use owo_colors::OwoColorize;

    /// Renders the binary matrix with start (0,0), goal (n-1, n-1), clear cells, and blocked walls.
    pub fn visualize_binary_matrix(grid: &[Vec<i32>]) -> String {
        if grid.is_empty() || grid[0].is_empty() {
            return "  (Empty Grid)".dimmed().to_string();
        }

        let n = grid.len();
        let mut out = String::new();
        out.push_str(&format!(
            "  Matrix Size: {} × {} | Start: (0,0) ──► Destination: ({},{})\n",
            n.bold().cyan(),
            n.bold().cyan(),
            n - 1,
            n - 1
        ));
        out.push_str("  ─────────────────────────────────────────────────────────────\n");

        // Column header
        out.push_str("        ");
        for c in 0..n {
            out.push_str(&format!(" {:^8}", format!("c{c}").dimmed()));
        }
        out.push('\n');

        for r in 0..n {
            out.push_str(&format!("  {:>3}  │", format!("r{r}").dimmed()));
            for c in 0..n {
                let is_start = r == 0 && c == 0;
                let is_goal = r == n - 1 && c == n - 1;

                let cell_badge = match (grid[r][c], is_start, is_goal) {
                    (0, true, true) => format!("[{}]", "START/GOAL".bold().bright_magenta()),
                    (0, true, false) => format!("[{}]", "START 0".bold().bright_green()),
                    (0, false, true) => format!("[{}]", " GOAL 0 ".bold().bright_green()),
                    (0, false, false) => format!("[{}]", "  0 ·   ".dimmed()),
                    (1, true, _) => format!("[{}]", "BLOCKED!".bold().bright_red()),
                    (1, _, true) => format!("[{}]", "BLOCKED!".bold().bright_red()),
                    (1, false, false) => format!("[{}]", "  1 █   ".bold().bright_yellow()),
                    _ => format!("  {:^5} ", "?"),
                };
                out.push_str(&format!(" {cell_badge}"));
            }
            out.push('\n');
        }

        out.push_str("  ─────────────────────────────────────────────────────────────\n");
        out.push_str(&format!(
            "  Legend: {} | {} | {} | {}\n",
            "[START 0]".bold().bright_green(),
            "[ GOAL 0 ]".bold().bright_green(),
            "[  0 ·   ]".dimmed(),
            "[  1 █   ]".bold().bright_yellow()
        ));

        out
    }

    /// Validates structural invariants of shortest path in binary matrix.
    pub fn validate_shortest_path_invariants(
        grid: &[Vec<i32>],
        actual: i32,
        expected: i32,
    ) -> Result<(), String> {
        let n = grid.len();

        // 1. Entry & Exit Gate Invariant
        if grid[0][0] != 0 || grid[n - 1][n - 1] != 0 {
            if actual != -1 {
                return Err(format!(
                    "Entry/Exit gate blocked invariant violated! grid[0][0]={} and grid[n-1][n-1]={}, so path MUST be -1, but observed {}",
                    grid[0][0],
                    grid[n - 1][n - 1],
                    actual
                ));
            }
        }

        // 2. Non-negative / Non-zero Check
        if actual != -1 && actual <= 0 {
            return Err(format!(
                "Invalid path length {} observed! Path length must be -1 (unreachable) or >= 1 (number of cells visited).",
                actual
            ));
        }

        // 3. Path Length Upper Bound Check
        if actual != -1 && actual > (n * n) as i32 {
            return Err(format!(
                "Path length {} exceeds total matrix cell count {}! Path cannot visit more cells than exist.",
                actual,
                n * n
            ));
        }

        // 4. Exact Match Against Expected
        if actual != expected {
            return Err(format!(
                "Shortest path length mismatch! Expected {}, but observed {}",
                expected, actual
            ));
        }

        Ok(())
    }
}

// ==============================================================================
// 🧠 SECTION 3: LEARNER WORKSPACE (SACRED LAW — IMPLEMENTATION STUB)
// ==============================================================================

// use std::collections::VecDeque;
pub struct Solution;

impl Solution {
    /// Returns the length of the shortest clear path in the binary matrix, or -1.
    ///
    /// # Implementation Invariants to Honor (Engine 2: 8-Directional BFS Wavefront):
    /// 1. Entry / Exit Gate Check:
    ///    - If `grid[0][0] != 0` or `grid[n - 1][n - 1] != 0`, return -1 immediately.
    /// 2. Single-Cell Matrix ($n = 1$):
    ///    - If `n == 1`, return 1 immediately.
    /// 3. Static 8-Direction Offset Array:
    ///    - `const DIRS: [(i32, i32); 8] = [(-1,-1), (-1,0), (-1,1), (0,-1), (0,1), (1,-1), (1,0), (1,1)];`
    /// 4. Queue Priming & Sinking:
    ///    - Use `let mut queue = VecDeque::new();` storing `(r, c, dist)`.
    ///    - Push `(0, 0, 1)`.
    ///    - Mark `grid[0][0] = 1` immediately to prevent re-visiting the starting cell.
    /// 5. BFS Loop:
    ///    - While `let Some((r, c, dist)) = queue.pop_front()`:
    ///      - If `r == n - 1 && c == n - 1`, return `dist`.
    ///      - For each `(dr, dc)` in `DIRS`:
    ///        - Compute `nr = r as i32 + dr`, `nc = c as i32 + dc`.
    ///        - If `nr >= 0 && nr < n as i32 && nc >= 0 && nc < n as i32`:
    ///          - Convert to `usize`: `let (ur, uc) = (nr as usize, nc as usize);`
    ///          - If `grid[ur][uc] == 0`:
    ///            - Mark `grid[ur][uc] = 1;` (Enqueue-time sinking / Hospital wristband!)
    ///            - `queue.push_back((ur, uc, dist + 1));`
    /// 6. Destination Unreachable:
    ///    - If queue empties without reaching `(n - 1, n - 1)`, return -1.
    pub fn shortest_path_binary_matrix(mut grid: Vec<Vec<i32>>) -> i32 {
        // [SACRED LEARNER WORKSPACE]
        // Learner writes 100% of the algorithmic logic below.

        // strategy
        // we got grid matrix where we have to reach from TOP-LEFT(0,0) to BOTTOM_RIGHT(n-1,n-1)
        // if grid[r][c] == 0 means not visited or open to travel
        // if grid[r][c] == 1 means visited or wall closed to travel (provided by question it self)
        //
        // use BFS to travel from (0,0) to (n-1,n-1)
        // keep marking every
        // popped cell (grid[r][c] = 1) from the wave_queue because to prevent
        // 8 directional cycle like snake eating his tail
        // instead of pick 4 neighbours we have to pick 8 neighbours those are 0 (open)
        //

        // what if the (0,0) is already provided by question as 1(closed to travel) or
        // the (n-1,n-1) could be also provided by question as 1(closed) return
        // we cannt reach because question told us to travel from (0,0) to (n-1,n-1)

        if grid[0][0] == 1 || grid[grid.len() - 1][grid.len() - 1] == 1 {
            return -1;
        }

        let mut path_travelled = 0; // because question is counting (0,0) as already travelled by 1

        // we dont required to scan the grid because we are told the starting point of
        // spread of BFS is (0,0)

        let mut wave_queue = VecDeque::<(usize, usize)>::new();
        // starting point of the spread provided by qns
        wave_queue.push_back((0, 0));
        // how many directions we got to spread in ?? it is 8 directions

        let mut path_found_flg = false;

        while !path_found_flg && !wave_queue.is_empty() {
            for _ in 0..wave_queue.len() {
                let (row, col) = wave_queue.pop_front().unwrap();

                // what if we reached the (n-1,n-1)
                if row == (grid.len() - 1) && col == (grid[grid.len() - 1].len() - 1) {
                    path_found_flg = true;
                }
                // mark it 0 -> 1 because now we travelled it we wont want to travel it back again
                grid[row][col] = 1;
                // now lets move to spread up branches !! in 8 directions

                // for bit of second they could be reach to (0-1,0-1) even virtually
                // and not gonna traversed that direction but this could cause rust to crash
                //
                let r = row as isize;
                let c = col as isize;

                let four_directions = [
                    (r - 1, c), // TOP
                    (r + 1, c), // DOWN
                    (r, c - 1), // LEFT
                    (r, c + 1), // RIGHT
                    //
                    (r - 1, c - 1), // TOP LEFT
                    (r - 1, c + 1), // TOP RIGHT
                    (r + 1, c + 1), // DOWN RIGHT
                    (r + 1, c - 1), // DOWN LEFT
                ];

                for (next_row_travel, next_col_travel) in &four_directions {
                    if *next_row_travel < 0
                        || *next_row_travel >= grid.len() as isize
                        || *next_col_travel < 0
                        || *next_col_travel >= grid[0].len() as isize
                    {
                        continue;
                    }

                    // because grid accept only usize cast them into valid indexes

                    let valid_r = *next_row_travel as usize;
                    let valid_c = *next_col_travel as usize;

                    // only required open(0)
                    if grid[valid_r][valid_c] == 1 {
                        continue;
                    }

                    // now because we have to travelled (spread) into the neighbours
                    // push them into the wave_queue

                    wave_queue.push_back((valid_r, valid_c));

                    // mark that as it got pushed into the wave_queue because what if that current
                    // neighbour could be also neighbour of any other cell which is already present
                    // in the wave_queue so if we didnt marked that as 1(closed wall) that means this could
                    // lead to duplicate cells in the wave_queue !

                    grid[valid_r][valid_c] = 1;
                }
            }
            // wave spread = 1 increment in travel
            path_travelled += 1;
        }

        if path_found_flg { path_travelled } else { -1 }
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    grid: Vec<Vec<i32>>,
    expected: i32,
}

pub fn run_benchmark() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use grid_visualizers::*;
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    // 1. Top Title Panel
    print_panel(
        "🦀 LeetCode #1091: Shortest Path in Binary Matrix (Medium)",
        &format!(
            "{}\n{}\n{}",
            "Engine 2: 8-Directional BFS Wavefront & In-Place Sinking"
                .bold()
                .cyan(),
            "Algorithmic Invariant: Unweighted BFS expands in concentric ripples. First time reaching (n-1, n-1) is strictly minimal."
                .dimmed(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 04_lc1091_shortest_path_in_binary_matrix`)".dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Standard 2x2 Matrix (Direct Diagonal Clear Path)",
            grid: vec![vec![0, 1], vec![1, 0]],
            expected: 2,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Standard 3x3 Matrix (Winding Path via Clear Cells)",
            grid: vec![vec![0, 0, 0], vec![1, 1, 0], vec![1, 1, 0]],
            expected: 4,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Completely Blocked Wall (Goal Unreachable)",
            grid: vec![vec![0, 1, 1], vec![1, 1, 1], vec![1, 1, 0]],
            expected: -1,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Blocked Entrance Gate (grid[0][0] == 1)",
            grid: vec![vec![1, 0, 0], vec![0, 0, 0], vec![0, 0, 0]],
            expected: -1,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Trivial 1x1 Matrix (Start IS Goal)",
            grid: vec![vec![0]],
            expected: 1,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "4x4 Maze with Diagonal Short-Cuts",
            grid: vec![
                vec![0, 1, 1, 0],
                vec![0, 0, 1, 0],
                vec![1, 0, 0, 0],
                vec![1, 1, 1, 0],
            ],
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
            Cell::new("Grid Size")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Expected")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Observed")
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
        let grid_snapshot = visualize_binary_matrix(&tc.grid);
        print_panel(
            &format!("🔍 Input Matrix Layout — {} ({})", tc.id, tc.description),
            &grid_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = Instant::now();
        let grid_clone = tc.grid.clone();
        let exec_res = run_captured(|| Solution::shortest_path_binary_matrix(grid_clone));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_shortest_path_invariants(&tc.grid, actual, tc.expected);
                let is_match = actual == tc.expected && inv_res.is_ok();

                let obs_str = format!("{actual}");
                let exp_str = format!("{}", tc.expected);

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Shortest Path: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        obs_str.bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("{} × {}", tc.grid.len(), tc.grid.len())),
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
                        &grid_snapshot,
                        inv_err.as_deref(),
                        None,
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("{} × {}", tc.grid.len(), tc.grid.len())),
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
                let exp_str = format!("{}", tc.expected);
                render_diagnostic_diff(
                    tc.id,
                    tc.description,
                    &exp_str,
                    "RUNTIME PANIC / UNIMPLEMENTED",
                    &grid_snapshot,
                    None,
                    Some(&crash),
                );
                summary_table.add_row(vec![
                    Cell::new(tc.id)
                        .fg(Color::Yellow)
                        .add_attribute(Attribute::Bold),
                    Cell::new(tc.description),
                    Cell::new(format!("{} × {}", tc.grid.len(), tc.grid.len())),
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
            "🏆 Execution Status — Shortest Path Invariants Verified",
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
                "Compare Expected Path Length vs. Inner Actual Reality, Diff, and Crash Source Line."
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
