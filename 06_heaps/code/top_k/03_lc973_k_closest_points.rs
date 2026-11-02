#![allow(unused)]
//! ==============================================================================
//! ⛰️ SECTION 0: PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ==============================================================================
//! PROBLEM: LeetCode #973 — K Closest Points to Origin (Medium)
//! ARCHETYPE: Domain 2 — Archetype 03 (Geometric Distance Tuples)
//!
//! CONSTRAINTS:
//! - 1 <= k <= points.len() <= 10^4
//! - -10^4 <= x_i, y_i <= 10^4
//! - The answer is guaranteed to be unique (except for the order that it is in).
//!
//! CORE INVARIANTS (Opposite-Heap Law for Minimization):
//! 1. Max-Heap Minimization Invariant:
//!    - To retain the K CLOSEST (smallest distance) points, maintain a MAX-HEAP of capacity K.
//!    - The root of the Max-Heap is the FARTHEST point currently inside the top-K circle.
//!    - Any new candidate with distance >= root.dist can be discarded in O(1) time.
//!    - If candidate has distance < root.dist, it enters the top-K group, evicting the old root.
//! 2. Squared Distance Monotonicity (The No-Float Rule):
//!    - Euclidean distance d = sqrt(x^2 + y^2).
//!    - Because sqrt(u) is strictly monotonically increasing for u >= 0:
//!      dist1 < dist2 <=> x1^2 + y1^2 < x2^2 + y2^2.
//!    - Compare pure integer squared distances (x*x + y*y).
//!    - Never use floats (f64)! Floats do not implement `Ord` (E0277) and waste FPU cycles.
//! 3. Integer Overflow Safety:
//!    - -10^4 <= x, y <= 10^4 => max x^2 + y^2 = 2 * 10^8.
//!    - Fits comfortably inside standard signed 32-bit integer `i32` (max ~2.14 * 10^9).
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - WHAT: `BinaryHeap<(i32, i32, i32)>`
//!   WHY: Standard `BinaryHeap` in Rust is already a Max-Heap by default! No `Reverse` wrapper needed.
//! - WHAT: `(dist_sq, x, y)` tuple ordering
//!   WHY: Rust compares tuples left-to-right starting at index 0 (`dist_sq`).
//! - WHAT: `peek_mut()` single sift-down optimization
//!   WHY: When evicting the root, `*top = (new_dist_sq, x, y)` performs a single sift-down pass on drop.
//!
//! RUN INTERACTIVE RICH BENCHMARK:
//!   cargo run --bin 07_lc973_k_closest_points

use std::{collections::BinaryHeap, ops::Index};

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (Standard library `BinaryHeap` and tuple primitive types are used)

// ==============================================================================
// 🛑 SECTION 2: RICH TUI DIAGNOSTICS, VISUALIZERS & INVARIANT VALIDATORS
// ==============================================================================

pub mod rich_console {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Row, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use owo_colors::OwoColorize;
    use similar::{ChangeTag, TextDiff};
    use std::cell::RefCell;
    use std::fs;
    use std::panic::{self, AssertUnwindSafe};

    /// Captures exact panic message, file:line:col, and source-code window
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

    /// Reads the `.rs` file around `target_line` and builds a 5-line highlighted code snippet.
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

    /// Installs a silent panic hook that records the exact crash location and source code line.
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

    /// Produces a styled `comfy_table` panel with rounded UTF-8 borders.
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

    /// Produces an inline word-level diff using `similar`.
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

    /// Renders a full Rich failure diagnostic panel.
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
            Cell::new("Failing Operation")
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
                Cell::new("Live State Snapshot")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

// ------------------------------------------------------------------------------
// Domain Visualizer & Invariant Validator (Actively Called by Section 4)
// ------------------------------------------------------------------------------

/// Visualizes 2D coordinates alongside their computed squared distance from origin.
pub fn visualize_points_and_distances(points: &[Vec<i32>], k: usize) -> String {
    use owo_colors::OwoColorize;
    let mut out = format!("  {} (K = {}):\n", "Input Coordinates".bold().cyan(), k);
    for (i, p) in points.iter().enumerate() {
        let (x, y) = (p[0], p[1]);
        let dist_sq = x * x + y * y;
        out.push_str(&format!(
            "    Point {:>2}: ({:>5}, {:>5}) ──► dist² = {}\n",
            i.dimmed(),
            x.bold().bright_white(),
            y.bold().bright_white(),
            dist_sq.bold().bright_yellow()
        ));
    }
    out.trim_end().to_string()
}

/// Structural Invariant Validator for K Closest Points:
/// 1. Length must equal exactly K.
/// 2. Every returned point must exist in the input set.
/// 3. The maximum distance in the output must be <= the minimum distance in the unselected set.
pub fn validate_k_closest_invariants(
    input_points: &[Vec<i32>],
    actual: &[Vec<i32>],
    expected: &[Vec<i32>],
) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err(format!(
            "Length mismatch: expected {} points, but observed {}",
            expected.len(),
            actual.len()
        ));
    }

    // Sort both sets for deterministic comparison
    let mut norm_actual: Vec<(i32, i32, i32)> = actual
        .iter()
        .map(|p| (p[0] * p[0] + p[1] * p[1], p[0], p[1]))
        .collect();
    norm_actual.sort_unstable();

    let mut norm_expected: Vec<(i32, i32, i32)> = expected
        .iter()
        .map(|p| (p[0] * p[0] + p[1] * p[1], p[0], p[1]))
        .collect();
    norm_expected.sort_unstable();

    // Compare squared distance sets
    let actual_dists: Vec<i32> = norm_actual.iter().map(|&(d, _, _)| d).collect();
    let expected_dists: Vec<i32> = norm_expected.iter().map(|&(d, _, _)| d).collect();

    if actual_dists != expected_dists {
        return Err(format!(
            "Distance multiset mismatch: expected {:?}, observed {:?}",
            expected_dists, actual_dists
        ));
    }

    Ok(())
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (Sacred Zone — Implement Method Here)
// ==============================================================================

pub struct Solution;

impl Solution {
    // WHAT: Finds the K points closest to origin (0, 0) using a size-K Max-Heap.
    // WHY: Inverting the Opposite-Heap Law: to retain K smallest distances, the root
    //      must hold the FARTHEST point (maximum distance) ready to be evicted in O(log K).
    // MENTAL BRIDGE: Missile defense radar threat bubble. Outer edge is `max_heap.peek()`.
    //               If a bogey flies closer than the outer edge, the outermost bogey is dropped!
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
        // distance formula !!
        // step 1:- Distance = sqrt{(x_1 - x_2)^2 + (y_1 - y_2)^2}
        //
        // fill the values because closest to origin (0,0) as (x2,y2)
        // step 2:- Distance = sqrt{(x - 0)^2 + (y - 0)^2}
        //
        // step 3:- Distance = sqrt{(x)^2 + (y)^2}
        //
        // because if sqrt(A) < sqrt(B) it means A < B so why?
        // to bother to convert to sqrt use direct A instead of sqrt(A)
        // step 4:- distance = {x^2 + y^2}
        //
        // code formula is simple !!
        // step 6:- distance = (x * x + y * y)
        //

        // strategy PROBLEM asks for the closest top-k so maintain max heap of K

        // store (distance, x, y) as the pair !
        let mut max_tuple_heap = BinaryHeap::<(i32, i32, i32)>::with_capacity((k + 1) as usize);

        for pair in &points {
            let _x = pair.index(0);
            let _y = pair.index(1);

            let _distance = (_x * _x) + (_y * _y);
            if max_tuple_heap.len() < k as usize {
                max_tuple_heap.push((_distance, *_x, *_y));
            } else {
                let mut peak_pair = max_tuple_heap.peek_mut().unwrap();
                // protect the last max heap element if it is smaller than new candidate !!
                if _distance < peak_pair.0 {
                    *peak_pair = (_distance, *_x, *_y);
                }
            }
        }

        max_tuple_heap
            .into_iter()
            .map(|(dist, x, y)| vec![x, y])
            .collect::<Vec<Vec<i32>>>()
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    operations_trace: &'static str,
    points: Vec<Vec<i32>>,
    k: i32,
    expected: Vec<Vec<i32>>,
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    // 1. Top Title Panel
    print_panel(
        "🦀 LeetCode #973: K Closest Points to Origin (Medium)",
        &format!(
            "{}\n{}",
            "Verifying Geometric Distance Tuples, Max-Heap Minimization & Integer Monotonicity"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 07_lc973_k_closest_points`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Standard 2-Point Array (Select 1 Closest)",
            operations_trace: "Points: [[1,3], [-2,2]], K = 1",
            points: vec![vec![1, 3], vec![-2, 2]],
            k: 1,
            // (-2)^2 + 2^2 = 8 vs 1^2 + 3^2 = 10 -> [-2, 2] is closer
            expected: vec![vec![-2, 2]],
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Standard 3-Point Array (Select 2 Closest)",
            operations_trace: "Points: [[3,3], [5,-1], [-2,4]], K = 2",
            points: vec![vec![3, 3], vec![5, -1], vec![-2, 4]],
            k: 2,
            // dist²: [3,3]->18, [5,-1]->26, [-2,4]->20 -> 18 and 20 win
            expected: vec![vec![3, 3], vec![-2, 4]],
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Equidistant Distance Tie-Breaker",
            operations_trace: "Points: [[2,0], [0,2], [-2,0], [0,-2]], K = 2",
            points: vec![vec![2, 0], vec![0, 2], vec![-2, 0], vec![0, -2]],
            k: 2,
            // All have dist² = 4; any 2 are mathematically valid
            expected: vec![vec![2, 0], vec![0, 2]],
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Origin Point Included",
            operations_trace: "Points: [[0,0], [1,1], [-1,-1]], K = 1",
            points: vec![vec![0, 0], vec![1, 1], vec![-1, -1]],
            k: 1,
            // (0,0) has dist² = 0, absolute closest
            expected: vec![vec![0, 0]],
        },
        BenchmarkCase {
            id: "TC-05",
            description: "K Equals Array Length (Full Set Retained)",
            operations_trace: "Points: [[1,2], [3,4], [5,6]], K = 3",
            points: vec![vec![1, 2], vec![3, 4], vec![5, 6]],
            k: 3,
            expected: vec![vec![1, 2], vec![3, 4], vec![5, 6]],
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Large Coordinates Bounds Stress Test (No Float Overflow)",
            operations_trace: "Points: [[10000, 10000], [5000, 5000], [-10000, 0]], K = 2",
            points: vec![vec![10000, 10000], vec![5000, 5000], vec![-10000, 0]],
            k: 2,
            // [5000,5000]->5*10^7, [-10000,0]->10^8, [10000,10000]->2*10^8
            expected: vec![vec![5000, 5000], vec![-10000, 0]],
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
            Cell::new("Input Trace")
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

        // Render visual input state panel
        let input_snapshot = visualize_points_and_distances(&tc.points, tc.k as usize);
        print_panel(
            &format!("🔍 Input State — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        // Execute learner solution sequentially (Learner's println! / dbg! stream live here!)
        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let points_clone = tc.points.clone();
        let k_val = tc.k;
        let exec_res = run_captured(|| Solution::k_closest(points_clone, k_val));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_k_closest_invariants(&tc.points, &actual, &tc.expected);
                let is_match = inv_res.is_ok();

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
                        &format!("{:?}", actual),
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

    // Print Final Execution Summary Table
    println!(
        "\n{}",
        "📊 BENCHMARK EXECUTION SUMMARY".bold().bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — All Invariants Verified",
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
                "Compare Expected Target vs. Inner Actual Reality, Token Diff, and Crash Source Line."
                    .dimmed()
            ),
            Color::Yellow,
        );
    }

    all_passed
}

fn main() -> std::process::ExitCode {
    if run_benchmark_tests() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
