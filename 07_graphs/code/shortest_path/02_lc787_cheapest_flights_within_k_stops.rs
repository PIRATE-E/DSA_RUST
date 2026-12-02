#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANTS & RUST ERGONOMIC MANTRAS
//! ============================================================================
//! Problem:   LeetCode #787 — Cheapest Flights Within K Stops (Medium)
//! Domain:    Topic 07 (Graphs) / Domain 3: Shortest Path (Engine 4B Variant)
//! Target:    https://leetcode.com/problems/cheapest-flights-within-k-stops/
//!
//! Problem Statement:
//!   There are `n` cities connected by some number of flights. You are given
//!   an array `flights` where `flights[i] = [from_i, to_i, price_i]` indicates
//!   a **directed** flight from city `from_i` to city `to_i` costing `price_i`.
//!
//!   You are also given three integers `src`, `dst`, and `k`. Return the
//!   **cheapest price** from `src` to `dst` with **at most `k` intermediate
//!   stops**. If there is no such route within `k` stops, return **`-1`**.
//!
//! Constraints:
//!   - 1 <= n <= 100
//!   - 0 <= flights.len() <= (n * (n - 1) / 2)
//!   - flights[i].len() == 3
//!   - 0 <= from_i, to_i < n    <-- NOTE: 0-INDEXED NODE LABELS (`0..n`)!
//!   - from_i != to_i
//!   - 1 <= price_i <= 10_000
//!   - No duplicate flights between the same ordered pair.
//!   - 0 <= src, dst, k < n, src != dst
//!
//! Complexity Targets (Two Classic Approaches):
//!   - Approach A — Bounded Bellman-Ford (`k + 1` rounds, edge-list native):
//!     - Time:  O((K + 1) * E)   — Run `k + 1` rounds reading `prev_dist` into `next_dist`!
//!     - Space: O(V)             — Two flat `Vec<i32>` buffers of size `n` (no `adj` needed!).
//!   - Approach B — State-Space Dijkstra / Stops-Bounded PQ:
//!     - Time:  O(E * K log(V*K)) or pruned O(E log V) tracking `min_stops[node]`
//!     - Space: O(V + E)
//!
//! Core Algorithmic Invariants:
//!   1. Stops vs. Flights Off-By-One Law (`k` Stops == `k + 1` Edges!):
//!      `0` intermediate stops (`k = 0`) allows **1 direct flight** (`src -> dst`).
//!      `k` stops allows **`k + 1` edges total**.
//!   2. Why Plain 1D-`dist[node]` Dijkstra FAILS (`TC-04`):
//!      In `#743`, only cost mattered. Here, a cheaper path to node `u` might use
//!      MORE stops and get blocked before reaching `dst` — while a slightly
//!      pricier path with FEWER stops could still legally reach `dst`!
//!   3. Why In-Place Bellman-Ford Mutating 1 Array FAILS (`TC-05`):
//!      When running `k + 1` relaxation passes, relaxing edge `u -> v` MUST read
//!      from a frozen snapshot (`prev_dist[u]`) and write to `next_dist[v]`.
//!      Mutating one array in place lets a chain jump multiple stops in 1 round!
//!
//! Rust Ergonomics & Hidden Traps:
//!   - 0-Indexed Cities (`0..n`): Unlike `#743` (`1..=n`), cities start at `0`!
//!     Allocate `vec![i32::MAX; n as usize]` (exact `n`, NOT `n + 1`).
//!   - Infinity Addition Overflow (`dist[u] + price`):
//!     In Bellman-Ford, `dist[u]` CAN be `i32::MAX` (`INF`)! Check
//!     `if prev_dist[u] != i32::MAX` BEFORE computing `prev_dist[u] + price`
//!     so debug-mode Rust never panics on integer overflow!
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 02_lc787_cheapest_flights_within_k_stops
//! ============================================================================

// ==============================================================================
// 📦 SECTION 1: DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// WHAT: LC #787 passes `n`, `flights: Vec<Vec<i32>>`, `src`, `dst`, `k` directly
//       and returns `i32` — no custom node struct required.
// WHY:  Writing your logic directly inside Section 3 keeps your `Solution`
//       100% ready to copy-paste straight into LeetCode.

// ==============================================================================
// 🛠️ SECTION 2: RICH TUI DIAGNOSTICS, VISUALIZERS & INVARIANT VALIDATORS
// ==============================================================================

use std::{cmp::Reverse, collections::BinaryHeap};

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
                Cell::new("Flight Network Snapshot")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

pub mod flight_visualizers {
    use owo_colors::OwoColorize;
    use std::collections::BTreeMap;

    /// Renders directed weighted flight routes grouped by city (`0..n`), flagging `src` and `dst`.
    pub fn visualize_flight_graph(
        n: i32,
        flights: &[Vec<i32>],
        src: i32,
        dst: i32,
        k: i32,
    ) -> String {
        let max_edges = k + 1;
        let mut out = String::new();
        out.push_str(&format!(
            "  Cities: {} (0..{}) | Start: {} -> Goal: {} | Max Stops k = {} (<= {} flights)\n",
            n.bold().cyan(),
            n - 1,
            src.bold().bright_green(),
            dst.bold().bright_yellow(),
            k.bold().bright_magenta(),
            max_edges.bold().bright_magenta()
        ));

        if flights.is_empty() {
            out.push_str("  (Zero flights available)");
            return out;
        }

        let mut grouped: BTreeMap<i32, Vec<(i32, i32)>> = BTreeMap::new();
        for f in flights {
            if f.len() == 3 {
                grouped.entry(f[0]).or_default().push((f[1], f[2]));
            }
        }

        if n > 12 || flights.len() > 24 {
            let preview: Vec<String> = flights
                .iter()
                .take(8)
                .map(|f| format!("{}──(${})──►{}", f[0], f[2], f[1]))
                .collect();
            out.push_str(&format!(
                "  (Large N={n}, E={} flight network; sample legs: [{} ...])",
                flights.len(),
                preview.join(", ").cyan()
            ));
            return out;
        }

        out.push_str("  Outgoing Flights:\n");
        for city in 0..n {
            let badge = if city == src {
                format!("C{city} ★SRC").bold().bright_green().to_string()
            } else if city == dst {
                format!("C{city} 🎯DST").bold().bright_yellow().to_string()
            } else {
                format!("C{city}      ").bold().cyan().to_string()
            };

            let routes = match grouped.get(&city) {
                Some(legs) => legs
                    .iter()
                    .map(|(to, price)| format!("──(${price})──► C{to}"))
                    .collect::<Vec<_>>()
                    .join(" ,  "),
                None => "(no outgoing flights)".dimmed().to_string(),
            };
            out.push_str(&format!("    {badge} │ {routes}\n"));
        }

        out.trim_end().to_string()
    }

    /// Validates output invariants & spotlights the two classic LC #787 bugs (`TC-04` and `TC-05`).
    pub fn validate_flight_invariants(actual: i32, expected: i32) -> Result<(), String> {
        if actual == i32::MAX {
            return Err(
                "Returned `i32::MAX` (INF)! When destination stays unreachable within `k` stops, convert `INF` to `-1`.".to_string(),
            );
        }
        if actual < -1 {
            return Err(format!(
                "Impossible price `{actual}`! Cheapest price must be `-1` (unreachable) or >= 0."
            ));
        }
        if actual != expected {
            if expected == -1 && actual > 0 {
                return Err(format!(
                    "Found a route of cost `{actual}` that violates `<= k` stops! Did you forget to clone/snapshot `prev_dist` per Bellman-Ford pass (or off-by-one `k` vs `k + 1` edges)?"
                ));
            }
            return Err(format!(
                "Cheapest flight mismatch: expected `{expected}`, observed `{actual}` (check if naive 1D `dist[node]` Dijkstra blocked a more-expensive/fewer-stops path!)."
            ));
        }
        Ok(())
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (SACRED ZONE — WRITE YOUR LOGIC HERE)
// ==============================================================================
//
// Architectural Focus (Sharpened in Phase 1 & Phase 2 Before Coding!):
//   - Cities are 0-indexed (`0..n`).
//   - At most `k` intermediate stops means at most **`k + 1` flight edges**!
//   - Notice BOTH:
//       * Plain 1D `dist[node]` Dijkstra breaks here (see `TC-04`).
//       * Mutating a single `dist` array in place during `k + 1` Bellman-Ford
//         passes breaks here too (see `TC-05`).
//
// ==============================================================================

pub struct Solution;

impl Solution {
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        // we could have used sorted tuple of (stops, cost, node) and
        // then we could you used classic graph BFS wave_queue because the
        // flights would be sorted based on stop and each stop got (weight = 1)
        // so the moment we reached target it is the least stop taken so far
        // but -- we woould dijkstra tuple of (cost, stops, node) in heap

        // return cheapest flight from src -> dst where the stops should not cross k
        // and cost is min

        let mut cheapest_flight_cost = -1; // if we didnt found any in defined constraint of stops (k)

        // k = 1 means (start -> 1st_stop -> target) 2 hops !! to reach target

        // adjacency list ! directed weighted graph (cost,node)
        let mut adj_vec: Vec<Vec<(usize, i32)>> = vec![vec![]; n as usize];
        for bucket in flights.iter() {
            let u = bucket[0] as usize;
            let v = bucket[1] as usize;
            let cost = bucket[2];

            adj_vec[u].push((v, cost));
        }

        // todo list min cost picker of (cost,stop,node)
        let mut cheap_flight_min_heap: BinaryHeap<Reverse<(i32, usize, usize)>> = BinaryHeap::new();

        // score board tracker to track the stops taken so far to reach current node u
        let mut score_stop_min_count_tracker = vec![usize::MAX; n as usize];

        cheap_flight_min_heap.push(Reverse((0, 0, src as usize)));
        while !cheap_flight_min_heap.is_empty() {
            let cheapest_u = cheap_flight_min_heap.pop().unwrap().0;

            // if the cheapest_u is dst it means we have been reached in valid stops
            if cheapest_u.2 == dst as usize {
                return cheapest_u.0;
            }

            // now if the stops taken of (current node) got
            // is either > k(invalid) or >= recorded min stop of that particular (current node)
            //
            if cheapest_u.1 > k as usize
                || cheapest_u.1 >= score_stop_min_count_tracker[cheapest_u.2]
            {
                // that means if even same stop count occurred but heap sorted based on then cost
                // it got ignored because there was already same stop sitting here in
                // score_stop_min_count_tracker
                continue;
            }

            // that means this is the cheapest least stop path to reach (current node (u))

            score_stop_min_count_tracker[cheapest_u.2] = cheapest_u.1;

            // relaxations up on neighbours explore them and fill into heap or
            // score_stop_min_count_tracker if (stops_taken + 1) is valid and least path for that
            // (neighbour node (v))

            for neigh_v in &adj_vec[cheapest_u.2] {
                cheap_flight_min_heap.push(Reverse((
                    (cheapest_u.0 + neigh_v.1),
                    (cheapest_u.1 + 1),
                    neigh_v.0,
                )));
            }
        }

        cheapest_flight_cost
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    operations_trace: &'static str,
    n: i32,
    flights: Vec<Vec<i32>>,
    src: i32,
    dst: i32,
    k: i32,
    expected: i32,
}

fn build_hub_stress_flights(n: i32) -> Vec<Vec<i32>> {
    let mut flights = Vec::new();
    // Cheap 1-dollar local hops (needs 99 edges -> useless under k = 5 stops!)
    for u in 0..(n - 1) {
        flights.push(vec![u, u + 1, 1]);
    }
    // Hub Track A (5 intermediate stops = 6 flights): 0->20->40->60->80->90->99 = $600
    let track_a = [
        (0, 20, 100),
        (20, 40, 100),
        (40, 60, 100),
        (60, 80, 100),
        (80, 90, 100),
        (90, 99, 100),
    ];
    for (u, v, w) in track_a {
        flights.push(vec![u, v, w]);
    }
    // Hub Track B (2 stops = 3 flights): 0->50->75->99 = $700
    for (u, v, w) in [(0, 50, 350), (50, 75, 200), (75, 99, 150)] {
        flights.push(vec![u, v, w]);
    }
    // Direct non-stop flight (0 stops): 0->99 = $2000
    flights.push(vec![0, 99, 2000]);
    flights
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use flight_visualizers::*;
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #787: Cheapest Flights Within K Stops (Medium · Engine 4B)",
        &format!(
            "{}\n{}",
            "Verifying Stop-Bounded Shortest Path (k Stops = k + 1 Edges, Snapshot / State Discipline)"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 02_lc787_cheapest_flights_within_k_stops`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "LC Example 1 (Cycle + 1-Stop Constraint Eliminates Cheap 2-Stop Path)",
            operations_trace: "0->1->2->3 costs 400 (2 stops > k=1); valid 0->1->3 = 700",
            n: 4,
            flights: vec![
                vec![0, 1, 100],
                vec![1, 2, 100],
                vec![2, 0, 100],
                vec![1, 3, 600],
                vec![2, 3, 200],
            ],
            src: 0,
            dst: 3,
            k: 1,
            expected: 700,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "LC Example 2 (1-Stop Detour Beats Expensive Direct Flight)",
            operations_trace: "0->1->2 (200, 1 stop) beats direct 0->2 (500, 0 stops)",
            n: 3,
            flights: vec![vec![0, 1, 100], vec![1, 2, 100], vec![0, 2, 500]],
            src: 0,
            dst: 2,
            k: 1,
            expected: 200,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "LC Example 3 (Zero Stops k = 0 -> Direct Flight Only Boundary)",
            operations_trace: "k=0 allows strictly 1 edge: must take direct 0->2 = 500",
            n: 3,
            flights: vec![vec![0, 1, 100], vec![1, 2, 100], vec![0, 2, 500]],
            src: 0,
            dst: 2,
            k: 0,
            expected: 500,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Dijkstra Killer Case (Cheaper 1-Stop Path to Mid-Node Runs Out of Stops!)",
            operations_trace: "0->3->1 (cost 4, 1 stop) CANNOT beat 0->1 (cost 5, 0 stops) for 2-stop 0->1->4->2 = 7!",
            n: 5,
            flights: vec![
                vec![0, 1, 5],
                vec![1, 2, 5],
                vec![0, 3, 2],
                vec![3, 1, 2],
                vec![1, 4, 1],
                vec![4, 2, 1],
            ],
            src: 0,
            dst: 2,
            k: 2,
            expected: 7,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Bellman-Ford Cascade Trap (In-Place Mutation Fails Here!)",
            operations_trace: "0->1->2->3 takes 2 stops > k=1; mutating 1 dist vec leaks past k=1!",
            n: 4,
            flights: vec![vec![0, 1, 1], vec![1, 2, 1], vec![2, 3, 1]],
            src: 0,
            dst: 3,
            k: 1,
            expected: -1,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Disconnected Target Boundary (No Route Exists)",
            operations_trace: "0->1 only, dst=2 has no incoming edge -> -1",
            n: 3,
            flights: vec![vec![0, 1, 100]],
            src: 0,
            dst: 2,
            k: 1,
            expected: -1,
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Scale Stress Test (N = 100 Cities, Cheap Local Hops vs Hub Track k = 5)",
            operations_trace: "Cheap 1-dollar chain needs 98 stops; optimal <=5-stop hub track = 600",
            n: 100,
            flights: build_hub_stress_flights(100),
            src: 0,
            dst: 99,
            k: 5,
            expected: 600,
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
            Cell::new("Flight / Stop Trace")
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

        let input_snapshot = visualize_flight_graph(tc.n, &tc.flights, tc.src, tc.dst, tc.k);
        print_panel(
            &format!("🔍 Flight Graph — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let flights_clone = tc.flights.clone();
        let exec_res = run_captured(|| {
            Solution::find_cheapest_price(tc.n, flights_clone, tc.src, tc.dst, tc.k)
        });
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_flight_invariants(actual, tc.expected);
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
        "📊 LC #787 BENCHMARK EXECUTION SUMMARY"
            .bold()
            .bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — Stop-Bounded Shortest Path Mastery Verified!",
            &format!(
                "{}",
                format!("🎉 ALL {passed_count}/{total_count} LC #787 BENCHMARK TESTS PASSED!")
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
