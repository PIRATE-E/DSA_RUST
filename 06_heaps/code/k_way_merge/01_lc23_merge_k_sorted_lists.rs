#![allow(unused)]
//! ==============================================================================
//! 🦀 LEETCODE #23: MERGE K SORTED LISTS (HARD / TOPIC 06 GRAND FINALE)
//! ==============================================================================
//! Domain: Domain 4 — K-Way Merge
//! Archetype: Archetype 01 — Explicit K-List Zipper Merge
//!
//! 🎯 ALGORITHMIC TARGET INVARIANT:
//! - Multi-Lane Tollbooth Frontier: A Min-Heap of size at most $K$ holds the
//!   current leading node from each of the $K$ sorted linked lists.
//! - At each step, extract the global minimum node across all active lanes in
//!   $\mathcal{O}(\log K)$ time, attach it to the growing merged list, and push
//!   its direct successor `node.next` back into the heap.
//! - Overall Time: $\mathcal{O}(N \log K)$ where $N$ is total nodes across all lists.
//! - Auxiliary Space: $\mathcal{O}(K)$ auxiliary memory inside the heap.
//!
//! 🦀 RUST SYSTEMS & ERGONOMIC RULES:
//! - WHAT: Custom Wrapper `struct NodeWrapper(Box<ListNode>)` or Coordinate Indexing
//!   WHY: In Rust, `ListNode` does NOT implement `Ord` or `PartialOrd`. Putting
//!        `Box<ListNode>` directly into `BinaryHeap` triggers `error[E0277]`.
//!        We define an inverted `Ord` on a wrapper struct to turn Rust's default
//!        Max-Heap into an $\mathcal{O}(1)$ Min-Heap!
//! - WHAT: `node.next.take()` for In-Place Pointer Severance
//!   WHY: Moving a node into the merged list while reading `node.next` causes
//!        `error[E0382]: use of moved value`. `.take()` cleanly extracts
//!        `Option<Box<ListNode>>` leaving `None` in its place.
//! - WHAT: Dummy Head (`let mut dummy = ListNode::new(0)`)
//!   WHY: Eliminates special-casing the first node insertion; simplifies loop.
//!
//! 🏃 RUN INTERACTIVE RICH BENCHMARK:
//!   cargo run --bin 12_lc23_merge_k_sorted_lists
//! ==============================================================================

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::panic::AssertUnwindSafe;

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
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

    pub fn take_last_crash() -> Option<CrashDiagnostic> {
        LAST_CRASH.with(|cell| cell.borrow_mut().take())
    }

    /// Constructs a singly linked list from a slice of integers.
    pub fn build_list(values: &[i32]) -> Option<Box<ListNode>> {
        let mut dummy = ListNode::new(0);
        let mut curr = &mut dummy;
        for &val in values {
            curr.next = Some(Box::new(ListNode::new(val)));
            curr = curr.next.as_mut().unwrap();
        }
        dummy.next
    }

    /// Converts a linked list into a vector of integers for assertion and display.
    pub fn list_to_vec(mut head: &Option<Box<ListNode>>) -> Vec<i32> {
        let mut out = Vec::new();
        while let Some(node) = head {
            out.push(node.val);
            head = &node.next;
        }
        out
    }

    /// Formats a linked list as an ASCII chain: `[1 -> 4 -> 5 -> NULL]`.
    pub fn visualize_list(head: &Option<Box<ListNode>>) -> String {
        let vals = list_to_vec(head);
        if vals.is_empty() {
            return "EMPTY (NULL)".dimmed().to_string();
        }
        let chain = vals
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" -> ");
        format!("{chain} -> NULL")
    }

    /// Formats $K$ linked lists as a visual multi-lane tollbooth.
    pub fn visualize_k_lists(lists: &[Vec<i32>]) -> String {
        if lists.is_empty() {
            return "  (No input lists: [])".dimmed().to_string();
        }
        let mut lines = Vec::new();
        for (i, list) in lists.iter().enumerate() {
            let chain = if list.is_empty() {
                "EMPTY (NULL)".dimmed().to_string()
            } else {
                let s = list
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(" -> ");
                format!("{s} -> NULL")
            };
            lines.push(format!("  Lane {:>2} │ {chain}", i.bright_cyan()));
        }
        lines.join("\n")
    }

    /// Validates sorted order and exact element-by-element equivalence.
    pub fn validate_invariants(actual: &[i32], expected: &[i32]) -> Result<(), String> {
        if actual.len() != expected.len() {
            return Err(format!(
                "Length mismatch: Expected {} nodes, but observed {} nodes",
                expected.len(),
                actual.len()
            ));
        }

        for i in 1..actual.len() {
            if actual[i - 1] > actual[i] {
                return Err(format!(
                    "Sorted Invariant Violated at index {}: {} > {}",
                    i,
                    actual[i - 1],
                    actual[i]
                ));
            }
        }

        if actual != expected {
            return Err(format!(
                "Value mismatch: Expected {:?}, but observed {:?}",
                expected, actual
            ));
        }

        Ok(())
    }

    /// Renders a bordered diagnostic box when a test fails.
    pub fn render_failure_panel(
        test_id: &str,
        desc: &str,
        input_viz: &str,
        expected: &[i32],
        actual: &[i32],
        err_msg: &str,
        crash: Option<&CrashDiagnostic>,
    ) {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.apply_modifier(UTF8_ROUND_CORNERS);
        table.set_content_arrangement(ContentArrangement::Dynamic);

        table.set_header(vec![
            Cell::new(format!("❌ TEST FAILED: {test_id} — {desc}"))
                .add_attribute(Attribute::Bold)
                .fg(Color::Red),
        ]);

        let diff_str = render_diff(&format!("{expected:?}"), &format!("{actual:?}"));

        let mut body = format!(
            "📌 {}:\n{}\n\n📋 {}:\n{}\n\n🎯 {}:\n{}\n\n🔍 {}:\n  Expected: {:?}\n  Observed: {:?}",
            "Failure Explanation".bold().bright_yellow(),
            err_msg.bright_red(),
            "Input Multi-Lane Streams".bold().bright_cyan(),
            input_viz,
            "Expected vs Observed Diff (- Expected, + Observed)"
                .bold()
                .bright_magenta(),
            diff_str,
            "Raw Array Values".bold().bright_white(),
            expected,
            actual
        );

        if let Some(c) = crash {
            if !c.source_window.is_empty() {
                body.push_str(&format!(
                    "\n\n💥 {}:\n   File: {}:{}:{}\n   Panic: {}\n\n{}",
                    "Crash Source Code Window".bold().bright_red(),
                    c.file.bright_yellow(),
                    c.line.bright_yellow(),
                    c.col.bright_yellow(),
                    c.message.bold().bright_white(),
                    c.source_window
                ));
            }
        }

        table.add_row(vec![Cell::new(body)]);
        println!("{table}");
    }

    fn render_diff(expected: &str, observed: &str) -> String {
        let diff = TextDiff::from_lines(expected, observed);
        let mut out = String::new();
        for change in diff.iter_all_changes() {
            let sign = match change.tag() {
                ChangeTag::Delete => "- ".red().to_string(),
                ChangeTag::Insert => "+ ".green().to_string(),
                ChangeTag::Equal => "  ".dimmed().to_string(),
            };
            out.push_str(&format!("{sign}{change}"));
        }
        out.trim_end().to_string()
    }

    pub fn print_panel(title: &str, content: &str, color: Color) {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.apply_modifier(UTF8_ROUND_CORNERS);
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table.set_header(vec![
            Cell::new(title).add_attribute(Attribute::Bold).fg(color),
        ]);
        table.add_row(vec![Cell::new(content)]);
        println!("{table}");
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (IMPLEMENT YOUR ALGORITHM HERE)
// ==============================================================================
//
// CONSTITUTIONAL RULES:
// 1. AI is STRICTLY FORBIDDEN from writing the working algorithm here.
// 2. You have complete freedom to implement custom wrapper structs, helper
//    functions, or traits inside this section.
// 3. Your comments and debug statements will NEVER be stripped or altered.

// strategy using own struct and own Ord and PartialOrd implementation for min heap of ListNode
// because of rust orphan rule we cann directly drop custom trait implementation of Ord and
// PartialOrd on the Box<ListNode>

#[derive(PartialEq, Eq)]
struct Nodeval(Box<ListNode>);

impl Ord for Nodeval {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // well this inverse the assingment make (<) acts as (>) by swapping the self to other !
        other.0.val.cmp(&self.0.val)
    }
}

impl PartialOrd for Nodeval {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
pub struct Solution;

impl Solution {
    pub fn merge_k_lists(mut lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        // our result and the final linked list's sentinel dummy node
        let mut sentinel_curr = Box::new(ListNode {
            val: -1,
            next: None,
        });
        // min heap to choose min between 1000s item to put into the next of dummy_node
        // min of size K (len of vec containing heads )
        let mut min_heap_k: BinaryHeap<Nodeval> = BinaryHeap::with_capacity(lists.len());

        // prime the heap upto all the heads are not inserted !
        for ll in lists.iter_mut() {
            if let Some(cur_node) = ll.take() {
                min_heap_k.push(Nodeval(cur_node));
            } else {
                // this is empty edge case !
            }
        }

        // now perform the min heap pop and append into sentinel_curr
        // and move the sentinel_curr's forward as we can construct the linked list
        // linearly !
        //

        // cursor of sentinel_curr as tail weaver
        // append the minimum and move forward !!
        let mut weaver_res_tail = &mut sentinel_curr;
        while let Some(mut min_node) = min_heap_k.pop() {
            if let Some(next_node) = min_node.0.next.take() {
                min_heap_k.push(Nodeval(next_node));
            }
            weaver_res_tail.next = Some(min_node.0);
            weaver_res_tail = weaver_res_tail.next.as_mut().unwrap();
        }

        sentinel_curr.next
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    raw_lists: Vec<Vec<i32>>,
    expected: Vec<i32>,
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
        "🦀 LeetCode #23: Merge k Sorted Lists (Hard / Domain 4 Finale)",
        "Verifying K-Way Merge Multi-Lane Tollbooth via Min-Heap Frontier\n\
         Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 12_lc23_merge_k_sorted_lists`)",
        Color::Cyan,
    );

    let test_cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Standard LeetCode Example 1 (3 Sorted Lists with overlapping ranges)",
            raw_lists: vec![vec![1, 4, 5], vec![1, 3, 4], vec![2, 6]],
            expected: vec![1, 1, 2, 3, 4, 4, 5, 6],
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Empty Input Vector (K = 0, no lists provided)",
            raw_lists: vec![],
            expected: vec![],
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Vector containing a single Empty List (lists = [[]])",
            raw_lists: vec![vec![]],
            expected: vec![],
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Mixed Empty and Non-Empty Lists ([[], [1], [], [2, 3], []])",
            raw_lists: vec![vec![], vec![1], vec![], vec![2, 3], vec![]],
            expected: vec![1, 2, 3],
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Single Non-Empty List (K = 1, pass-through identity test)",
            raw_lists: vec![vec![1, 2, 3]],
            expected: vec![1, 2, 3],
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Clustered Duplicate Elements across Multiple Lists",
            raw_lists: vec![vec![1, 1], vec![1, 1], vec![1, 1]],
            expected: vec![1, 1, 1, 1, 1, 1],
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Negative Numbers and Zero Sequence across 3 Streams",
            raw_lists: vec![vec![-10, -5, 0], vec![-2, 3], vec![-8, 4]],
            expected: vec![-10, -8, -5, -2, 0, 3, 4],
        },
    ];

    let mut summary_rows = Vec::new();
    let mut total_passed = 0;
    let total_cases = test_cases.len();

    for case in &test_cases {
        println!(
            "\n▶ Running {} — {}",
            case.id.bold().bright_white(),
            case.description.dimmed()
        );

        let input_viz = visualize_k_lists(&case.raw_lists);
        let lists_arg: Vec<Option<Box<ListNode>>> =
            case.raw_lists.iter().map(|v| build_list(v)).collect();

        let start_time = Instant::now();
        let execution_result =
            std::panic::catch_unwind(AssertUnwindSafe(|| Solution::merge_k_lists(lists_arg)));
        let duration = start_time.elapsed();

        match execution_result {
            Ok(merged_head) => {
                let actual_vec = list_to_vec(&merged_head);
                match validate_invariants(&actual_vec, &case.expected) {
                    Ok(()) => {
                        println!(
                            "  {} {}: {} ({:?})",
                            "✔ PASSED".bold().bright_green(),
                            case.id.bright_cyan(),
                            visualize_list(&merged_head).bright_white(),
                            duration
                        );
                        total_passed += 1;
                        summary_rows.push((
                            case.id,
                            case.description,
                            format!("K={}", case.raw_lists.len()),
                            format!("PASSED ({} nodes)", actual_vec.len()),
                            format!("{duration:?}"),
                            "PASSED",
                        ));
                    }
                    Err(err_msg) => {
                        render_failure_panel(
                            case.id,
                            case.description,
                            &input_viz,
                            &case.expected,
                            &actual_vec,
                            &err_msg,
                            None,
                        );
                        summary_rows.push((
                            case.id,
                            case.description,
                            format!("K={}", case.raw_lists.len()),
                            "FAIL (Invariant Mismatch)".to_string(),
                            format!("{duration:?}"),
                            "FAILED",
                        ));
                    }
                }
            }
            Err(panic_err) => {
                let crash = take_last_crash();
                let panic_msg = crash
                    .as_ref()
                    .map(|c| c.message.clone())
                    .unwrap_or_else(|| "Runtime panic or todo!()".to_string());

                render_failure_panel(
                    case.id,
                    case.description,
                    &input_viz,
                    &case.expected,
                    &[],
                    &format!("Code execution crashed: {panic_msg}"),
                    crash.as_ref(),
                );
                summary_rows.push((
                    case.id,
                    case.description,
                    format!("K={}", case.raw_lists.len()),
                    "CRASHED / PANIC".to_string(),
                    format!("{duration:?}"),
                    "CRASHED",
                ));
            }
        }
    }

    println!("\n");
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.apply_modifier(UTF8_ROUND_CORNERS);
    table.set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec![
        Cell::new("Test ID")
            .add_attribute(Attribute::Bold)
            .fg(Color::Cyan),
        Cell::new("Scenario")
            .add_attribute(Attribute::Bold)
            .fg(Color::Cyan),
        Cell::new("Stream Count")
            .add_attribute(Attribute::Bold)
            .fg(Color::Cyan),
        Cell::new("Output Details")
            .add_attribute(Attribute::Bold)
            .fg(Color::Cyan),
        Cell::new("Latency")
            .add_attribute(Attribute::Bold)
            .fg(Color::Cyan),
        Cell::new("Verdict")
            .add_attribute(Attribute::Bold)
            .fg(Color::Cyan),
    ]);

    for (id, desc, count, details, lat, verdict) in summary_rows {
        let (color, aligned_verdict) = match verdict {
            "PASSED" => (
                Color::Green,
                Cell::new("PASSED")
                    .fg(Color::Green)
                    .set_alignment(CellAlignment::Center),
            ),
            "CRASHED" => (
                Color::Magenta,
                Cell::new("CRASHED")
                    .fg(Color::Magenta)
                    .set_alignment(CellAlignment::Center),
            ),
            _ => (
                Color::Red,
                Cell::new("FAILED")
                    .fg(Color::Red)
                    .set_alignment(CellAlignment::Center),
            ),
        };

        table.add_row(vec![
            Cell::new(id).fg(color),
            Cell::new(desc),
            Cell::new(count).set_alignment(CellAlignment::Center),
            Cell::new(details),
            Cell::new(lat).set_alignment(CellAlignment::Right),
            aligned_verdict,
        ]);
    }

    println!("{table}");

    if total_passed == total_cases {
        print_panel(
            "🏆 Execution Status — All Invariants Verified",
            &format!(
                "🎉 ALL {total_passed}/{total_cases} BENCHMARK TEST CASES PASSED SUCCESSFULLY!"
            ),
            Color::Green,
        );
        true
    } else {
        print_panel(
            "⚠️ Execution Status — Action Required",
            &format!(
                "{total_passed}/{total_cases} Tests Passed — Review the Red Diagnostic Panels Above.\n\
                 Ensure Min-Heap frontier pops the smallest head and pushes node.next into the heap."
            ),
            Color::Yellow,
        );
        false
    }
}

// ==============================================================================
// 🚀 SECTION 5: BENCHMARK ENTRY POINT (DO NOT MODIFY)
// ==============================================================================

fn main() {
    let passed = run_benchmark_tests();
    if !passed {
        std::process::exit(1);
    }
}
