#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #994 — Rotting Oranges (Medium)
//! Topic / Domain: Topic 07 (Graphs) / Domain 1: Graph Traversal
//!
//! Problem Statement:
//!   You are given an `m x n` grid where each cell can have one of three values:
//!     - `0` representing an empty cell,
//!     - `1` representing a fresh orange, or
//!     - `2` representing a rotten orange.
//!
//!   Every minute, any fresh orange that is 4-directionally adjacent to a rotten
//!   orange becomes rotten.
//!
//!   Return the minimum number of minutes that must elapse until no cell has a
//!   fresh orange. If this is impossible, return `-1`.
//!
//! Algorithmic Invariants:
//!   - Multi-Source Seed Priming: All coordinates containing `2` at $t=0$ are
//!     enqueued into a single FIFO queue simultaneously.
//!   - Fresh Orange Accounting: Pre-count all `1`s at $t=0$. If `fresh == 0`,
//!     return `0` immediately (zero minutes required).
//!   - Wavefront Level Timer: Capture `let wave_size = queue.len();` to freeze
//!     the current minute's active frontier before expanding to the next minute.
//!   - Enqueue-Time Contamination: Mutate `grid[nr][nc] = 2` and decrement `fresh -= 1`
//!     at the exact moment a neighbor is pushed to the queue.
//!   - Reachability Invariant: If the queue empties while `fresh > 0`, return `-1`
//!     because unreachable oranges are trapped behind empty cells.
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - Ring Buffer Queue: Use `std::collections::VecDeque<(usize, usize)>` for
//!     contiguous, cache-friendly $O(1)$ amortized push/pop.
//!   - Enqueue-Time Mutation: "Put the hospital wristband on at the entrance gate."
//!     Marking cells upon push prevents duplicate queue bloat.
//!   - `usize` Underflow Defense: Guard backward movements (`if r > 0`, `if c > 0`)
//!     to prevent debug-mode integer underflow panics.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 03_lc994_rotting_oranges
//! Run via Cargo Test Harness:
//!   cargo test --bin 03_lc994_rotting_oranges -- --nocapture
//! ============================================================================

use std::collections::VecDeque;

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #994 operates directly on 2D vectors: Vec<Vec<i32>>)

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

    pub fn print_panel(title: &str, content: &str, border_color: Color) {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec![
                Cell::new(title)
                    .fg(border_color)
                    .add_attribute(Attribute::Bold),
            ])
            .add_row(vec![Cell::new(content)]);
        println!("{table}");
    }

    pub fn render_diagnostic_diff(
        test_id: &str,
        description: &str,
        operation: &str,
        expected: &str,
        actual: &str,
        input_viz: &str,
        diff_detail: Option<&str>,
        crash: Option<&CrashDiagnostic>,
    ) {
        let title = format!("❌ TEST FAILED: {test_id} — {description}");
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec![
                Cell::new("Diagnostic Field")
                    .fg(Color::Red)
                    .add_attribute(Attribute::Bold),
                Cell::new("Inspection / Comparison Details")
                    .fg(Color::Yellow)
                    .add_attribute(Attribute::Bold),
            ]);

        table.add_row(vec![
            Cell::new("Grid Operation").fg(Color::Cyan),
            Cell::new(operation),
        ]);
        table.add_row(vec![
            Cell::new("Expected Minutes").fg(Color::Green),
            Cell::new(expected).fg(Color::Green),
        ]);
        table.add_row(vec![
            Cell::new("Observed Reality").fg(Color::Red),
            Cell::new(actual).fg(Color::Red),
        ]);
        table.add_row(vec![
            Cell::new("Initial Orange Warehouse").fg(Color::Blue),
            Cell::new(input_viz),
        ]);

        if let Some(detail) = diff_detail {
            table.add_row(vec![
                Cell::new("Mismatch Analysis").fg(Color::Yellow),
                Cell::new(detail),
            ]);
        }

        if let Some(c) = crash {
            table.add_row(vec![
                Cell::new("Crash Location").fg(Color::Red),
                Cell::new(format!("{}:{}:{}", c.file, c.line, c.col)),
            ]);
            table.add_row(vec![
                Cell::new("Panic Reason").fg(Color::Red),
                Cell::new(&c.message),
            ]);
            if !c.source_window.is_empty() {
                table.add_row(vec![
                    Cell::new("Crash Source Window").fg(Color::Yellow),
                    Cell::new(&c.source_window),
                ]);
            }
        }

        println!("\n{table}\n");
    }
}

pub mod grid_visualizers {
    use super::rich_console::print_panel;
    use comfy_table::Color;
    use owo_colors::OwoColorize;

    /// Renders the orange warehouse grid with rich UTF-8 state glyphs and coordinate markers.
    pub fn visualize_orange_grid(grid: &[Vec<i32>]) -> String {
        if grid.is_empty() || grid[0].is_empty() {
            return "  (Empty Grid 0x0)".dimmed().to_string();
        }

        let rows = grid.len();
        let cols = grid[0].len();

        let mut out = String::new();
        out.push_str(&format!(
            "  Grid Dimensions: {} rows × {} cols\n",
            rows.bold().cyan(),
            cols.bold().cyan()
        ));

        // Column header
        out.push_str("        ");
        for c in 0..cols {
            out.push_str(&format!(" {:^7}", format!("c{c}").dimmed()));
        }
        out.push('\n');

        for r in 0..rows {
            out.push_str(&format!("  {:>3}  │", format!("r{r}").dimmed()));
            for c in 0..cols {
                let cell_str = match grid[r][c] {
                    2 => format!("[{}]", "☣ ROTTEN".bold().bright_red()),
                    1 => format!("[{}]", "🍊 FRESH ".bold().bright_yellow()),
                    0 => format!("  {}  ", "· EMPTY".dimmed()),
                    _ => format!("  {}  ", "?".red()),
                };
                out.push_str(&format!(" {cell_str}"));
            }
            out.push('\n');
        }

        out.push_str(&format!(
            "  Legend: {} | {} | {}\n",
            "[☣ ROTTEN]".bold().bright_red(),
            "[🍊 FRESH ]".bold().bright_yellow(),
            "· EMPTY".dimmed()
        ));

        out.trim_end().to_string()
    }

    pub fn display_grid_panel(title: &str, grid: &[Vec<i32>]) {
        let viz = visualize_orange_grid(grid);
        print_panel(title, &viz, Color::Yellow);
    }
}

// ==============================================================================
// 🧠 SECTION 3: LEARNER WORKSPACE (SACRED LAW — IMPLEMENTATION STUB)
// ==============================================================================

// use std::collections::VecDeque;
pub struct Solution;

impl Solution {
    /// Returns the minimum number of minutes until no cell has a fresh orange.
    /// If this is impossible, returns -1.
    ///
    /// # Implementation Invariants to Honor:
    /// 1. Scan the grid once at t = 0 to enqueue all rotten oranges (`2`) and count `fresh`.
    /// 2. If `fresh == 0`, return `0` immediately.
    /// 3. Loop level-by-level using `wave_size = queue.len();` to count minutes elapsed.
    /// 4. 4-directional expansion: guard unsigned bounds `(nr, nc)` before subtracting!
    /// 5. Contaminate immediately upon enqueuing: `grid[nr][nc] = 2; fresh -= 1;`.
    /// 6. Return `elapsed_minutes` if `fresh == 0`, else `-1`.
    pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
        // TODO: Implement Multi-Source BFS Level-Order Wavefront

        // if all oranges could be rotten (return time taken) to make them all rotten but if
        // even after each rotten tried to rot every possible neighbor and still there is any fresh
        // orange ( return -1 )
        //
        // because question didnt dropped us starting source of any orange (where the first rotten
        // orange starts the virus) it means there are quite more than one source so collect all the
        // rotten oranges so they could start make virus spread on same speed with respect to exact
        // same time line !! also collect no of fresh orange so if after every virus radius their is
        // fresh > 0 it means any of the orange could not becomes the rotten and ( return -1 )

        let mut wave_queue: VecDeque<(usize, usize)> = VecDeque::new();
        let mut fresh = 0;
        let mut time_line = 0;

        // scan the sources of virus and all fresh currently present in the grid !!

        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                if grid[row][col] == 1 {
                    fresh += 1;
                } else if grid[row][col] == 2 {
                    // source virus of rotten oranges !!
                    // rotten begins from this point to as wave !! on same time line
                    wave_queue.push_back((row, col));
                }
            }
        }

        // what if we found 0 fresh ?? in scanning ?

        if fresh == 0 {
            return 0;
        }

        // now there we start the wave of those virus spreading from distinguished points !!

        // stop the rotting process and time line when there is exactly the time at fresh becomes 0
        while !wave_queue.is_empty() && fresh > 0 {
            // same wave level rotten oranges !!
            for _ in 0..wave_queue.len() {
                // got one orange out of those oranges.. that rotten from the in the current wave
                let ((row, col)) = wave_queue.pop_front().unwrap();

                // now because that was already rotten orange lets spread virus onto its neighbor
                // If row is 0usize, doing (row - 1) in usize crashes immediately!
                // In isize, (0isize - 1) safely becomes -1 without crashing.
                let r = row as isize;
                let c = col as isize;

                let four_directions: Vec<(isize, isize)> = vec![
                    (r - 1, c), // UP
                    (r + 1, c), // DOWN
                    (r, c - 1), // LEFT
                    (r, c + 1), // RIGHT
                ];

                for (next_row_connect, next_col_connect) in &four_directions {
                    // check for that the spread must be in the grid rather to go invalid out of
                    // bounds and only makes spread viruses to those currently are fresh !!

                    // Flipped Guard Clause for Out-of-Bounds (in isize)
                    // Skip ('continue') if row or col is negative (< 0) OR >= grid size!
                    if *next_row_connect < 0
                        || *next_row_connect >= grid.len() as isize
                        || *next_col_connect < 0
                        || *next_col_connect >= grid[0].len() as isize
                    {
                        continue;
                    }

                    // because Rust vectors (grid[...]) ONLY accept 'usize' indexes!
                    let valid_r = *next_row_connect as usize;
                    let valid_c = *next_col_connect as usize;

                    // Guard Clause for non-fresh cells: if not 1, skip!
                    if grid[valid_r][valid_c] != 1 {
                        continue;
                    }
                    // because now new orange got just rotten up !! add that up in the
                    // wave_queue so next wave could target its neighbor !!
                    // Valid Fresh Orange found! Rot it, decrease fresh, push to queue
                    grid[valid_r][valid_c] = 2;
                    fresh -= 1;
                    wave_queue.push_back((valid_r, valid_c));
                }
            }
            // every wave got 1 time line !!
            time_line += 1;
        }

        if fresh > 0 { -1 } else { time_line }
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

#[derive(Clone)]
struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    grid: Vec<Vec<i32>>,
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
        "🦀 LeetCode #994: Rotting Oranges (Medium / Foundation)",
        &format!(
            "{}\n{}",
            "Verifying Type-2 (Implicit 2D Grid) Multi-Source BFS & Level-by-Level Wave Timer"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 03_lc994_rotting_oranges`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases: Vec<BenchmarkCase> = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Standard Asymmetric Grid with 1 Dead Cell (3x3)",
            grid: vec![vec![2, 1, 1], vec![1, 1, 0], vec![0, 1, 1]],
            expected: 4,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Trapped Fresh Orange: Impossible Component (3x3)",
            grid: vec![vec![2, 1, 1], vec![0, 1, 1], vec![1, 0, 1]],
            expected: -1,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "No Fresh Oranges at Start: Trivial Zero Minutes (1x2)",
            grid: vec![vec![0, 2]],
            expected: 0,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Dual Rotten Seeds Colliding in Center (3x3 Multi-Source)",
            grid: vec![vec![2, 1, 1], vec![1, 1, 1], vec![0, 1, 2]],
            expected: 2,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Solitary Fresh Orange: No Contamination Seed (1x1)",
            grid: vec![vec![1]],
            expected: -1,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Solitary Rotten Orange: Pre-Completed Warehouse (1x1)",
            grid: vec![vec![2]],
            expected: 0,
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Pure Empty Warehouse: Zero Oranges of Any Kind (2x2)",
            grid: vec![vec![0, 0], vec![0, 0]],
            expected: 0,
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

    let total_count = cases.len();
    let mut passed_count = 0;

    for tc in &cases {
        println!("\n▶ Running {} — {}", tc.id.bold().yellow(), tc.description);
        display_grid_panel(
            &format!(
                "🔍 Initial Warehouse State — {} ({})",
                tc.id, tc.description
            ),
            &tc.grid,
        );

        let input_grid_clone = tc.grid.clone();
        let start_time = std::time::Instant::now();

        println!("  ┌── Learner Debug Stream (println! / dbg!) ──────────────────");
        let result = run_captured(|| Solution::oranges_rotting(input_grid_clone));
        let elapsed = start_time.elapsed();
        let elapsed_us = elapsed.as_micros();
        println!("  └────────────────────────────────────────────────────────────");

        let input_snapshot = visualize_orange_grid(&tc.grid);

        match result {
            Ok(observed) => {
                if observed == tc.expected {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed Minutes: {} ({} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id,
                        observed.bold().bright_green(),
                        elapsed_us
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("{}x{}", tc.grid.len(), tc.grid[0].len())),
                        Cell::new(format!("CORRECT ({observed})")).fg(Color::Green),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("PASSED")
                            .fg(Color::Green)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                } else {
                    println!(
                        "  {} {} — Expected {}, but observed {}",
                        "✖ FAILED:".bold().bright_red(),
                        tc.id,
                        tc.expected.bold().bright_yellow(),
                        observed.bold().bright_red()
                    );
                    let diff_msg = format!(
                        "Mismatch: Expected {} minutes until full rotting, but observed {}",
                        tc.expected, observed
                    );
                    render_diagnostic_diff(
                        tc.id,
                        tc.description,
                        "Multi-source BFS Level-Order Wavefront",
                        &tc.expected.to_string(),
                        &observed.to_string(),
                        &input_snapshot,
                        Some(&diff_msg),
                        None,
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(format!("{}x{}", tc.grid.len(), tc.grid[0].len())),
                        Cell::new(format!("Observed {observed} != Exp {}", tc.expected))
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
                println!(
                    "  {} {} — PANIC: {}",
                    "✖ CRASHED:".bold().bright_red(),
                    tc.id,
                    crash.message.bold().bright_red()
                );
                render_diagnostic_diff(
                    tc.id,
                    tc.description,
                    "Multi-source BFS Level-Order Wavefront",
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
                "Successfully verified {}/{} test cases in {} µs total.\nAll multi-source BFS waves, edge cases, and unreachable oranges correctly validated.",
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
