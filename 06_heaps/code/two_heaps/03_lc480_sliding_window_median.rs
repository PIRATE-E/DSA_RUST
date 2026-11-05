#![allow(unused)]
//! ==============================================================================
//! 🦀 LeetCode #480: Sliding Window Median (Hard / Domain 3 Grand Boss)
//! ==============================================================================
//!
//! PROBLEM STATEMENT:
//! The median is the middle value in an ordered integer list. If the size of the
//! list is even, there is no middle value and the median is the mean of the two
//! middle values.
//!
//! You are given an integer array `nums` and an integer `k`. There is a sliding
//! window of size `k` which is moving from the very left of the array to the very
//! right. You can only see the `k` numbers in the window. Each time the sliding
//! window moves right by one position.
//!
//! Return the median array for each window in the original array. Answers within
//! 10^-5 of the actual value will be accepted.
//!
//! CONSTRAINTS:
//! - `1 <= k <= nums.length <= 10^5`
//! - `-2^31 <= nums[i] <= 2^31 - 1` (Careful: addition can overflow i32!)
//!
//! TARGET TIME & SPACE COMPLEXITIES:
//! - Time: $\mathcal{O}(N \log K)$ amortized.
//!   - Inserting an element into Two Heaps: $\mathcal{O}(\log K)$.
//!   - Marking tombstone in HashMap: $\mathcal{O}(1)$.
//!   - Pruning dead root: $\mathcal{O}(\log K)$ amortized (each element is pruned at most once).
//! - Space: $\mathcal{O}(N + K)$ auxiliary memory holding heaps and tombstone HashMap.
//!
//! ALGORITHMIC INVARIANTS (THE TOMBSTONE TWO-HEAPS PROTOCOL):
//! 1. TOMBSTONE / LAZY DELETION: Never linearly search a heap ($\mathcal{O}(K)$ = TLE)
//!    to delete an outgoing window element! Instead, record `delayed[out_num] += 1`
//!    in a HashMap and lazily prune only when a dead element appears at `heap.peek()`.
//! 2. VIRTUAL BALANCE ACCOUNTING: Because dead elements linger inside heaps, raw
//!    `heap.len()` is polluted! Track logical live element differences via `balance`:
//!    - If `out_num <= small_max.peek()`, `balance -= 1` (left lost a live element).
//!    - Else, `balance += 1` (right lost a live element).
//!    - Insert incoming `in_num` and adjust `balance`.
//!    - Restore virtual balance ($0 \le |L_{live}| - |R_{live}| \le 1$) using `balance`.
//! 3. ROOT PRUNING: While `heap.peek()` is marked in `delayed`, pop it and decrement count!
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - WHAT: `(*left as f64 + right.0 as f64) / 2.0`
//!   WHY: In LeetCode #480, `nums[i]` can be `i32::MAX` ($2.14 \times 10^9$).
//!        `a + b` in signed 32-bit integer arithmetic panics with integer overflow!
//!        Casting both to `f64` before addition is mandatory.
//! - WHAT: `HashMap<i32, usize>` for tombstone frequency tracking
//!   WHY: Windows can contain duplicate values (e.g., three `5`s). Using `HashSet`
//!        would accidentally delete all duplicates at once; `HashMap` tracks counts.
//!
//! RUN INTERACTIVE RICH BENCHMARK:
//!   cargo run --bin 11_lc480_sliding_window_median
//! ==============================================================================

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::ops::Index;

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================

// LeetCode #480 operates on vectors of primitive numbers.
// The algorithm coordinates a Max-Heap, a Min-Heap, and a tombstone HashMap.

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

    /// Visualizes sliding window input parameters and array samples.
    pub fn visualize_window_input(nums: &[i32], k: usize) -> String {
        let mut lines = Vec::new();
        lines.push(format!(
            "  Array Length N: {}, Window Size K: {}, Expected Windows: {}",
            nums.len().to_string().bold().bright_yellow(),
            k.to_string().bold().bright_cyan(),
            (nums.len().saturating_sub(k) + 1)
                .to_string()
                .bold()
                .bright_green()
        ));
        lines.push(String::new());

        let show_len = nums.len().min(12);
        let preview: Vec<String> = nums[..show_len]
            .iter()
            .enumerate()
            .map(|(i, &val)| {
                if i < k {
                    format!("[{val}]").bold().bright_green().to_string()
                } else {
                    val.to_string().dimmed().to_string()
                }
            })
            .collect();

        lines.push(format!("  Array Snapshot (Window 0 Highlighted):"));
        lines.push(format!(
            "    {} {}",
            preview.join(", "),
            if nums.len() > show_len { "..." } else { "" }
        ));
        lines.push(String::new());
        lines.push(format!(
            "  {} Even K averages two centers; Odd K takes exact center element.",
            "💡 Note:".bold().bright_cyan()
        ));

        lines.join("\n")
    }

    /// Validates accuracy of the computed medians within acceptable tolerance (1e-5).
    pub fn validate_medians(actual: &[f64], expected: &[f64]) -> Result<(), String> {
        if actual.len() != expected.len() {
            return Err(format!(
                "Length Mismatch: Expected {} medians, but observed {} medians!",
                expected.len(),
                actual.len()
            ));
        }

        for (i, (&act, &exp)) in actual.iter().zip(expected.iter()).enumerate() {
            let diff = (act - exp).abs();
            if diff > 1e-5 {
                return Err(format!(
                    "Accuracy Mismatch at Window Index {i}: Expected {exp:.5}, but observed {act:.5} (delta = {diff:.5})!"
                ));
            }
        }

        Ok(())
    }

    /// Renders a diagnostic card comparing expected vs actual reality with source code snippets.
    pub fn render_failure_diagnostic(
        tc_id: &str,
        desc: &str,
        k: i32,
        expected: &[f64],
        actual: &str,
        err_msg: &str,
        source_window: &str,
    ) {
        let exp_preview = format!("{expected:?}");
        let diff = TextDiff::from_lines(exp_preview.as_str(), actual);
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
            "📋 Window Size:".bold().bright_cyan(),
            format!("  K = {k}").dimmed(),
            "🎯 Expected vs Observed Diff:".bold().bright_magenta(),
            diff_view.trim_end(),
            "🔍 Raw Target Values:".bold().bright_blue(),
            format!("  Expected: {exp_preview}\n  Observed: {actual}").dimmed(),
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
// 💡 THE GRAND BOSS ARCHITECTURE: SLIDING WINDOW MEDIAN (LAZY TOMBSTONE DELETION)
//
// The Dilemma:
// A window of size `k` moves across `nums`. Each step:
// 1. A new element enters: `in_num = nums[i]`
// 2. An old element leaves: `out_num = nums[i - k]`
//
// Why naive heap deletion fails:
// Searching for `out_num` inside a heap takes O(K) time! Doing this across N windows
// results in O(N * K) = 10^10 operations -> TIME LIMIT EXCEEDED.
//
// 💡 THE THREE-STEP TOMBSTONE PROTOCOL:
//
// Data Structures:
// - `small_max: BinaryHeap<i32>` (stores lower half, Max-Heap)
// - `large_min: BinaryHeap<Reverse<i32>>` (stores upper half, Min-Heap)
// - `delayed: HashMap<i32, usize>` (tombstone dictionary recording dead elements)
//
// Step 1: Initial Window Setup (First K elements)
//   Build the initial balanced Two-Heaps state (just like LC #295) for `nums[0..k]`.
//   Record the first median!
//
// Step 2: The Sliding Loop (For i from K to nums.len() - 1):
//   Let `in_num = nums[i]` and `out_num = nums[i - k]`.
//   Initialize `mut balance = 0;` (tracks net movement of live elements between heaps).
//
//   a) Tombstone outgoing element:
//      *delayed.entry(out_num).or_insert(0) += 1;
//      if out_num <= *small_max.peek().unwrap() {
//          balance -= 1; // small_max logically lost a live element
//      } else {
//          balance += 1; // large_min logically lost a live element
//      }
//
//   b) Insert incoming element:
//      if !small_max.is_empty() && in_num <= *small_max.peek().unwrap() {
//          small_max.push(in_num);
//          balance += 1; // small_max gained a live element
//      } else {
//          large_min.push(Reverse(in_num));
//          balance -= 1; // large_min gained a live element
//      }
//
//   c) Restore Virtual Balance:
//      if balance < 0:
//          small_max logically needs elements from large_min!
//          small_max.push(large_min.pop().unwrap().0);
//          balance += 2;
//      if balance > 0:
//          large_min logically needs elements from small_max!
//          large_min.push(Reverse(small_max.pop().unwrap()));
//          balance -= 2;
//
//   d) Prune Dead Roots (The Lazy Purge):
//      while let Some(&top) = small_max.peek() {
//          if let Some(count) = delayed.get_mut(&top) {
//              if *count > 0 {
//                  *count -= 1;
//                  small_max.pop();
//                  continue;
//              }
//          }
//          break;
//      }
//      (Repeat identical pruning for large_min.peek().unwrap().0!)
//
//   e) Record Median:
//      Compute median from clean live roots and push to result vector!
//

pub struct Solution;

impl Solution {
    // WHAT: Computes median of each sliding window of size `k` across `nums`.
    // WHY: Lazy tombstone deletion avoids O(K) heap-search, delivering O(N log K) time.
    // MENTAL BRIDGE: Hotel keycards — expired guest cards are not hunted down room-by-room;
    //               they are deactivated in the system and confiscated at the front desk (heap root).
    pub fn median_sliding_window(nums: Vec<i32>, k: i32) -> Vec<f64> {
        let mut leftmax_heap: BinaryHeap<i32> = BinaryHeap::new();
        let mut rightmin_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::new();

        let mut tracker_evict: HashMap<i32, i32> = HashMap::new();
        let mut medians_res: Vec<f64> = Vec::new();

        let mut balance = 0;

        // strategy maintain tracker hash map to track the evicted elements from the window !!
        // maintain balance i32 to count balance between the right and left heaps because
        // (+1) for alive in left (-1) for alive in right
        // heaps len could be lie because they could have got dead evicted elements those are not in
        // the window !! so heap should do  adjustments after in in_coming and out_goings
        // maintain in and out nums to boundary constraints

        // prime

        for i in 0..k as usize {
            let in_coming = *nums.index(i);
            leftmax_heap.push(in_coming);
            balance += 1;
            rightmin_heap.push(Reverse(leftmax_heap.pop().unwrap()));
            balance -= 1; // left pop
            balance -= 1; // right push

            if rightmin_heap.len() > leftmax_heap.len() {
                leftmax_heap.push(rightmin_heap.pop().unwrap().0);
                balance += 1;
                balance += 1
            }
        }
        // collect the median of prime iteration !!

        if k % 2 != 0 {
            // the window is odd
            medians_res.push(*leftmax_heap.peek().unwrap() as f64);
        } else {
            let val = (*leftmax_heap.peek().unwrap() as f64
                + rightmin_heap.peek().unwrap().0 as f64)
                / 2.0;
            medians_res.push(val);
        }
        // main loop which goes after K
        for inx in k as usize..nums.len() {
            let in_coming = *nums.index(inx);
            let out_going = *nums.index(inx - k as usize);

            // track the outgoing so it can be deleted from root if appeared

            *tracker_evict.entry(out_going).or_insert(0) += 1;

            // evict outgoing from balance of any heap !! first to eliminate the previous window state

            if out_going <= *leftmax_heap.peek().unwrap() {
                // we are not sure that do the heap contains the evicted element on root
                // or not so we dont pop yet but balance the heap instead !!
                balance -= 1;
            } else {
                balance += 1;
            }

            // push in_coming and then balance heaps !!
            if in_coming <= *leftmax_heap.peek().unwrap() {
                leftmax_heap.push(in_coming);
                balance += 1;
            } else {
                rightmin_heap.push(Reverse(in_coming));
                balance -= 1;
            }

            // now make the balance between the heaps because we did inserted the in_coming and
            // evicted the outgoing ! from the window so now the heap should shift their boundaries
            // !!

            if balance < 0 {
                // right heap got invalid bloated
                leftmax_heap.push(rightmin_heap.pop().unwrap().0);
                balance += 1; // right pop
                balance += 1; // left push
            } else if balance > 1 {
                // left heap got invalid bloated
                rightmin_heap.push(Reverse(leftmax_heap.pop().unwrap()));
                balance -= 1; // left pop 
                balance -= 1; // right push 
            }

            // now before measuring the median we have to check is the
            // root is dead evicted marked element ?? if so pop it and never count that for
            // median calculations !!

            while let Some(_getting_evicted) = {
                // evict one by one !! from both heaps !!
                if leftmax_heap
                    .peek()
                    .map_or(false, |val| *tracker_evict.get(val).unwrap_or(&0) >= 1)
                {
                    let val = leftmax_heap.pop().unwrap();
                    *tracker_evict.get_mut(&val).unwrap() -= 1;
                    Some(val)
                } else if rightmin_heap
                    .peek()
                    .map_or(false, |val| *tracker_evict.get(&val.0).unwrap_or(&0) >= 1)
                {
                    let val = rightmin_heap.pop().unwrap().0;
                    *tracker_evict.get_mut(&val).unwrap() -= 1;
                    Some(val)
                } else {
                    None
                }
            } {}

            // ok now the root dead element got evicted !!
            // the thing is because even if the dead evicted code could be hide inside the heap
            // !! but we dont care to evict them from heap because for median we have to return
            // only middle of left(1) or left + right (2) avg if the evicted element is not there it doesnt matter !!
            // calculate median !!

            if k % 2 != 0 {
                // the window is odd
                medians_res.push(*leftmax_heap.peek().unwrap() as f64);
            } else {
                let val = (*leftmax_heap.peek().unwrap() as f64
                    + rightmin_heap.peek().unwrap().0 as f64)
                    / 2.0;
                medians_res.push(val);
            }
        }

        medians_res
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    nums: Vec<i32>,
    k: i32,
    expected: Vec<f64>,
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
        "🦀 LeetCode #480: Sliding Window Median (Hard / Domain 3 Grand Boss)",
        "Verifying Two Heaps + Lazy Tombstone Deletion & Virtual Balance Accounting\n\
         Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 11_lc480_sliding_window_median`)",
        Color::Cyan,
    );

    let test_cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Standard LeetCode Example 1 (Odd Window K=3, positive/negative integers)",
            nums: vec![1, 3, -1, -3, 5, 3, 6, 7],
            k: 3,
            expected: vec![1.0, -1.0, -1.0, 3.0, 5.0, 6.0],
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Even Window K=4 (Testing two-element floating-point center average)",
            nums: vec![1, 2, 3, 4, 2, 3, 1, 4, 2],
            k: 4,
            expected: vec![2.5, 2.5, 3.0, 2.5, 2.5, 2.5],
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Single Element Window K=1 Base Case (Every number is its own median)",
            nums: vec![1, 2, 3],
            k: 1,
            expected: vec![1.0, 2.0, 3.0],
        },
        BenchmarkCase {
            id: "TC-04",
            description: "i32::MAX Extreme Values (Defending against integer addition overflow)",
            nums: vec![2147483647, 2147483647],
            k: 2,
            expected: vec![2147483647.0],
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Clustered Duplicate Elements with Sliding Window Eviction",
            nums: vec![1, 1, 1, 1],
            k: 2,
            expected: vec![1.0, 1.0, 1.0],
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Strictly Negative Numbers Sequence",
            nums: vec![-1, -3, -5, -7],
            k: 2,
            expected: vec![-2.0, -4.0, -6.0],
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

        let input_viz = visualize_window_input(&tc.nums, tc.k as usize);
        print_panel(
            &format!("🔍 Input State — {} ({})", tc.id, tc.description),
            &input_viz,
            Color::Blue,
        );

        let start_time = Instant::now();
        let nums_clone = tc.nums.clone();
        let k_val = tc.k;

        let run_result = run_captured(move || {
            let actual = Solution::median_sliding_window(nums_clone, k_val);
            actual
        });
        let elapsed = start_time.elapsed();

        match run_result {
            Ok(actual_medians) => {
                if let Err(err_msg) = validate_medians(&actual_medians, &tc.expected) {
                    render_failure_diagnostic(
                        tc.id,
                        tc.description,
                        tc.k,
                        &tc.expected,
                        &format!("{actual_medians:?}"),
                        &err_msg,
                        "",
                    );
                    summary_rows.push((
                        tc.id,
                        tc.description,
                        format!("N={}, K={}", tc.nums.len(), tc.k),
                        format!("FAIL ({} windows)", actual_medians.len())
                            .bright_red()
                            .to_string(),
                        format!("{:.0?}", elapsed),
                        "FAILED".bold().bright_red().to_string(),
                    ));
                } else {
                    println!(
                        "  {} {}: {} — Output: {:?} ({:.0?})",
                        "✔".bold().bright_green(),
                        "PASSED".bold().bright_green(),
                        tc.id,
                        actual_medians,
                        elapsed
                    );
                    total_passed += 1;
                    summary_rows.push((
                        tc.id,
                        tc.description,
                        format!("N={}, K={}", tc.nums.len(), tc.k),
                        format!("CORRECT ({} windows)", actual_medians.len())
                            .bright_green()
                            .to_string(),
                        format!("{:.0?}", elapsed),
                        "PASSED".bold().bright_green().to_string(),
                    ));
                }
            }
            Err(diag) => {
                render_failure_diagnostic(
                    tc.id,
                    tc.description,
                    tc.k,
                    &tc.expected,
                    &diag.message,
                    &diag.message,
                    &diag.source_window,
                );

                summary_rows.push((
                    tc.id,
                    tc.description,
                    format!("N={}, K={}", tc.nums.len(), tc.k),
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
                 Ensure lazy deletion tombstone hash map purges roots when they bubble to peek()."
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
