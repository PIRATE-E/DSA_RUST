#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #200 — Number of Islands (Medium)
//! Topic / Domain: Topic 07 (Graphs) / Domain 1: Graph Traversal
//!
//! Problem Statement:
//!   Given an `m x n` 2D binary grid `grid` which represents a map of `'1'`s (land)
//!   and `'0'`s (water), return the number of islands.
//!
//!   An island is surrounded by water and is formed by connecting adjacent lands
//!   horizontally or vertically. You may assume all four edges of the grid are all
//!   surrounded by water.
//!
//! Algorithmic Invariants:
//!   - Implicit Graph Topology: Each cell `(r, c)` is a vertex. A bidirectional
//!     edge exists between `(r, c)` and its 4 orthogonal neighbors `(nr, nc)`
//!     if and only if both cells are `'1'`.
//!   - Connected Component Invariant: Each connected component of `'1'`s constitutes
//!     exactly 1 island.
//!   - Sinking / Visited Invariant: To avoid allocating an extra O(M x N) boolean
//!     matrix, we can "sink" visited land in-place by mutating `grid[r][c] = '0'`.
//!     Once sunk, a cell acts as water and will never be traversed again.
//!   - Outer Scanner Invariant: Scanning the grid row-by-row and encountering a `'1'`
//!     guarantees the discovery of a *brand-new, previously unseen island*.
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - `usize` Underflow Defense: In Rust, `0usize - 1` panics with arithmetic
//!     underflow in debug mode! Always guard backward steps: `if r > 0 { dfs(r - 1, c); }`.
//!   - In-Place Mutation: Taking `&mut Vec<Vec<char>>` allows zero-allocation state
//!     tracking without needing `HashSet<(usize, usize)>` or a secondary matrix.
//!   - Clean Coordinate Direction Tuples: Iterating over offsets or using explicit
//!     guards keeps boundary logic clean and idiomatic.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 02_lc200_number_of_islands
//! ============================================================================

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #200 operates directly on 2D vectors: Vec<Vec<char>>)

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
            Cell::new("Grid Operation")
                .fg(Color::Yellow)
                .add_attribute(Attribute::Bold),
            Cell::new(step_description)
                .fg(Color::Cyan)
                .add_attribute(Attribute::Bold),
        ]);
        diag.add_row(vec![
            Cell::new("Expected Islands")
                .fg(Color::Yellow)
                .add_attribute(Attribute::Bold),
            Cell::new(expected_output)
                .fg(Color::Green)
                .add_attribute(Attribute::Bold),
        ]);
        diag.add_row(vec![
            Cell::new("Observed Islands")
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
                Cell::new("2D Grid Topology")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

pub mod grid_visualizers {
    use owo_colors::OwoColorize;

    /// Renders a color-coded 2D ASCII grid with coordinate axes
    pub fn visualize_grid(grid: &[Vec<char>]) -> String {
        if grid.is_empty() || grid[0].is_empty() {
            return "  [ Empty Grid ]".dimmed().to_string();
        }

        let rows = grid.len();
        let cols = grid[0].len();
        let mut out = String::new();

        out.push_str(&format!(
            "  Grid Dimensions: {} rows × {} cols\n",
            rows.to_string().bold().bright_yellow(),
            cols.to_string().bold().bright_yellow()
        ));

        // Column index header
        out.push_str("       ");
        for c in 0..cols.min(15) {
            out.push_str(&format!(" c{:<2}", c).dimmed().to_string());
        }
        if cols > 15 {
            out.push_str(" ...");
        }
        out.push('\n');

        // Rows
        for r in 0..rows.min(10) {
            out.push_str(&format!("  r{:<2} │", r).dimmed().to_string());
            for c in 0..cols.min(15) {
                let ch = grid[r][c];
                if ch == '1' {
                    out.push_str(&format!("  {}", "█".bold().bright_green()));
                } else {
                    out.push_str(&format!("  {}", "·".dimmed()));
                }
            }
            if cols > 15 {
                out.push_str(" ...");
            }
            out.push('\n');
        }
        if rows > 10 {
            out.push_str(&format!("  ... and {} more rows\n", rows - 10));
        }

        out.push_str(&format!(
            "  Legend: {} = Land ('1'), {} = Water ('0')\n",
            "█".bold().bright_green(),
            "·".dimmed()
        ));

        out.trim_end().to_string()
    }

    /// Validates basic invariants on the returned island count
    pub fn validate_islands_invariants(
        grid: &[Vec<char>],
        actual: i32,
        expected: i32,
    ) -> Result<(), String> {
        if actual < 0 {
            return Err(format!(
                "Island count cannot be negative, observed {actual}."
            ));
        }
        let total_cells = (grid.len() * grid.get(0).map_or(0, |r| r.len())) as i32;
        if actual > total_cells {
            return Err(format!(
                "Island count ({actual}) cannot exceed total grid cells ({total_cells})!"
            ));
        }
        if actual != expected {
            return Err(format!(
                "Island count mismatch: expected {expected}, but observed {actual}."
            ));
        }
        Ok(())
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (SACRED ZONE)
// ==============================================================================
//
// Architectural Blueprint:
// 1. Guard against empty grid: if `grid.is_empty() || grid[0].is_empty()`, return 0.
// 2. Initialize `island_count = 0`.
// 3. The Outer Scanner Loop:
//    - For r in 0..rows:
//      - For c in 0..cols:
//        - If `grid[r][c] == '1'`:
//          - Found a new island! Increment `island_count += 1`.
//          - Unleash DFS to "sink" the entire island (overwrite all connected '1's to '0').
// 4. The DFS Sinking Helper:
//    - Base Case: if `grid[r][c] == '0'`, return immediately.
//    - Mark/Sink: `grid[r][c] = '0'` (in-place mutation!).
//    - Explore 4 directions with `usize` underflow defense:
//      - UP:    `if r > 0 { dfs(&mut grid, r - 1, c); }`
//      - DOWN:  `if r + 1 < rows { dfs(&mut grid, r + 1, c); }`
//      - LEFT:  `if c > 0 { dfs(&mut grid, r, c - 1); }`
//      - RIGHT: `if c + 1 < cols { dfs(&mut grid, r, c + 1); }`
// 5. Return `island_count`.

pub struct Solution;

impl Solution {
    pub fn num_islands(mut grid: Vec<Vec<char>>) -> i32 {
        // grid is given no adjacency graph is required ..

        // grab cell[r][c] to inspect is it 1 if yes Increment as it is discovered new island !!
        // outer nested for loop goes to every new island (if that vertex is 1)
        // if it is call dfs for every connected node (connection it got !!)
        // dfs could mark each cell and all the connected cell from up down left right to 0
        // so we can move to actually new island !! rather to count already discovered island !

        let mut island_counts = 0;

        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                // if the cell is 1 Increment count and pass to dfs to traverse all connected cell's
                if grid[row][col] == '1' {
                    island_counts += 1;
                    // because that was new island discovery pass to dfs !!
                    Self::dfs_nuetralizer(&mut grid, row, col);
                }
            }
        }
        island_counts
    }

    fn dfs_nuetralizer(actual_grid: &mut Vec<Vec<char>>, row: usize, col: usize) {
        // neutralize all of the connected cells of that particular island cell
        // up down left right

        // now before getting ahead to traverse base check for is there is really any connected
        // nodes or not ? by checking bounds only !! then mark that connected node to 0
        //

        if row >= actual_grid.len() || col >= actual_grid[row].len() || actual_grid[row][col] == '0'
        {
            // that current node is not exists the recursion have made its work and marked whole
            // particular direction (may be left up down right ) of that island to 0
            return;
        }
        // mark that cell first as the 0
        actual_grid[row][col] = '0';

        // UP
        if row > 0 {
            Self::dfs_nuetralizer(actual_grid, row - 1, col);
        }
        // DOWN
        Self::dfs_nuetralizer(actual_grid, row + 1, col);
        // left

        if col > 0 {
            Self::dfs_nuetralizer(actual_grid, row, col - 1);
        }
        // RIGHT
        Self::dfs_nuetralizer(actual_grid, row, col + 1);
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

#[derive(Clone)]
struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    grid: Vec<Vec<char>>,
    expected: i32,
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use grid_visualizers::*;
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #200: Number of Islands (Medium / Foundation)",
        &format!(
            "{}\n{}",
            "Verifying Type-2 (Implicit 2D Grid Graph) In-Place DFS Sinking & Component Counting"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 02_lc200_number_of_islands`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases: Vec<BenchmarkCase> = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Single Large Continent with Inlets (4x5)",
            grid: vec![
                vec!['1', '1', '1', '1', '0'],
                vec!['1', '1', '0', '1', '0'],
                vec!['1', '1', '0', '0', '0'],
                vec!['0', '0', '0', '0', '0'],
            ],
            expected: 1,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Archipelago of 3 Disjoint Islands (4x5)",
            grid: vec![
                vec!['1', '1', '0', '0', '0'],
                vec!['1', '1', '0', '0', '0'],
                vec!['0', '0', '1', '0', '0'],
                vec!['0', '0', '0', '1', '1'],
            ],
            expected: 3,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Pure Ocean: Zero Land Cells (3x3)",
            grid: vec![
                vec!['0', '0', '0'],
                vec!['0', '0', '0'],
                vec!['0', '0', '0'],
            ],
            expected: 0,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Solid Land Block: 2x2 Dense Square",
            grid: vec![vec!['1', '1'], vec!['1', '1']],
            expected: 1,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Diagonal Checkerboard (Orthogonal Invariant Test)",
            grid: vec![
                vec!['1', '0', '1'],
                vec!['0', '1', '0'],
                vec!['1', '0', '1'],
            ],
            expected: 5,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Minimal 1x1 Solitary Island",
            grid: vec![vec!['1']],
            expected: 1,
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
            Cell::new("Dimensions")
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

        let input_snapshot = visualize_grid(&tc.grid);
        print_panel(
            &format!("🔍 Input Grid Topology — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let grid_clone = tc.grid.clone();

        let exec_res = run_captured(|| Solution::num_islands(grid_clone));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_islands_invariants(&tc.grid, actual, tc.expected);
                let is_match = actual == tc.expected && inv_res.is_ok();

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed Islands: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        actual.to_string().bold().bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("{}x{}", tc.grid.len(), tc.grid[0].len())),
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
                        "Count connected components of '1's",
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
                        Cell::new(format!("{}x{}", tc.grid.len(), tc.grid[0].len())),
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
                    "Count connected components of '1's",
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
                    Cell::new(format!("{}x{}", tc.grid.len(), tc.grid[0].len())),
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
                "Successfully verified {}/{} test cases in {} µs total.\nAll 2D grid boundaries, in-place sinking mutations, and component invariants validated.",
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
