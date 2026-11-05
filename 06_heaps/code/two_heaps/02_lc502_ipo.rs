#![allow(unused)]
//! ==============================================================================
//! 🦀 LeetCode #502: IPO (Hard / Domain 3 Archetype 02)
//! ==============================================================================
//!
//! PROBLEM STATEMENT:
//! Suppose LeetCode will start its IPO soon. In order to sell a good price of its
//! shares to Venture Capital, LeetCode would like to work on some projects to
//! increase its capital before the IPO. Since it has limited resources, it can
//! only finish at most `k` distinct projects before the IPO.
//!
//! Help LeetCode design the best way to maximize its total capital after finishing
//! at most `k` distinct projects.
//!
//! You are given `n` projects where the `i`-th project has a pure profit `profits[i]`
//! and a minimum capital of `capital[i]` needed to start it.
//!
//! Initially, you have `w` capital. When you finish a project, you will obtain its
//! pure profit and the profit will be added to your total capital.
//!
//! Pick a list of at most `k` distinct projects from given projects to maximize
//! your final capital, and return the final maximized capital.
//!
//! CONSTRAINTS:
//! - `1 <= k <= 10^5`
//! - `0 <= w <= 10^9`
//! - `n == profits.length == capital.length`
//! - `1 <= n <= 10^5`
//! - `0 <= profits[i] <= 10^4`
//! - `0 <= capital[i] <= 10^9`
//!
//! TARGET TIME & SPACE COMPLEXITIES:
//! - Time: $\mathcal{O}(N \log N + K \log N)$ where $N$ is total projects count.
//!         Sorting/Heapifying $N$ projects takes $\mathcal{O}(N \log N)$, and picking
//!         at most $K$ projects takes $\mathcal{O}(K \log N)$.
//! - Space: $\mathcal{O}(N)$ auxiliary memory holding projects across heaps or sorted arrays.
//!
//! ALGORITHMIC INVARIANTS (THE DUAL-CONSTRAINT LOCK/UNLOCK):
//! 1. MONOTONIC CAPITAL GROWTH: Capital $W$ only increases ($W_{new} \ge W_{old}$);
//!    an affordable project ($capital[i] \le W$) NEVER becomes locked again.
//! 2. DUAL-HEAP / METRIC SPLIT:
//!    - Locked Pool: Min-Heap of `(capital, profit)` (or sorted vector by capital).
//!      Exposes the cheapest locked project at the root in $O(1)$.
//!    - Unlocked Action Pool: Max-Heap of `profit`.
//!      Exposes the most lucrative affordable project in $O(1)$.
//! 3. UNIDIRECTIONAL CASCADE: Elements flow in ONE direction only:
//!    `Locked ──► Unlocked ──► Greedy Execution`.
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - WHAT: `Vec<(i32, i32)>` with `.sort_unstable_by_key(|&(c, _)| c)` vs. `BinaryHeap<Reverse<(i32, i32)>>`
//!   WHY: In Rust, sorting a contiguous `Vec` once in-place with `.sort_unstable_by_key()`
//!        has better L1/L2 cache locality and lower constant factor overhead than a Min-Heap,
//!        then using an index pointer `idx` to sweep into a `BinaryHeap<i32>` (Max-Heap by profit).
//!        Both approaches are valid dual-constraint patterns!
//! - WHAT: Early Exit Break Condition: `if max_profit_heap.is_empty() { break; }`
//!   WHY: If no remaining projects are affordable with current capital $W$, you cannot
//!        complete further projects; stop immediately to avoid infinite loops or panics.
//!
//! RUN INTERACTIVE RICH BENCHMARK:
//!   cargo run --bin 10_lc502_ipo
//! ==============================================================================

use std::cmp::Reverse;
use std::collections::BinaryHeap;

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================

/// Represents a single investment project with capital requirement and expected profit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Project {
    pub capital: i32,
    pub profit: i32,
}

impl Project {
    pub fn new(capital: i32, profit: i32) -> Self {
        Self { capital, profit }
    }
}

// Inverted Ord for a Min-Heap ordered primarily by capital cost.
impl Ord for Project {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Lower capital sits at root (Min-Heap)
        other
            .capital
            .cmp(&self.capital)
            .then_with(|| self.profit.cmp(&other.profit))
    }
}

impl PartialOrd for Project {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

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

    /// Visualizes the project pool and capital parameters before execution.
    pub fn visualize_ipo_input(k: i32, w: i32, profits: &[i32], capital: &[i32]) -> String {
        let mut lines = Vec::new();
        lines.push(format!(
            "  Initial Capital W: {}, Projects Allowed K: {}, Total Projects N: {}",
            w.to_string().bold().bright_green(),
            k.to_string().bold().bright_cyan(),
            profits.len().to_string().bold().bright_yellow()
        ));
        lines.push(String::new());
        lines.push("  Available Projects (Capital Barrier ──► Profit Payout):".to_string());

        let show_count = profits.len().min(8);
        for i in 0..show_count {
            let affordable = capital[i] <= w;
            let status = if affordable {
                "UNLOCKED (Affordable)".bold().bright_green().to_string()
            } else {
                "LOCKED (Needs More Capital)".dimmed().to_string()
            };
            lines.push(format!(
                "    [{:>2}] Capital: {:>5}  ──►  Profit: {:>5}   [{}]",
                i, capital[i], profits[i], status
            ));
        }
        if profits.len() > show_count {
            lines.push(
                format!("    ... (and {} more projects)", profits.len() - show_count)
                    .dimmed()
                    .to_string(),
            );
        }

        lines.join("\n")
    }

    /// Validates basic mathematical invariants of the returned maximized capital.
    pub fn validate_ipo_invariants(
        initial_w: i32,
        profits: &[i32],
        observed_w: i32,
    ) -> Result<(), String> {
        // 1. Capital Monotonicity: Final capital must be >= initial capital
        if observed_w < initial_w {
            return Err(format!(
                "Monotonicity Violation: Observed capital ({observed_w}) < Initial capital ({initial_w})! \
                 Profits are non-negative; total capital cannot decrease!"
            ));
        }

        // 2. Maximum Theoretical Bound: Cannot exceed initial_w + sum of all profits
        let max_possible: i64 = (initial_w as i64) + profits.iter().map(|&p| p as i64).sum::<i64>();
        if (observed_w as i64) > max_possible {
            return Err(format!(
                "Upper Bound Violation: Observed capital ({observed_w}) > Maximum possible theoretical capital ({max_possible})!"
            ));
        }

        Ok(())
    }

    /// Renders a diagnostic card comparing expected vs actual reality with source code snippets.
    pub fn render_failure_diagnostic(
        tc_id: &str,
        desc: &str,
        k: i32,
        w: i32,
        expected: i32,
        actual: &str,
        err_msg: &str,
        source_window: &str,
    ) {
        let exp_str = expected.to_string();
        let diff = TextDiff::from_lines(exp_str.as_str(), actual);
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
            "📋 Parameters:".bold().bright_cyan(),
            format!("  K = {k}, Initial Capital W = {w}").dimmed(),
            "🎯 Expected vs Observed Diff:".bold().bright_magenta(),
            diff_view.trim_end(),
            "🔍 Raw Target Values:".bold().bright_blue(),
            format!("  Expected Final Capital: {expected}\n  Observed Result: {actual}").dimmed(),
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
// 💡 THE DUAL-CONSTRAINT LOCK/UNLOCK ARCHITECTURE:
//
// We want to complete up to `k` projects to maximize final capital starting with `w`.
//
// Problem Dilemma:
// 1. Projects have an entry barrier (`capital[i]`).
// 2. Projects have a reward (`profits[i]`).
//
// 💡 THE TWO-ROOM PIPELINE (Min-Heap / Sorted Array + Max-Heap):
//
// Room 1: The Locked Waiting Room (Ordered by Capital ASCENDING)
//   - Option A: Combine (capital, profit) into `Vec<(i32, i32)>` and sort by capital:
//               `projects.sort_unstable_by_key(|&(c, _)| c);`
//   - Option B: Min-Heap of `Project` or `Reverse<(i32, i32)>`
//
// Room 2: The Unlocked Action Pool (Max-Heap of Profit DESCENDING)
//   - `max_profit_pool: BinaryHeap<i32>`
//
// 💡 THE GAME LOOP (For up to K rounds):
//   1. Unlock Phase:
//      While there are remaining locked projects with `capital <= current_w`:
//          Transfer their `profit` into `max_profit_pool`!
//
//   2. Greedy Pick Phase:
//      If `max_profit_pool.is_empty()`:
//          Break early! (We cannot afford any remaining projects).
//      Else:
//          let best_profit = max_profit_pool.pop().unwrap();
//          current_w += best_profit;
//
//   3. Return `current_w`.
//

pub struct Solution;

impl Solution {
    // WHAT: Finds the maximum capital achievable after finishing at most `k` projects.
    // WHY: Monotonic capital growth ensures once a project is affordable, it stays affordable.
    // MENTAL BRIDGE: RPG game leveling up — unlocking quests by level, then picking highest XP.
    pub fn find_maximized_capital(k: i32, mut w: i32, profits: Vec<i32>, capital: Vec<i32>) -> i32 {
        // strategy !!
        /* btw this is not dynamic data so this is overkill to use min heap
         * because it is overhead of heapify and shift downs !!! instead we already got
         * static vector (just need to sort it up and set global pointer inc by every k moves and
         * capital increment) (but here we would use traditional 2-heap approach)
         * we got profit vec and capital and k moves to maximize capital instead
         * to pick quickest project from the constraint of capital use min heap and then to pick
         * the best suitable profit use the max heap because of k moves constraint
         * */

        // collect the pair of capital required and profits into tuple so we can make them fetch
        // in loop according to the budget and save into the max heap !! for profit booking !
        let mut min_capital_req_heap: BinaryHeap<(Reverse<i32>, i32)> = BinaryHeap::new();
        for (&c, &p) in capital.iter().zip(profits.iter()) {
            min_capital_req_heap.push((Reverse(c), p));
        }

        let mut max_profit_heap: BinaryHeap<i32> = BinaryHeap::new();
        for i in 1..=k {
            // pick the affordable first !!

            // collect and check all the projects from the min heap those fit for the budget (w)
            // into max profit heap !!
            while let Some((cap, _prof)) = min_capital_req_heap.peek() {
                if cap.0 <= w {
                    // add profit in to the max heap to figure out between the which profit to choose next !!
                    max_profit_heap.push(min_capital_req_heap.pop().unwrap().1);
                // the project of min heap now doesnt support our budget at all !!
                } else {
                    break;
                }
            }
            // now we collected all the projects profits into the max_profit_heap but we havent
            // booked any profit at all !! book them K turn times only ..
            let max_profit_upto_now = max_profit_heap.pop();
            // what if out budget got doomed ? no budget to afford even a single project ?
            if let Some(profit_booked) = max_profit_upto_now {
                w += profit_booked;
            } else {
                break;
            }
        }
        w
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    k: i32,
    w: i32,
    profits: Vec<i32>,
    capital: Vec<i32>,
    expected: i32,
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
        "🦀 LeetCode #502: IPO (Hard / Domain 3 Archetype 02)",
        "Verifying Dual-Constraint Lock/Unlock, Monotonic Capital Growth & Max-Heap Greedy Dispatch\n\
         Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 10_lc502_ipo`)",
        Color::Cyan,
    );

    let test_cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Standard LeetCode Example 1 (K=2, W=0, profits=[1,2,3], capital=[0,1,1])",
            k: 2,
            w: 0,
            profits: vec![1, 2, 3],
            capital: vec![0, 1, 1],
            expected: 4,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Standard LeetCode Example 2 (Already enough capital to choose any project)",
            k: 3,
            w: 0,
            profits: vec![1, 2, 3],
            capital: vec![0, 1, 2],
            expected: 6,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Unaffordable Projects / Zero Capital Early Exit",
            k: 2,
            w: 0,
            profits: vec![5, 10],
            capital: vec![1, 2],
            expected: 0,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Partial Completion (Stuck after 1 project due to capital gap)",
            k: 3,
            w: 1,
            profits: vec![2, 10, 20],
            capital: vec![1, 5, 10],
            expected: 3,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Duplicate Capitals & Profit Tie-Breakers",
            k: 2,
            w: 1,
            profits: vec![1, 2, 3, 5],
            capital: vec![1, 1, 2, 2],
            expected: 8,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "K Greater Than Number of Available Projects (Exhaustion)",
            k: 10,
            w: 0,
            profits: vec![1, 2],
            capital: vec![0, 1],
            expected: 3,
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Large Capital Multi-Step Growth Stress Test",
            k: 4,
            w: 100,
            profits: vec![1000, 2000, 3000, 4000],
            capital: vec![100, 1000, 2500, 5000],
            expected: 10100,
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

        let input_viz = visualize_ipo_input(tc.k, tc.w, &tc.profits, &tc.capital);
        print_panel(
            &format!("🔍 Input State — {} ({})", tc.id, tc.description),
            &input_viz,
            Color::Blue,
        );

        let start_time = Instant::now();
        let profits_clone = tc.profits.clone();
        let capital_clone = tc.capital.clone();
        let k_val = tc.k;
        let w_val = tc.w;

        let run_result = run_captured(move || {
            let actual = Solution::find_maximized_capital(
                k_val,
                w_val,
                profits_clone.clone(),
                capital_clone,
            );
            if let Err(e) = validate_ipo_invariants(w_val, &profits_clone, actual) {
                panic!("{e}");
            }
            actual
        });
        let elapsed = start_time.elapsed();

        match run_result {
            Ok(actual_w) => {
                if actual_w == tc.expected {
                    println!(
                        "  {} {}: {} — Final Capital: {} ({:.0?})",
                        "✔".bold().bright_green(),
                        "PASSED".bold().bright_green(),
                        tc.id,
                        actual_w.to_string().bold().bright_green(),
                        elapsed
                    );
                    total_passed += 1;
                    summary_rows.push((
                        tc.id,
                        tc.description,
                        format!("K={}, W={}", tc.k, tc.w),
                        format!("CORRECT ({actual_w})").bright_green().to_string(),
                        format!("{:.0?}", elapsed),
                        "PASSED".bold().bright_green().to_string(),
                    ));
                } else {
                    render_failure_diagnostic(
                        tc.id,
                        tc.description,
                        tc.k,
                        tc.w,
                        tc.expected,
                        &actual_w.to_string(),
                        "Returned capital does not match expected maximum achievable capital!",
                        "",
                    );
                    summary_rows.push((
                        tc.id,
                        tc.description,
                        format!("K={}, W={}", tc.k, tc.w),
                        format!("FAIL (got {actual_w}, exp {})", tc.expected)
                            .bright_red()
                            .to_string(),
                        format!("{:.0?}", elapsed),
                        "FAILED".bold().bright_red().to_string(),
                    ));
                }
            }
            Err(diag) => {
                render_failure_diagnostic(
                    tc.id,
                    tc.description,
                    tc.k,
                    tc.w,
                    tc.expected,
                    &diag.message,
                    &diag.message,
                    &diag.source_window,
                );

                summary_rows.push((
                    tc.id,
                    tc.description,
                    format!("K={}, W={}", tc.k, tc.w),
                    "CRASH".bright_red().to_string(),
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
            Cell::new("Params")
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

    for (id, desc, params, res, dur, status) in summary_rows {
        table.add_row(vec![
            Cell::new(id),
            Cell::new(desc),
            Cell::new(params),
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
                 Ensure all affordable projects (capital <= W) are swept into the Max-Heap before greedy pop."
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
