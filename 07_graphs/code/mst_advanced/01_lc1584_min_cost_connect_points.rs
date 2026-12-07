#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANTS & RUST ERGONOMIC MANTRAS
//! ============================================================================
//! Problem:   LeetCode #1584 — Min Cost to Connect All Points (Medium)
//! Domain:    Topic 07 (Graphs) / Domain 5: MST & Advanced (Engine 4C-1 Boss!)
//! Target:    https://leetcode.com/problems/min-cost-to-connect-all-points/
//!
//! Problem Statement:
//!   You are given an array `points` representing integer coordinates of `n`
//!   points on a 2D plane, where `points[i] = [xi, yi]`.
//!
//!   The cost of connecting two points `[xi, yi]` and `[xj, yj]` is the
//!   **Manhattan distance** between them:
//!       `cost(i, j) = |xi - xj| + |yi - yj|`
//!
//!   Return the **minimum total cost** to make ALL points connected (there is
//!   exact 1 simple path between any two points — a Minimum Spanning Tree!).
//!
//! Constraints:
//!   - 1 <= points.len() <= 1000
//!   - -10^6 <= xi, yi <= 10^6
//!   - All pairs (xi, yi) are distinct.
//!
//! Complexity Targets (Two Classic Engine 4C-1 Paths):
//!   - Path A — Kruskal's MST (Engine 4A `UnionFind` + Edge Sort):
//!     - Generate all N*(N-1)/2 edges `(dist, i, j)` (`~500k` at `N=1000`),
//!       `sort_unstable_by_key`, unite via `UnionFind`, stop at `n - 1` edges!
//!     - Time:  O(N^2 log N)   |   Space: O(N^2)
//!   - Path B — Prim's MST (Engine 4B `BinaryHeap<Reverse>` OR Lazy O(N^2) Prim):
//!     - Grow 1 connected crystal from `point 0` picking cheapest single edge
//!       to any unvisited point!
//!     - Time:  O(N^2) / O(N^2 log N)   |   Space: O(N) (Zero 500k edge vec!)
//!
//! Core Algorithmic Invariants:
//!   1. Hidden Graph Structure (Implicit Complete Graph):
//!      Unlike earlier graph problems, LeetCode gives NO `edges` list! Every
//!      pair `(i, j)` with `j > i` is an implicit undirected weighted edge.
//!   2. MST Requires Strictly `N - 1` Edges & Zero Cycles:
//!      If `n <= 1`, return `0` immediately (`0` wires needed to connect 1 point!).
//!   3. Single-Wire Cost Law (Prim vs. Dijkstra):
//!      In Prim's, push `(edge_weight, node)` — NEVER `curr_cost + edge_weight`!
//!      We minimize total wiring cost across all points, NOT distance from root 0.
//!
//! Rust Ergonomics & Hidden Rules:
//!   - Pure Distance Without Underflow: Use `(p1[0] - p2[0]).abs() + (p1[1] - p2[1]).abs()`
//!     (max diff = `2 * 10^6`, sum <= `4 * 10^6`, safe inside `i32`!) or
//!     `p1[0].abs_diff(p2[0]) + p1[1].abs_diff(p2[1])` for `u32`.
//!   - Zero-Allocation Edge Sort (Kruskal): `edges.sort_unstable_by_key(|e| e.0);`
//!     sorts flat `(i32, usize, usize)` tuples in-place.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 01_lc1584_min_cost_connect_points
//! ============================================================================

// ==============================================================================
// 📦 SECTION 1: DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// WHAT: LC #1584 passes `points: Vec<Vec<i32>>` directly and returns `i32`.
// WHY:  Keeping Section 1 clean lets you implement either Kruskal (with your
//       own `UnionFind` from Engine 4A) or Prim (`BinaryHeap<Reverse>` / `min_edge`)
//       right inside Section 3 so it pastes cleanly into LeetCode.

// ==============================================================================
// 🛠️ SECTION 2: RICH TUI DIAGNOSTICS, VISUALIZERS & INVARIANT VALIDATORS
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

    /// Captures exact panic message, file:line:col, and source-code window.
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

    /// Reads the `.rs` file around `target_line` and builds a 5-line highlighted snippet.
    pub fn extract_source_window(file_path: &str, target_line: u32) -> String {
        let Ok(content) = fs::read_to_string(file_path) else {
            return format!("  (Source file `{file_path}` unavailable)");
        };
        let lines: Vec<&str> = content.lines().collect();
        let idx = (target_line as usize).saturating_sub(1);
        let start = idx.saturating_sub(2);
        let end = (idx + 3).min(lines.len());

        let mut out = String::new();
        for (i, code) in lines.iter().enumerate().take(end).skip(start) {
            let line_no = i + 1;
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

    /// Installs a silent panic hook recording crash location and source snippet.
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

    /// Renders a UTF-8 rounded-corner panel via `comfy_table`.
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

    /// Produces a colored inline diff between Expected and Observed strings using `similar`.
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

    /// Renders a structured failure diagnostic panel with diff, invariant alert, and source crash window.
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
            Cell::new("Failing Input / Scenario")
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
                Cell::new("Point Cloud & Pairwise Cost Snapshot")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

pub mod mst_visualizers {
    use owo_colors::OwoColorize;

    /// Renders 2D points and the implicit complete-graph Manhattan distance table.
    pub fn visualize_point_cloud(points: &[Vec<i32>]) -> String {
        let n = points.len();
        let total_pairs = n.saturating_mul(n.saturating_sub(1)) / 2;
        let needed_edges = n.saturating_sub(1);

        let mut out = String::new();
        out.push_str(&format!(
            "  Points (N): {} | Implicit Complete Pairs: {} | MST Target Edges (N - 1): {}\n",
            n.bold().cyan(),
            total_pairs.bold().yellow(),
            needed_edges.bold().bright_green()
        ));

        if n > 8 {
            let sample: Vec<String> = points
                .iter()
                .take(6)
                .enumerate()
                .map(|(i, p)| format!("P{i}=({},{})", p[0], p[1]))
                .collect();
            out.push_str(&format!(
                "  (Large N={n} dense cloud; first points: [{} ...])",
                sample.join(", ").cyan()
            ));
            return out;
        }

        for (i, p) in points.iter().enumerate() {
            out.push_str(&format!(
                "    {} = ({}, {})\n",
                format!("P{i}").bold().cyan(),
                p[0],
                p[1]
            ));
        }

        if n > 1 {
            out.push_str("  Pairwise Manhattan Costs (j > i):\n");
            let mut pairs = Vec::new();
            for i in 0..n {
                for j in (i + 1)..n {
                    let d =
                        (points[i][0] - points[j][0]).abs() + (points[i][1] - points[j][1]).abs();
                    pairs.push(format!("P{i}──({d})──P{j}"));
                }
            }
            out.push_str(&format!("    {}", pairs.join(" ,  ").dimmed()));
        } else {
            out.push_str("    (Single point — 0 connecting wires needed)");
        }

        out.trim_end().to_string()
    }

    /// Validates MST cost invariants and catches classic Prim/Kruskal mistakes.
    pub fn validate_mst_invariants(
        points: &[Vec<i32>],
        actual: i32,
        expected: i32,
    ) -> Result<(), String> {
        let n = points.len();
        if actual < 0 {
            return Err(format!(
                "Negative total cost `{actual}`! Manhattan distances |dx| + |dy| are always >= 0."
            ));
        }
        if n <= 1 && actual != 0 {
            return Err(format!(
                "With `n = {n}` point, 0 edges are needed (`n - 1 = 0`), so total cost MUST be 0 (got {actual})."
            ));
        }
        if actual != expected {
            if actual > expected {
                return Err(format!(
                    "Total cost `{actual}` is too high (expected `{expected}`)! Did you: (1) use Dijkstra cumulative `curr + w` instead of single-wire `w` in Prim? (2) forget to stop at `n - 1` edges or skip cycles? (3) forget to sort edges?"
                ));
            }
            return Err(format!(
                "Total cost `{actual}` is LOWER than true MST `{expected}` — check that you connected ALL {n} points (exact `n - 1` edges, not fewer) and used Manhattan distance |x1-x2| + |y1-y2|."
            ));
        }
        Ok(())
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (SACRED ZONE — WRITE YOUR LOGIC HERE)
// ==============================================================================
//
// Architectural Choice (Engine 4C-1 — Both Kruskal AND Prim Work Cleanly!):
//
//   Option A — Kruskal's MST (Reuses Engine 4A `UnionFind`):
//     1. Build all pairwise edges `(manhattan_dist, i, j)` for `j > i`.
//     2. `edges.sort_unstable_by_key(|e| e.0);`
//     3. Loop `(cost, u, v)` in sorted order: if `uf.union(u, v)` merges two
//        groups (`true`), add `cost` and stop as soon as `edges_used == n - 1`!
//
//   Option B — Prim's MST (Reuses Engine 4B Min-Heap OR O(N^2) Cut Array):
//     1. Start at point `0` (`visited[0] = true`).
//     2. Always pick the CHEAPEST single wire `(weight, next_node)` reaching
//        an UNVISITED point (NOT cumulative distance from `0`!).
//     3. Add `weight` to `total_cost`, mark `visited[next_node] = true`,
//        and repeat until all `n` points are connected!
//
// ==============================================================================

pub struct Solution;

pub struct UnionFind {
    pub parent: Vec<i32>,
    pub rank: Vec<usize>,
    pub count: usize,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        let parent: Vec<i32> = (0..size as i32).collect();
        let rank: Vec<usize> = vec![0; size];
        let count: usize = size;

        Self {
            parent,
            rank,
            count,
        }
    }

    #[inline]
    fn find(&mut self, u: i32) -> i32 {
        if self.parent[u as usize] == u {
            u
        } else {
            let boss_of_u = self.find(self.parent[u as usize]);
            self.parent[u as usize] = boss_of_u;
            boss_of_u
        }
    }

    #[inline]
    fn union(&mut self, u: i32, v: i32) -> bool {
        // if their boss is same return false means that
        // is cycled causing edge !!

        let boss_of_u = self.find(u);
        let boss_of_v = self.find(v);

        if boss_of_u == boss_of_v {
            return false;
        }

        if self.rank[boss_of_u as usize] < self.rank[boss_of_v as usize] {
            self.parent[boss_of_u as usize] = boss_of_v;
        } else if self.rank[boss_of_v as usize] < self.rank[boss_of_u as usize] {
            self.parent[boss_of_v as usize] = boss_of_u;
        } else if self.rank[boss_of_u as usize] == self.rank[boss_of_v as usize] {
            self.parent[boss_of_v as usize] = boss_of_u;
            self.rank[boss_of_u as usize] += 1;
        }
        self.count -= 1;
        true
    }
}

impl Solution {
    pub fn min_cost_connect_points(mut points: Vec<Vec<i32>>) -> i32 {
        // MST archetype !! (min cost would be required to connect all points)

        // which means min cost in cover (E = v - 1)

        // Even Graph is Dense we would use
        // :Kruskal
        // total points that can be connected for 1 way atleast :- [N * (n-1) / 2]
        // 1000 * (999) / 2 ~= 5,00,000 edges !!

        // Kruskal = (Sorting + DSU)

        let mut total_min_cost: i32 = 0;

        // cost = |xj - xi| + |yj - yi|
        // build edges list first !!

        //                  (cost, x,y)

        let n = points.len();
        let mut edges: Vec<(i32, i32, i32)> = Vec::with_capacity(n * n - 1 / 2);

        // now build
        // triangle
        //
        //     P0     P1     P2     P3     P4
        //    ┌──────┬──────┬──────┬──────┬──────┐
        //P0  │  \   │  ★   │  ★   │  ★   │  ★   │  ──► 4 wires from P0
        //    ├──────┼──────┼──────┼──────┼──────┤
        //P1  │  dup │  \   │  ★   │  ★   │  ★   │  ──► 3 new wires from P1
        //    ├──────┼──────┼──────┼──────┼──────┤
        //P2  │  dup │  dup │  \   │  ★   │  ★   │  ──► 2 new wires from P2
        //    ├──────┼──────┼──────┼──────┼──────┤
        //P3  │  dup │  dup │  dup │  \   │  ★   │  ──► 1 new wire from P3
        //    ├──────┼──────┼──────┼──────┼──────┤
        //P4  │  dup │  dup │  dup │  dup │  \   │  ──► 0 new wires from P4
        //    └──────┴──────┴──────┴──────┴──────┘
        //
        //
        // where we have to connect one way only !!
        // so (0 -> 1) but not count (0 -> 0) or (1 -> 0 again !)
        //
        for i in (0..n) {
            for j in (i + 1..n) {
                let x = (points[j][0] - points[i][0]);
                let y = (points[j][1] - points[i][1]);

                edges.push(((x.abs() + y.abs()), i as i32, j as i32));
            }
        }

        // sort based on cost
        edges.sort_unstable_by_key(|edge| edge.0);

        // main Kruskal Algorithm
        // used : sorting to pick cheapest edge based of (cost)
        //      : DSU to pick the non cyclic valid edges to connect with !!

        let mut cycle_detector: UnionFind = UnionFind::new(n);
        let mut total_edge_used: usize = 0;
        for edge in &edges {
            if !cycle_detector.union(edge.1, edge.2) {
                continue;
            }
            total_min_cost += edge.0;
            total_edge_used += 1;

            // because on (E = V -1) all the V (points are connected)

            if total_edge_used == n - 1 {
                break;
            }
        }

        total_min_cost
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    operations_trace: &'static str,
    points: Vec<Vec<i32>>,
    expected: i32,
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use mst_visualizers::*;
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #1584: Min Cost to Connect All Points (Medium · Engine 4C-1 MST)",
        &format!(
            "{}\n{}",
            "Verifying Manhattan Distance Implicit Graph, MST Selection & (N - 1)-Edge Invariant"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 01_lc1584_min_cost_connect_points`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let stress_points: Vec<Vec<i32>> = (0..1000).map(|i| vec![i, 0]).collect();

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "LC Example 1 (5 Points: Classic Manhattan MST)",
            operations_trace: "Edges [0,0]-[2,2](4) + [2,2]-[5,2](3) + [5,2]-[7,0](4) + [2,2]-[3,10](9) = 20",
            points: vec![vec![0, 0], vec![2, 2], vec![3, 10], vec![5, 2], vec![7, 0]],
            expected: 20,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "LC Example 2 (3 Points With Negative Coordinates)",
            operations_trace: "[-2,5]-[-4,1](6) + [3,12]-[-2,5](12) = 18",
            points: vec![vec![3, 12], vec![-2, 5], vec![-4, 1]],
            expected: 18,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Minimum Boundary (Single Point N = 1 -> 0 Wires)",
            operations_trace: "n=1, n-1=0 edges -> cost MUST be 0",
            points: vec![vec![0, 0]],
            expected: 0,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Dijkstra vs. MST Triangle Trap (Total Sum vs. Individual Path)",
            operations_trace: "P0(0,0), P1(10,0), P2(9,0): Dijkstra gives 19 (10+9); MST gives 10 (9+1)!",
            points: vec![vec![0, 0], vec![10, 0], vec![9, 0]],
            expected: 10,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Unit Square (4 Symmetry Ties + Cycle Avoidance)",
            operations_trace: "4 corners of 1x1 square: 3 edges of cost 1 = 3 (4th edge closes cycle!)",
            points: vec![vec![0, 0], vec![0, 1], vec![1, 0], vec![1, 1]],
            expected: 3,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Large Coordinate Span (-10^6 to +10^6 Bridge)",
            operations_trace: "(-1e6,-1e6) -- (0,0) -- (1e6,1e6) => 2_000_000 + 2_000_000 = 4_000_000",
            points: vec![
                vec![-1_000_000, -1_000_000],
                vec![0, 0],
                vec![1_000_000, 1_000_000],
            ],
            expected: 4_000_000,
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Scale Stress Test (N = 1000 Max Constraint -> 499,500 Implicit Edges!)",
            operations_trace: "1000 collinear points (0,0)..(999,0): 999 unit steps -> MST = 999",
            points: stress_points,
            expected: 999,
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
            Cell::new("MST Wiring Trace")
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

        let input_snapshot = visualize_point_cloud(&tc.points);
        print_panel(
            &format!("🔍 Point Cloud — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let pts_clone = tc.points.clone();
        let exec_res = run_captured(|| Solution::min_cost_connect_points(pts_clone));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_mst_invariants(&tc.points, actual, tc.expected);
                let is_match = actual == tc.expected && inv_res.is_ok();

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        format!("{actual}").bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(tc.operations_trace),
                        Cell::new(format!("CORRECT ({actual})")).fg(Color::Green),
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
                        &format!("{}", tc.expected),
                        &format!("{actual}"),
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
                        Cell::new(format!("FAIL (got {actual}, exp {})", tc.expected))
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
                    &format!("{}", tc.expected),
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

    println!(
        "\n{}",
        "📊 LC #1584 BENCHMARK EXECUTION SUMMARY"
            .bold()
            .bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — Engine 4C-1 MST Boss Mastery Verified!",
            &format!(
                "{}",
                format!("🎉 ALL {passed_count}/{total_count} LC #1584 BENCHMARK TESTS PASSED!")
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

// ==============================================================================
// 🚪 SECTION 5: CLI ENTRYPOINT
// ==============================================================================

fn main() -> std::process::ExitCode {
    if run_benchmark_tests() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
