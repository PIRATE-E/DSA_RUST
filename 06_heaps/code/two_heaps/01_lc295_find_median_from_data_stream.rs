//! ==============================================================================
//! 🦀 LeetCode #295: Find Median from Data Stream (Hard / Domain 3 Boss)
//! ==============================================================================
//!
//! PROBLEM STATEMENT:
//! The median is the middle value in an ordered integer list. If the size of the
//! list is even, there is no middle value, and the median is the mean of the two
//! middle values.
//!
//! Implement the `MedianFinder` class:
//! - `MedianFinder::new()` initializes the `MedianFinder` object.
//! - `void add_num(int num)` adds the integer `num` from the data stream to the data structure.
//! - `double find_median()` returns the median of all elements so far. Answers within
//!   10^-5 of the actual answer will be accepted.
//!
//! CONSTRAINTS:
//! - `-10^5 <= num <= 10^5`
//! - There will be at least one element in the data structure before calling `find_median`.
//! - At most `5 * 10^4` calls will be made to `add_num` and `find_median`.
//!
//! TARGET TIME & SPACE COMPLEXITIES:
//! - `add_num`: $\mathcal{O}(\log N)$ per insertion.
//! - `find_median`: $\mathcal{O}(1)$ direct root inspection.
//! - Space: $\mathcal{O}(N)$ total auxiliary memory holding stream elements across two heaps.
//!
//! ALGORITHMIC INVARIANTS (THE TWO HEAPS EQUILIBRIUM):
//! 1. ORDER INVARIANT: $\max(\text{small\_max}) \le \min(\text{large\_min})$.
//!    Every element in the lower half is smaller than or equal to every element in the upper half.
//! 2. SIZE BALANCE INVARIANT: $0 \le |\text{small\_max}| - |\text{large\_min}| \le 1$.
//!    `left_max` holds either the exact same number of elements as `right_min` (even $N$),
//!    or exactly one more element than `right_min` (odd $N$).
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - WHAT: `left_max: BinaryHeap<i32>` vs. `right_min: BinaryHeap<Reverse<i32>>`
//!   WHY: Rust's `BinaryHeap` is a Max-Heap by default. Wrapping right-half elements in
//!        `std::cmp::Reverse` gives a zero-cost Min-Heap with $O(1)$ root access via `.peek().unwrap().0`.
//! - WHAT: The Unconditional 2-Step Push Cascade:
//!   `left_max.push(num)` ──► `right_min.push(Reverse(left_max.pop().unwrap()))` ──►
//!   if `right_min.len() > left_max.len()`: `left_max.push(right_min.pop().unwrap().0)`
//!   WHY: Completely eliminates messy nested `if-else` branching on whether `num` belongs
//!        to the left or right, automatically maintaining both Order and Size Balance invariants.
//! - WHAT: Division by `2.0` (f64)
//!   WHY: When $N$ is even, `(a as f64 + b as f64) / 2.0` avoids integer truncation.
//!
//! RUN INTERACTIVE RICH BENCHMARK:
//!   cargo run --bin 09_lc295_find_median_from_data_stream
//! ==============================================================================

use std::cmp::Reverse;
use std::collections::BinaryHeap;

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================

// LeetCode #295 is an object-oriented state-machine design problem.
// The primary data structure is `MedianFinder`, defined and implemented in Section 3.

// ==============================================================================
// 🛑 SECTION 2: RICH TUI DIAGNOSTICS, VISUALIZERS & INVARIANT VALIDATORS
// ==============================================================================

pub mod rich_console {
    use super::*;
    use comfy_table::{
        Attribute, Cell, Color, ContentArrangement, Table, modifiers::UTF8_ROUND_CORNERS,
        presets::UTF8_FULL,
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
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec![
                Cell::new(title)
                    .add_attribute(Attribute::Bold)
                    .fg(border_color),
            ]);
        table.add_row(vec![Cell::new(body)]);
        println!("{table}");
    }

    /// Visualizes the internal state of Two Heaps meeting at the center line.
    pub fn visualize_two_heaps(
        left_max: &BinaryHeap<i32>,
        right_min: &BinaryHeap<Reverse<i32>>,
    ) -> String {
        let small_root = left_max
            .peek()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "∅".to_string());
        let large_root = right_min
            .peek()
            .map(|r| r.0.to_string())
            .unwrap_or_else(|| "∅".to_string());

        let small_len = left_max.len();
        let large_len = right_min.len();
        let diff = (small_len as isize) - (large_len as isize);

        let balance_status = if (0..=1).contains(&diff) {
            format!("{diff} (BALANCED: |L| - |R| ∈ {{0, 1}})")
                .bold()
                .bright_green()
                .to_string()
        } else {
            format!("{diff} (VIOLATION: Equilibrium broken!)")
                .bold()
                .bright_red()
                .to_string()
        };

        format!(
            "  ┌── Lower Half: Max-Heap (left_max) ──┐      ┌── Upper Half: Min-Heap (right_min) ──┐\n\
             │ Size: {:<30} │      │ Size: {:<30} │\n\
             │ Root: max(L) = {:<21} │ ◄──► │ Root: min(R) = {:<21} │\n\
             └──────────────────────────────────────┘      └──────────────────────────────────────┘\n\
               Hourglass Balance Delta: {balance_status}",
            small_len,
            large_len,
            small_root.bold().bright_yellow(),
            large_root.bold().bright_cyan(),
        )
    }

    /// Validates both the Order Invariant and Size Balance Invariant of `MedianFinder`.
    pub fn validate_invariants(
        left_max: &BinaryHeap<i32>,
        right_min: &BinaryHeap<Reverse<i32>>,
    ) -> Result<(), String> {
        let small_len = left_max.len();
        let large_len = right_min.len();

        // 1. Size Invariant: 0 <= |left_max| - |right_min| <= 1
        let diff = (small_len as isize) - (large_len as isize);
        if !(0..=1).contains(&diff) {
            return Err(format!(
                "Size Invariant Violated: |left_max| = {small_len}, |right_min| = {large_len}. \
                 Delta = {diff}. Required: |left_max| - |right_min| must be 0 or 1!"
            ));
        }

        // 2. Order Invariant: max(left_max) <= min(right_min)
        if let (Some(&s_max), Some(&Reverse(l_min))) = (left_max.peek(), right_min.peek()) {
            if s_max > l_min {
                return Err(format!(
                    "Order Invariant Violated: max(left_max) [{s_max}] > min(right_min) [{l_min}]. \
                     Left partition cannot contain values strictly greater than right partition!"
                ));
            }
        }

        Ok(())
    }

    /// Renders a diagnostic card comparing expected vs actual reality with source code snippets.
    pub fn render_failure_diagnostic(
        tc_id: &str,
        desc: &str,
        operation_trace: &str,
        expected: &str,
        actual: &str,
        err_msg: &str,
        source_window: &str,
    ) {
        let diff = TextDiff::from_lines(expected, actual);
        let mut diff_view = String::new();
        for change in diff.iter_all_changes() {
            let (tag, color_fn): (&str, fn(String) -> String) = match change.tag() {
                ChangeTag::Delete => ("-", |s: String| s.bright_red().to_string()),
                ChangeTag::Insert => ("+", |s: String| s.bright_green().to_string()),
                ChangeTag::Equal => (" ", |s: String| s.dimmed().to_string()),
            };
            diff_view.push_str(&color_fn(format!("{tag} {}", change.value())));
        }

        let body = format!(
            "{}\n{}\n\n{}\n{}\n\n{}\n{}\n\n{}\n{}\n\n{}\n{}",
            "📌 Failure Explanation:".bold().bright_yellow(),
            err_msg.bright_white(),
            "📋 Operations Log (Sequence of add_num & find_median):"
                .bold()
                .bright_cyan(),
            operation_trace.dimmed(),
            "🎯 Expected vs Observed Diff:".bold().bright_magenta(),
            diff_view.trim_end(),
            "🔍 Raw Target Values:".bold().bright_blue(),
            format!("  Expected: {expected}\n  Observed: {actual}").dimmed(),
            "💥 Crash Source Code Window:".bold().bright_red(),
            if source_window.is_empty() {
                "  (No panic crash window available)".dimmed().to_string()
            } else {
                source_window.to_string()
            }
        );

        print_panel(
            &format!("❌ TEST FAILED: {tc_id} — {desc}"),
            &body,
            Color::Red,
        );
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (SACRED ZONE — IMPLEMENT YOUR SOLUTION HERE)
// ==============================================================================
//
// 💡 THE HOURGLASS TWO-HEAPS ARCHITECTURE:
//
// Maintain two balanced priority queues meeting at the center:
// - `left_max: BinaryHeap<i32>`
//   Stores the lower half of all numbers (Max-Heap default).
//   Root holds the largest number among the smaller half: max(L).
//
// - `right_min: BinaryHeap<Reverse<i32>>`
//   Stores the upper half of all numbers (Min-Heap via Reverse).
//   Root holds the smallest number among the larger half: min(R).
//
// 💡 THE UNCONDITIONAL 2-STEP INSERTION CASCADE:
// To insert `num` without complex if/else branches:
//   Step 1: Filter through left to right:
//           left_max.push(num);
//           right_min.push(Reverse(left_max.pop().unwrap()));
//
//   Step 2: Balance sizes if right became larger than left:
//           if right_min.len() > left_max.len() {
//               left_max.push(right_min.pop().unwrap().0);
//           }
//
// 💡 MEDIAN EXTRACTION IN O(1):
//   - If odd total elements (`left_max.len() > right_min.len()`):
//     Median is simply `*left_max.peek().unwrap() as f64`.
//   - If even total elements (`left_max.len() == right_min.len()`):
//     Median is `(*left_max.peek().unwrap() as f64 + right_min.peek().unwrap().0 as f64) / 2.0`.
//

#[derive(Debug, Default)]
pub struct MedianFinder {
    pub left_max: BinaryHeap<i32>,
    pub right_min: BinaryHeap<Reverse<i32>>,
}

impl MedianFinder {
    // WHAT: Initializes an empty MedianFinder state machine.
    // WHY: Preallocating or preparing two empty heaps ready for streaming data.
    pub fn new() -> Self {
        Self {
            left_max: BinaryHeap::new(),
            right_min: BinaryHeap::new(),
        }
    }

    // WHAT: Inserts a number into the data stream in O(log N) time.
    // WHY: Preserves both Order Invariant and Size Balance Invariant across both heaps.
    pub fn add_num(&mut self, _num: i32) {
        // to add number we have to account
        // NOTE: the rule
        // len(left) - len(right) <= 1 (in the case of even)
        // so to add number add in the left !! then un conditionally pop the left
        // and add that popped element to right !!
        // and if now len(right) > len(left) pop right and push into left
        // to maintain that above rule invariant

        self.left_max.push(_num);
        let _max_in_left = Reverse(self.left_max.pop().unwrap());
        self.right_min.push(_max_in_left);

        if self.right_min.len() > self.left_max.len() {
            let _min_in_right = self.right_min.pop().unwrap().0;
            self.left_max.push(_min_in_right);
        }
    }

    // WHAT: Computes and returns the median in O(1) time.
    // WHY: The two middle candidates sit directly at `left_max.peek()` and `right_min.peek()`.
    pub fn find_median(&self) -> f64 {
        // to return median we have to account
        // NOTE: the rule
        // if the len(left) + len(right) = N = odd => return left[0]
        // else if N = even => return left[0] + right[0] / 2 (avg of the tops between left and right)
        //

        let total_len = self.left_max.len() + self.right_min.len();
        if total_len % 2 != 0 {
            // odd
            return *self.left_max.peek().unwrap() as f64;
        } else {
            // even
            return ((self.left_max.peek().unwrap() + self.right_min.peek().unwrap().0) as f64)
                / 2.0;
        }
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

#[derive(Debug, Clone)]
enum StreamOp {
    Add(i32),
    FindMedian(f64),
}

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    operations: Vec<StreamOp>,
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use owo_colors::OwoColorize;
    use rich_console::*;
    use std::time::Instant;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #295: Find Median from Data Stream (Hard / Domain 3 Boss)",
        "Verifying Two Heaps Hourglass Equilibrium, Unconditional Cascade Push & O(1) Median Extraction\n\
         Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 09_lc295_find_median_from_data_stream`)",
        Color::Cyan,
    );

    let test_cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Standard LeetCode Example 1 (1 -> 2 -> median -> 3 -> median)",
            operations: vec![
                StreamOp::Add(1),
                StreamOp::Add(2),
                StreamOp::FindMedian(1.5),
                StreamOp::Add(3),
                StreamOp::FindMedian(2.0),
            ],
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Strictly Decreasing Stream (5 -> 4 -> 3 -> 2 -> 1)",
            operations: vec![
                StreamOp::Add(5),
                StreamOp::Add(4),
                StreamOp::FindMedian(4.5),
                StreamOp::Add(3),
                StreamOp::FindMedian(4.0),
                StreamOp::Add(2),
                StreamOp::FindMedian(3.5),
                StreamOp::Add(1),
                StreamOp::FindMedian(3.0),
            ],
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Negative Numbers & Zero Crossing (-1 -> -2 -> -3 -> -4 -> -5)",
            operations: vec![
                StreamOp::Add(-1),
                StreamOp::FindMedian(-1.0),
                StreamOp::Add(-2),
                StreamOp::FindMedian(-1.5),
                StreamOp::Add(-3),
                StreamOp::FindMedian(-2.0),
                StreamOp::Add(-4),
                StreamOp::FindMedian(-2.5),
                StreamOp::Add(-5),
                StreamOp::FindMedian(-3.0),
            ],
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Duplicate Values Clustered at Center (6, 10, 2, 6, 5, 0, 6, 3, 1, 0, 0)",
            operations: vec![
                StreamOp::Add(6),
                StreamOp::Add(10),
                StreamOp::Add(2),
                StreamOp::Add(6),
                StreamOp::Add(5),
                StreamOp::Add(0),
                StreamOp::Add(6),
                StreamOp::Add(3),
                StreamOp::Add(1),
                StreamOp::Add(0),
                StreamOp::Add(0),
                StreamOp::FindMedian(3.0),
            ],
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Single Element Stream Base Case (K = 1)",
            operations: vec![StreamOp::Add(42), StreamOp::FindMedian(42.0)],
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Alternating Extremes Testing Dynamic Balance (100, 1, 99, 2, 98, 3, 97, 4)",
            operations: vec![
                StreamOp::Add(100),
                StreamOp::Add(1),
                StreamOp::FindMedian(50.5),
                StreamOp::Add(99),
                StreamOp::Add(2),
                StreamOp::FindMedian(50.5),
                StreamOp::Add(98),
                StreamOp::Add(3),
                StreamOp::FindMedian(50.5),
                StreamOp::Add(97),
                StreamOp::Add(4),
                StreamOp::FindMedian(50.5),
            ],
        },
    ];

    let mut summary_rows = Vec::new();
    let mut total_passed = 0;
    let total_cases = test_cases.len();

    for tc in &test_cases {
        println!(
            "\n▶ Running {} — {}",
            tc.id.bold().bright_cyan(),
            tc.description
        );

        let mut ops_trace = String::new();
        for op in &tc.operations {
            match op {
                StreamOp::Add(n) => ops_trace.push_str(&format!("add_num({n})  ")),
                StreamOp::FindMedian(exp) => {
                    ops_trace.push_str(&format!("find_median() [exp: {exp}]  "))
                }
            }
        }

        let start_time = Instant::now();
        let run_result = run_captured(|| {
            let mut finder = MedianFinder::new();
            for op in &tc.operations {
                match op {
                    StreamOp::Add(n) => {
                        finder.add_num(*n);
                        // Invariant check on live state after every addition
                        if let Err(e) = validate_invariants(&finder.left_max, &finder.right_min) {
                            panic!("{e}");
                        }
                    }
                    StreamOp::FindMedian(expected_val) => {
                        let actual_val = finder.find_median();
                        let diff = (actual_val - expected_val).abs();
                        if diff > 1e-5 {
                            panic!(
                                "Incorrect median returned: expected {expected_val:.5}, got {actual_val:.5} (delta = {diff:.5})"
                            );
                        }
                    }
                }
            }
            finder
        });
        let elapsed = start_time.elapsed();

        match run_result {
            Ok(finder) => {
                let heap_viz = visualize_two_heaps(&finder.left_max, &finder.right_min);
                print_panel(
                    &format!(
                        "🔍 Two Heaps Invariant State — {} ({})",
                        tc.id, tc.description
                    ),
                    &heap_viz,
                    Color::Green,
                );

                println!(
                    "  {} {}: {} ({:.0?})",
                    "✔".bold().bright_green(),
                    "PASSED".bold().bright_green(),
                    tc.id,
                    elapsed
                );
                total_passed += 1;
                summary_rows.push((
                    tc.id,
                    tc.description,
                    format!("{} ops", tc.operations.len()),
                    "CORRECT".bright_green().to_string(),
                    format!("{:.0?}", elapsed),
                    "PASSED".bold().bright_green().to_string(),
                ));
            }
            Err(diag) => {
                render_failure_diagnostic(
                    tc.id,
                    tc.description,
                    &ops_trace,
                    "All Invariants Satisfied & Medians Accurate within 1e-5",
                    &diag.message,
                    &diag.message,
                    &diag.source_window,
                );

                summary_rows.push((
                    tc.id,
                    tc.description,
                    format!("{} ops", tc.operations.len()),
                    "FAIL".bright_red().to_string(),
                    format!("{:.0?}", elapsed),
                    "FAILED".bold().bright_red().to_string(),
                ));
            }
        }
    }

    // Final summary table
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Test ID")
                .add_attribute(Attribute::Bold)
                .fg(Color::Cyan),
            Cell::new("Description")
                .add_attribute(Attribute::Bold)
                .fg(Color::Cyan),
            Cell::new("Operations")
                .add_attribute(Attribute::Bold)
                .fg(Color::Cyan),
            Cell::new("Result")
                .add_attribute(Attribute::Bold)
                .fg(Color::Cyan),
            Cell::new("Duration")
                .add_attribute(Attribute::Bold)
                .fg(Color::Cyan),
            Cell::new("Status")
                .add_attribute(Attribute::Bold)
                .fg(Color::Cyan),
        ]);

    for (id, desc, ops, res, dur, status) in summary_rows {
        table.add_row(vec![
            Cell::new(id),
            Cell::new(desc),
            Cell::new(ops),
            Cell::new(res),
            Cell::new(dur).set_alignment(CellAlignment::Right),
            Cell::new(status),
        ]);
    }

    println!("\n{table}");

    if total_passed == total_cases {
        print_panel(
            "🏆 Execution Status — All Invariants Verified",
            &format!(
                "🎉 ALL {total_cases}/{total_cases} BENCHMARK TEST CASES PASSED SUCCESSFULLY!"
            ),
            Color::Green,
        );
        true
    } else {
        print_panel(
            "⚠️ Execution Status — Action Required",
            &format!(
                "{total_passed}/{total_cases} Tests Passed — Review the Red Diagnostic Panels Above.\n\
                 Check Order Invariant (max(L) <= min(R)) and Size Invariant (|L| - |R| in {{0, 1}})."
            ),
            Color::Yellow,
        );
        false
    }
}

// ==============================================================================
// 🏁 SECTION 5: TUI ENTRY POINT
// ==============================================================================

fn main() -> std::process::ExitCode {
    if run_benchmark_tests() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
