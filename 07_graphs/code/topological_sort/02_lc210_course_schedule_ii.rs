#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #210 — Course Schedule II (Medium)
//! Topic / Domain: Topic 07 (Graphs) / Domain 2: Topological Sort & DAG Processing
//!
//! Problem Statement:
//!   There are a total of `num_courses` courses you have to take, labeled from `0`
//!   to `num_courses - 1`. You are given an array `prerequisites` where
//!   `prerequisites[i] = [a_i, b_i]` indicates that you must take course `b_i`
//!   first if you want to take course `a_i`.
//!
//!   Return the ordering of courses you should take to finish all courses.
//!   If there are many valid answers, return any of them. If it is impossible
//!   to finish all courses, return an empty array.
//!
//! Algorithmic Invariants:
//!   - Directed Arrow Invariant: `[a, b]` means course `b` is prerequisite for `a`.
//!     The directed arrow is `b ──► a`. Therefore: `adj[b].push(a)` and `in_degree[a] += 1`.
//!   - Zero-In-Degree Seed Priming: Courses with `in_degree[i] == 0` have no dependencies
//!     and are immediately pushed into a `VecDeque`.
//!   - Linear Order Collection: When popping course `u` from `wave_queue`, push `u as i32`
//!     into the result vector `order: Vec<i32>`.
//!   - Prerequisite Peeling: For each dependent course `v` in `adj[u]`, decrement
//!     `in_degree[v] -= 1`. If `in_degree[v] == 0`, push `v` into `wave_queue`.
//!   - Cycle Detection & Return Invariant:
//!     - If `order.len() == num_courses as usize`, all courses were successfully linearized;
//!       return `order`.
//!     - If `order.len() < num_courses as usize` (cycle deadlock), return `vec![]`.
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - Pre-allocated Results: Allocate `Vec::with_capacity(n)` so sequence collection
//!     requires zero reallocations.
//!   - Flat Arena Indices: `Vec<Vec<usize>>` and `Vec<usize>` provide zero-cost cache-line
//!     contiguous access without pointers.
//!   - Topological Permutation Flexibility: Multiple valid topological orders exist for
//!     the same DAG; our harness validates relative prerequisite order rather than strict
//!     index equality.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 02_lc210_course_schedule_ii
//! Run via Cargo Test Harness:
//!   cargo test --bin 02_lc210_course_schedule_ii -- --nocapture
//! ============================================================================

use std::collections::VecDeque;

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #210 operates directly on primitives and vectors: num_courses: i32, prerequisites: Vec<Vec<i32>>)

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
        expected_desc: &str,
        observed_order: &str,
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
            Cell::new("Graph Operation").fg(Color::Cyan),
            Cell::new(operation),
        ]);
        table.add_row(vec![
            Cell::new("Expected Condition").fg(Color::Green),
            Cell::new(expected_desc).fg(Color::Green),
        ]);
        table.add_row(vec![
            Cell::new("Observed Sequence").fg(Color::Red),
            Cell::new(observed_order).fg(Color::Red),
        ]);
        table.add_row(vec![
            Cell::new("Curriculum Dependency Topology").fg(Color::Blue),
            Cell::new(input_viz),
        ]);

        if let Some(detail) = diff_detail {
            table.add_row(vec![
                Cell::new("Validation Failure").fg(Color::Yellow),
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

pub mod graph_visualizers {
    use super::rich_console::print_panel;
    use comfy_table::Color;
    use owo_colors::OwoColorize;

    /// Renders course prerequisite dependencies and initial in-degree counts as ASCII.
    pub fn visualize_course_graph(num_courses: i32, prerequisites: &[Vec<i32>]) -> String {
        let n = num_courses as usize;
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut in_degree = vec![0usize; n];

        for edge in prerequisites {
            if edge.len() >= 2 {
                let course = edge[0] as usize;
                let prereq = edge[1] as usize;
                if course < n && prereq < n {
                    adj[prereq].push(course);
                    in_degree[course] += 1;
                }
            }
        }

        let mut out = String::new();
        out.push_str(&format!(
            "  Total Courses: {} | Total Prerequisite Constraints: {}\n",
            num_courses.bold().cyan(),
            prerequisites.len().bold().yellow()
        ));
        out.push_str("  ─────────────────────────────────────────────────────────────\n");
        out.push_str("  Course │ In-Degree (Prereqs) │ Unlocks Dependent Courses\n");
        out.push_str("  ───────┼─────────────────────┼───────────────────────────────\n");

        for i in 0..n {
            let prereq_count_str = if in_degree[i] == 0 {
                format!("{:>2} [READY NOW]", 0)
                    .bold()
                    .bright_green()
                    .to_string()
            } else {
                format!("{:>2} (Must wait)", in_degree[i])
                    .dimmed()
                    .to_string()
            };

            let unlocks_str = if adj[i].is_empty() {
                "  · (None / Terminal leaf)".dimmed().to_string()
            } else {
                let list: Vec<String> = adj[i].iter().map(|c| format!("Course {c}")).collect();
                format!("  ──► [{}]", list.join(", ").cyan())
            };

            out.push_str(&format!(
                "  {:>6} │ {:<19} │ {}\n",
                format!("C{i}").bold(),
                prereq_count_str,
                unlocks_str
            ));
        }

        out.trim_end().to_string()
    }

    pub fn display_graph_panel(title: &str, num_courses: i32, prerequisites: &[Vec<i32>]) {
        let viz = visualize_course_graph(num_courses, prerequisites);
        print_panel(title, &viz, Color::Yellow);
    }

    /// Structural Invariant Validator for Topological Sorting:
    /// Because multiple valid orders can exist for a single DAG, this validator
    /// dynamically verifies:
    /// 1. If a cycle was expected, the observed order must be empty `[]`.
    /// 2. If a valid DAG was expected, the observed order must have length `n`,
    ///    contain all courses `0..n` without duplicates, AND for every edge `[a, b]`,
    ///    the prerequisite `b` MUST appear before course `a` in the sequence!
    pub fn validate_topological_order(
        num_courses: i32,
        prerequisites: &[Vec<i32>],
        observed: &[i32],
        is_cycle_expected: bool,
    ) -> Result<(), String> {
        let n = num_courses as usize;

        if is_cycle_expected {
            if observed.is_empty() {
                return Ok(());
            } else {
                return Err(format!(
                    "Graph contains a circular cycle/deadlock; expected empty `[]`, but observed non-empty sequence: {:?}",
                    observed
                ));
            }
        }

        // Expected valid DAG
        if observed.len() != n {
            return Err(format!(
                "Expected a complete permutation of {} courses, but observed length {}",
                n,
                observed.len()
            ));
        }

        let mut pos = vec![usize::MAX; n];
        for (idx, &course) in observed.iter().enumerate() {
            if course < 0 || course as usize >= n {
                return Err(format!(
                    "Observed invalid course ID {} outside range 0..{}",
                    course, n
                ));
            }
            let c = course as usize;
            if pos[c] != usize::MAX {
                return Err(format!(
                    "Duplicate course ID {} detected in topological sequence",
                    c
                ));
            }
            pos[c] = idx;
        }

        // Validate all prerequisite constraints: pos[b] < pos[a]
        for edge in prerequisites {
            let course = edge[0] as usize;
            let prereq = edge[1] as usize;
            if pos[prereq] >= pos[course] {
                return Err(format!(
                    "Prerequisite order violated! Course {} (at index {}) was taken BEFORE its prerequisite Course {} (at index {})",
                    course, pos[course], prereq, pos[prereq]
                ));
            }
        }

        Ok(())
    }
}

// ==============================================================================
// 🧠 SECTION 3: LEARNER WORKSPACE (SACRED LAW — IMPLEMENTATION STUB)
// ==============================================================================

pub struct Solution;

impl Solution {
    /// Returns any valid topological ordering of courses.
    /// If there is a cycle/deadlock making it impossible to finish all courses,
    /// returns an empty vector `vec![]`.
    ///
    /// # Implementation Invariants to Honor (Kahn's Topological Order):
    /// 1. Build directed adjacency `adj: Vec<Vec<usize>>` where `[a, b]` creates `b ──► a`.
    /// 2. Build `in_degree: Vec<usize>` counting incoming prerequisites for each course `a`.
    /// 3. Seed `wave_queue: VecDeque<usize>` with all courses having `in_degree[i] == 0`.
    /// 4. Allocate `order: Vec<i32> = Vec::with_capacity(n)`.
    /// 5. Loop while `let Some(u) = wave_queue.pop_front()`:
    ///    - Push `u as i32` into `order`.
    ///    - For each dependent `&v in &adj[u]`: decrement `in_degree[v] -= 1`.
    ///      If `in_degree[v] == 0`, push `v` into `wave_queue`!
    /// 6. If `order.len() == n`, return `order`; otherwise return `vec![]`.
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        // TODO: Implement Kahn's Algorithm sequence collection for Course Schedule II

        // we got edge list !! first have to maintain adjacency list for adjacency[prerequisite] = course
        // also create in_degree vector for that in_degree[u] count how many prerequisite required
        // to unlock course ?
        // maintain completed_count to figure out how many of the courses getting in_degree of
        // prerequisite to 0 if any completed < num_courses means there is few courses could not be

        // adjacency list
        let mut adj_vec: Vec<Vec<usize>> = vec![vec![]; num_courses as usize];
        // how many got unlocked
        let mut completed: i32 = 0;
        // maintain individual prerequisites of any particular course
        let mut in_degree: Vec<usize> = vec![0; num_courses as usize];

        // topological order of getting unlocked of cources
        let mut topological_order: Vec<i32> = vec![];

        // wave queue containing unlocked courses (in_degree == 0)
        let mut wave_queue: VecDeque<usize> = VecDeque::new();

        for bucket in prerequisites.iter() {
            let course = bucket[0];
            let prequisite = bucket[1];

            // that means (prerequisite -> course)
            // increment in_degree[course] of that course

            adj_vec[prequisite as usize].push(course as usize);
            in_degree[course as usize] += 1;
        }

        // grab the starters those got filled in the wave !!

        for (inx, degree) in in_degree.iter().enumerate() {
            if in_degree[inx] == 0 {
                wave_queue.push_back(inx);
            }
        }

        // may be all courses are locked in dead lock
        if wave_queue.is_empty() {
            return vec![];
        }

        // now main kahns Algorithm

        while !wave_queue.is_empty() {
            for _ in 0..wave_queue.len() {
                let preq = wave_queue.pop_front().unwrap();
                topological_order.push(preq as i32);
                completed += 1;

                // now grab the course which that preq could unlock or degreement the prerequisite
                // from each course which that prerequisite was in_degree

                for nxt_cource in &adj_vec[preq] {
                    in_degree[*nxt_cource] -= 1;
                    if in_degree[*nxt_cource] == 0 {
                        wave_queue.push_back(*nxt_cource);
                    }
                }
            }
        }
        // return the order of unlocking courses if all the courses got unlocked truely

        if completed == num_courses {
            topological_order
        } else {
            vec![]
        }
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

#[derive(Clone)]
struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    num_courses: i32,
    prerequisites: Vec<Vec<i32>>,
    is_cycle_expected: bool,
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
        "🦀 LeetCode #210: Course Schedule II (Medium / Sequence Linearization)",
        &format!(
            "{}\n{}",
            "Verifying Engine 3: Kahn's In-Degree Linear Topological Order Reconstruction"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 02_lc210_course_schedule_ii`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases: Vec<BenchmarkCase> = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Linear Chain: C0 -> C1 (2 courses)",
            num_courses: 2,
            prerequisites: vec![vec![1, 0]],
            is_cycle_expected: false,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Diamond DAG: 4 courses (Multiple valid topological orders)",
            num_courses: 4,
            prerequisites: vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]],
            is_cycle_expected: false,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Direct 2-Node Circular Deadlock: C0 <-> C1",
            num_courses: 2,
            prerequisites: vec![vec![1, 0], vec![0, 1]],
            is_cycle_expected: true,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Disconnected Components with Zero Prerequisites (3 courses)",
            num_courses: 3,
            prerequisites: vec![],
            is_cycle_expected: false,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "3-Node Cycle Embedded in 5-Course Curriculum",
            num_courses: 5,
            prerequisites: vec![vec![1, 0], vec![2, 1], vec![0, 2], vec![3, 4]],
            is_cycle_expected: true,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Single Solitary Course with Zero Prerequisites (1 course)",
            num_courses: 1,
            prerequisites: vec![],
            is_cycle_expected: false,
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Self-Loop Cycle: C0 requires C0 (1 course)",
            num_courses: 1,
            prerequisites: vec![vec![0, 0]],
            is_cycle_expected: true,
        },
        BenchmarkCase {
            id: "TC-08",
            description: "Broad Tree Fan-Out: 1 Foundation Unlocks 3 Courses",
            num_courses: 4,
            prerequisites: vec![vec![1, 0], vec![2, 0], vec![3, 0]],
            is_cycle_expected: false,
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
            Cell::new("Courses")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Observed Order")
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
        display_graph_panel(
            &format!("🔍 Curriculum Topology — {} ({})", tc.id, tc.description),
            tc.num_courses,
            &tc.prerequisites,
        );

        let prereqs_clone = tc.prerequisites.clone();
        let start_time = std::time::Instant::now();

        println!("  ┌── Learner Debug Stream (println! / dbg!) ──────────────────");
        let result = run_captured(|| Solution::find_order(tc.num_courses, prereqs_clone));
        let elapsed = start_time.elapsed();
        let elapsed_us = elapsed.as_micros();
        println!("  └────────────────────────────────────────────────────────────");

        let input_snapshot = visualize_course_graph(tc.num_courses, &tc.prerequisites);
        let expected_desc = if tc.is_cycle_expected {
            "Empty array `[]` (Deadlock detected)".to_string()
        } else {
            format!(
                "Valid topological permutation of {} courses",
                tc.num_courses
            )
        };

        match result {
            Ok(observed) => {
                let validation = validate_topological_order(
                    tc.num_courses,
                    &tc.prerequisites,
                    &observed,
                    tc.is_cycle_expected,
                );

                match validation {
                    Ok(()) => {
                        passed_count += 1;
                        println!(
                            "  {} {} — Valid Order Verified: {:?} ({} µs)",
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
                            Cell::new(tc.num_courses.to_string()),
                            Cell::new(format!("{:?}", observed)).fg(Color::Green),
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
                            "  {} {} — Validation Failed: {}",
                            "✖ FAILED:".bold().bright_red(),
                            tc.id,
                            err_msg.bold().bright_red()
                        );
                        render_diagnostic_diff(
                            tc.id,
                            tc.description,
                            "Kahn's Topological Order Linearization",
                            &expected_desc,
                            &format!("{:?}", observed),
                            &input_snapshot,
                            Some(&err_msg),
                            None,
                        );
                        summary_table.add_row(vec![
                            Cell::new(tc.id)
                                .fg(Color::Cyan)
                                .add_attribute(Attribute::Bold),
                            Cell::new(tc.description),
                            Cell::new(tc.num_courses.to_string()),
                            Cell::new(format!("Invalid: {:?}", observed)).fg(Color::Red),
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
                    "Kahn's Topological Order Linearization",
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
                    Cell::new(tc.num_courses.to_string()),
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
                "Successfully verified {}/{} test cases in {} µs total.\nAll topological orderings, diamond topologies, and deadlock cycles validated.",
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
