#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ============================================================================
//! Problem: LeetCode #207 — Course Schedule (Medium)
//! Topic / Domain: Topic 07 (Graphs) / Domain 2: Topological Sort & DAG Processing
//!
//! Problem Statement:
//!   There are a total of `num_courses` courses you have to take, labeled from `0`
//!   to `num_courses - 1`. You are given an array `prerequisites` where
//!   `prerequisites[i] = [a_i, b_i]` indicates that you must take course `b_i`
//!   first if you want to take course `a_i`.
//!
//!   For example, the pair `[0, 1]` indicates that to take course `0` you have to
//!   first take course `1`.
//!
//!   Return `true` if you can finish all courses. Otherwise, return `false`.
//!
//! Algorithmic Invariants:
//!   - Directed Edge Invariant: `[a, b]` means course `b` must be completed BEFORE
//!     course `a`. The directed arrow is strictly `b ──► a`.
//!     Therefore: `adj[b].push(a)` and `in_degree[a] += 1`.
//!   - Kahn's In-Degree Seed Priming: Any course with `in_degree[i] == 0` has ZERO
//!     prerequisites and can be taken immediately at $t = 0$. Push all such courses
//!     into a `VecDeque`.
//!   - Prerequisite Unlocking / Peeling: Popping course `u` represents completing it.
//!     For each dependent course `v` in `adj[u]`, decrement its prerequisite count:
//!     `in_degree[v] -= 1`. If `in_degree[v] == 0`, all prerequisites for `v` have
//!     been satisfied! Enqueue `v`.
//!   - Cycle Detection Invariant: If a directed cycle exists (e.g., `0 ──► 1 ──► 0`),
//!     the courses in the cycle will NEVER have their in-degrees drop to 0, and will
//!     NEVER enter the queue. Therefore:
//!     `completed_count == num_courses` $\iff$ Valid DAG (All courses completed).
//!     `completed_count < num_courses` $\iff$ Cycle detected (Deadlock!), return `false`.
//!
//! Rust Ergonomic Mantras Focused Here:
//!   - Flat Arena Representation: Store adjacency as `vec![Vec::<usize>::new(); n]`
//!     and in-degrees as `vec![0usize; n]`. Zero pointers, cache-line contiguous.
//!   - `usize` Normalization: Normalize `num_courses` to `usize` at the function
//!     boundary so all indexing is native without repeated casts.
//!   - Ring Buffer Queue: Use `std::collections::VecDeque<usize>` for $O(1)$ amortized
//!     FIFO pop/push.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 01_lc207_course_schedule
//! Run via Cargo Test Harness:
//!   cargo test --bin 01_lc207_course_schedule -- --nocapture
//! ============================================================================

use std::collections::VecDeque;

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #207 operates directly on primitives and vectors: num_courses: i32, prerequisites: Vec<Vec<i32>>)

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
            Cell::new("Graph Operation").fg(Color::Cyan),
            Cell::new(operation),
        ]);
        table.add_row(vec![
            Cell::new("Expected Feasibility").fg(Color::Green),
            Cell::new(expected).fg(Color::Green),
        ]);
        table.add_row(vec![
            Cell::new("Observed Reality").fg(Color::Red),
            Cell::new(actual).fg(Color::Red),
        ]);
        table.add_row(vec![
            Cell::new("Curriculum Dependency Topology").fg(Color::Blue),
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

pub mod graph_visualizers {
    use super::rich_console::print_panel;
    use comfy_table::Color;
    use owo_colors::OwoColorize;

    /// Renders the course prerequisite dependencies and initial in-degree counts as ASCII.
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
}

// ==============================================================================
// 🧠 SECTION 3: LEARNER WORKSPACE (SACRED LAW — IMPLEMENTATION STUB)
// ==============================================================================

pub struct Solution;

impl Solution {
    /// Returns true if you can finish all courses given prerequisite constraints,
    /// otherwise returns false (indicating a deadlock/circular dependency cycle).
    ///
    /// # Implementation Invariants to Honor (Kahn's In-Degree Algorithm):
    /// 1. Build directed adjacency arena `adj: Vec<Vec<usize>>` where `[a, b]` creates `b ──► a`.
    /// 2. Build `in_degree: Vec<usize>` counting incoming prerequisites for each course `a`.
    /// 3. Seed `wave_queue: VecDeque<usize>` with all courses having `in_degree[i] == 0`.
    /// 4. Loop while `!wave_queue.is_empty()`: pop course `u`, increment `completed += 1`.
    /// 5. For each dependent course `v` in `adj[u]`, decrement `in_degree[v] -= 1`.
    ///    If `in_degree[v] == 0`, all prerequisites are met; push `v` into `wave_queue`!
    /// 6. Return `completed == num_courses as usize`.
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        // TODO: Implement Kahn's In-Degree BFS Algorithm for Directed Cycle Detection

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
            return false;
        }

        // now main kahns Algorithm

        while !wave_queue.is_empty() {
            for _ in 0..wave_queue.len() {
                let preq = wave_queue.pop_front().unwrap();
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

        completed == num_courses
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
    expected: bool,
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
        "🦀 LeetCode #207: Course Schedule (Medium / Foundation)",
        &format!(
            "{}\n{}",
            "Verifying Engine 3: Directed Cycle Detection & Kahn's In-Degree Wave Unlocking"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 01_lc207_course_schedule`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases: Vec<BenchmarkCase> = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Linear Dependency Chain: C0 -> C1 (2 courses)",
            num_courses: 2,
            prerequisites: vec![vec![1, 0]],
            expected: true,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Direct 2-Node Circular Dependency: C0 <-> C1 (Deadlock!)",
            num_courses: 2,
            prerequisites: vec![vec![1, 0], vec![0, 1]],
            expected: false,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Diamond DAG: Multi-Parent Convergence without Cycle (4 courses)",
            num_courses: 4,
            prerequisites: vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]],
            expected: true,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Disconnected Components with Zero Constraints (3 courses)",
            num_courses: 3,
            prerequisites: vec![],
            expected: true,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "3-Node Cycle Embedded in 5-Course Curriculum",
            num_courses: 5,
            prerequisites: vec![vec![1, 0], vec![2, 1], vec![0, 2], vec![3, 4]],
            expected: false,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Self-Loop Cycle: C0 requires C0 (1 course)",
            num_courses: 1,
            prerequisites: vec![vec![0, 0]],
            expected: false,
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Single Solitary Course with Zero Prerequisites (1 course)",
            num_courses: 1,
            prerequisites: vec![],
            expected: true,
        },
        BenchmarkCase {
            id: "TC-08",
            description: "Broad Tree Fan-Out: 1 Foundation Unlocks 3 Advanced Courses",
            num_courses: 4,
            prerequisites: vec![vec![1, 0], vec![2, 0], vec![3, 0]],
            expected: true,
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
        display_graph_panel(
            &format!("🔍 Curriculum Topology — {} ({})", tc.id, tc.description),
            tc.num_courses,
            &tc.prerequisites,
        );

        let prereqs_clone = tc.prerequisites.clone();
        let start_time = std::time::Instant::now();

        println!("  ┌── Learner Debug Stream (println! / dbg!) ──────────────────");
        let result = run_captured(|| Solution::can_finish(tc.num_courses, prereqs_clone));
        let elapsed = start_time.elapsed();
        let elapsed_us = elapsed.as_micros();
        println!("  └────────────────────────────────────────────────────────────");

        let input_snapshot = visualize_course_graph(tc.num_courses, &tc.prerequisites);

        match result {
            Ok(observed) => {
                if observed == tc.expected {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed Feasibility: {} ({} µs)",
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
                        "Mismatch: Expected can_finish = {}, but observed {}",
                        tc.expected, observed
                    );
                    render_diagnostic_diff(
                        tc.id,
                        tc.description,
                        "Kahn's Algorithm In-Degree Cycle Detection",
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
                        Cell::new(tc.num_courses.to_string()),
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
                    "Kahn's Algorithm In-Degree Cycle Detection",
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
                "Successfully verified {}/{} test cases in {} µs total.\nAll DAG linearizations, diamond graphs, and circular deadlock cycles validated.",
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
