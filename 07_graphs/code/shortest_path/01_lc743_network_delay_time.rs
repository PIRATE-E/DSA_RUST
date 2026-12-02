#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, INVARIANTS & RUST ERGONOMIC MANTRAS
//! ============================================================================
//! Problem:   LeetCode #743 — Network Delay Time (Medium)
//! Domain:    Topic 07 (Graphs) / Domain 3: Shortest Path (Chapter 4B: Dijkstra)
//! Target:    https://leetcode.com/problems/network-delay-time/
//!
//! Problem Statement:
//!   You are given a network of `n` nodes labeled from **`1` to `n`**.
//!   You are also given `times`, a list of **directed** travel times as
//!   `times[i] = [ui, vi, wi]`, where `ui` is the source node, `vi` is the
//!   target node, and `wi` is the time it takes for a signal to travel from
//!   `ui` to `vi`.
//!
//!   We send a signal from a given node `k`. Return the **minimum time** it
//!   takes for **all the `n` nodes** to receive the signal. If it is impossible
//!   for all `n` nodes to receive the signal, return **`-1`**.
//!
//! Constraints:
//!   - 1 <= k <= n <= 100
//!   - 1 <= times.len() <= 6000  (Note: local boundary TC-04 also tests n = 1, empty times)
//!   - times[i].len() == 3
//!   - 1 <= ui, vi <= n          <-- NOTE: 1-INDEXED NODE LABELS!
//!   - ui != vi
//!   - 0 <= wi <= 100            <-- NOTE: Weight CAN be 0 (never < 0)!
//!   - All pairs (ui, vi) are unique.
//!
//! Complexity Targets:
//!   - Time:  O((V + E) log V)   — Dijkstra with `BinaryHeap<Reverse<(i32, usize)>>`
//!   - Space: O(V + E)           — Directed adjacency list `Vec<Vec<(usize, i32)>>`
//!     + `dist` ledger (`O(V)`) + lazy-deletion heap (`<= E`).
//!
//! Core Algorithmic Invariants:
//!   1. Directed Edge List (`u -> v` ONLY):
//!      `times[i] = [u, v, w]` is one-way! Do NOT push `(u, w)` into `adj[v]`.
//!   2. Cost-First Heap Tuple Ordering (`Reverse<(cost, node)>`):
//!      Rust compares tuples left-to-right! Putting `cost` FIRST makes the
//!      Min-Heap always pop the unsettled node with the smallest cumulative time.
//!   3. Edge Relaxation + Lazy Deletion:
//!      - Never mark `visited` on push! Keep `dist` initialized to `i32::MAX`.
//!      - Only push `(next_cost, v)` if `next_cost < dist[v]`.
//!      - Immediately skip stale heap receipts on pop: `if cost > dist[u] { continue; }`.
//!   4. Broadcast Finish Time = `max` Over All `1..=n` (NOT `sum`!):
//!      Signals travel in parallel across branches; total delay is the **latest**
//!      arrival time among nodes `1..=n`. If any node `1..=n` remains `i32::MAX`,
//!      return `-1`.
//!
//! Rust Ergonomics & Traps to Watch:
//!   - 1-Indexed Trap (`dist[0]` Poison!): If you allocate `vec![i32::MAX; n + 1]`,
//!     index `0` stays `i32::MAX`! Never run `dist.iter().max()` on the whole
//!     slice — slice `dist[1..]` (or shift inputs `u - 1` into `0..n`)!
//!   - Overflow Defense: When adding `cost + w`, either check `dist[u] != i32::MAX`
//!     or use `cost` directly from the popped tuple (already finite!).
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 01_lc743_network_delay_time
//! ============================================================================

// ==============================================================================
// 📦 SECTION 1: DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// WHAT: LC #743 passes `times: Vec<Vec<i32>>`, `n: i32`, and `k: i32`, returning
//       `i32` directly — no LeetCode custom Node struct exists.
// WHY:  Writing your own weighted adjacency list + `BinaryHeap<Reverse<...>>`
//       inside Section 3 keeps your code 100% paste-ready for LeetCode.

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
                Cell::new("Weighted Network Snapshot")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

pub mod network_visualizers {
    use owo_colors::OwoColorize;
    use std::collections::BTreeMap;

    /// Renders directed weighted edges grouped by source node (`u ──(w)──► v`).
    pub fn visualize_weighted_network(times: &[Vec<i32>], n: i32, k: i32) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "  Nodes: {} (1..={n}) | Start Signal Source k = {} | Directed Edges: {}\n",
            n.bold().cyan(),
            k.bold().bright_green(),
            times.len().bold().yellow()
        ));

        if times.is_empty() {
            out.push_str("  (Zero edges — only source node `k` receives signal at t = 0)");
            return out;
        }

        let mut grouped: BTreeMap<i32, Vec<(i32, i32)>> = BTreeMap::new();
        for edge in times {
            if edge.len() == 3 {
                grouped.entry(edge[0]).or_default().push((edge[1], edge[2]));
            }
        }

        if n > 12 || times.len() > 20 {
            let preview: Vec<String> = times
                .iter()
                .take(8)
                .map(|e| format!("{}──({})──►{}", e[0], e[2], e[1]))
                .collect();
            out.push_str(&format!(
                "  (Large N={n}, E={} directed network; first edges: [{} ...])",
                times.len(),
                preview.join(", ").cyan()
            ));
            return out;
        }

        out.push_str("  Directed Outgoing Channels:\n");
        for node in 1..=n {
            let tag = if node == k {
                format!("N{node} ★SRC").bold().bright_green().to_string()
            } else {
                format!("N{node}     ").bold().cyan().to_string()
            };

            let routes = match grouped.get(&node) {
                Some(nbrs) => nbrs
                    .iter()
                    .map(|(v, w)| format!("──({w})──► N{v}"))
                    .collect::<Vec<_>>()
                    .join(" ,  "),
                None => "(no outgoing edges — sink)".dimmed().to_string(),
            };
            out.push_str(&format!("    {tag} │ {routes}\n"));
        }

        out.trim_end().to_string()
    }

    /// Validates domain bounds & structural invariants for LC #743 outputs.
    pub fn validate_delay_invariants(n: i32, actual: i32, expected: i32) -> Result<(), String> {
        if actual == i32::MAX {
            return Err(
                "Returned `i32::MAX` (INF)! Remember: if ANY node 1..=n stays unreachable (`INF`), you MUST return `-1` — and ignore unused `dist[0]` when 1-indexed!".to_string(),
            );
        }
        if actual < -1 {
            return Err(format!(
                "Impossible delay `{actual}`! Network delay must be `-1` (unreachable) or `>= 0`."
            ));
        }
        if n == 1 && actual != 0 {
            return Err(format!(
                "With `n = 1`, source `k = 1` already holds the signal at `t = 0` -> expected 0, got {actual}."
            ));
        }
        if actual != expected {
            if actual == -1 && expected >= 0 {
                return Err(format!(
                    "Returned `-1` (unreachable) when expected delay is `{expected}`! Check two things: (1) did you check `dist[0]` (`INF`) by mistake on a `n + 1` array? (2) did you treat directed `[u, v, w]` as 1-way `adj[u].push((v, w))`?"
                ));
            }
            return Err(format!(
                "Signal delay mismatch: expected `{expected}`, observed `{actual}` (did a stale heap receipt overwrite `dist`, or did you return sum instead of max?)."
            ));
        }
        Ok(())
    }
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (SACRED ZONE — WRITE YOUR LOGIC HERE)
// ==============================================================================
//
// Architectural Blueprint (First Principles -> Engine 4B Dijkstra):
//
// 1. Build the Directed Weighted Adjacency List:
//    - Nodes are `1..=n` (either allocate `n + 1` buckets OR subtract `1` on ingest).
//    - Each bucket stores `(neighbor_node, travel_time)`: `Vec<Vec<(usize, i32)>>`.
//    - Push ONE-WAY ONLY: `adj[u].push((v, w))`.
//
// 2. Initialize Best-Time Ledger (`dist`) & Min-Heap Frontier:
//    - `dist` starts at `i32::MAX` (`INF`) for every node, EXCEPT `dist[k] = 0`.
//    - `BinaryHeap<Reverse<(i32, usize)>>`: ALWAYS put `time_so_far` FIRST in the
//      tuple `(time, node)` so Rust orders the heap by smallest cumulative delay!
//    - Seed the heap with `Reverse((0, k as usize))`.
//
// 3. Pop -> Lazy Deletion Check -> Relax Neighbors:
//    - `while let Some(Reverse((curr_time, u))) = pq.pop()`:
//        a) Stale receipt guard: `if curr_time > dist[u] { continue; }`
//        b) For each `&(v, weight)` in `&adj[u]`:
//             `let next_time = curr_time + weight;`
//             `if next_time < dist[v] { dist[v] = next_time; pq.push(Reverse((next_time, v))); }`
//
// 4. Read Network Broadcast Finish Time (Over `1..=n` ONLY!):
//    - Take the MAXIMUM arrival time across nodes `1..=n` (NOT `dist[0]`!).
//    - If any node in `1..=n` is still `i32::MAX` (never reached), return `-1`.
//
// ==============================================================================

pub struct Solution;

impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        // dijkstra could be implement here because of weighted + directed graph start -> Target
        // and also (weight >= 0) mentioned in the Constraints
        // but 1-based index nodes are from 1..=n
        // we have to return min time taken to reach start(k) -> target(all nodes (n))
        let mut time_taken = -1; // if we couldn't reached to all nodes from start

        //times = edge list
        //n = total nodes
        //k = starting point

        // build adjacency list for 1-indexes based
        // [
        // [0->(1,20ms)]
        // [1->(2,60ms)]
        // ]
        let mut adj_vec: Vec<Vec<(usize, i32)>> = vec![vec![]; n as usize + 1];
        for bucket in times.iter() {
            let u = bucket[0] as usize;
            let v = bucket[1] as usize;
            let cost_u_to_v = bucket[2];

            // graph is directed
            adj_vec[u].push((v, cost_u_to_v));
        }

        // to-do list which weight so far is cheapest?
        // sort based on cheapest total cost (d + w)
        let mut scheduler_min_heap: BinaryHeap<Reverse<(i32, usize)>> = BinaryHeap::new();

        // score board initialized with infinite expect k (because at starting latency is 0)
        // others got infinite means we would put most cheapest only (infinite -> cheapest latency)
        let mut score_dist: Vec<i32> = vec![i32::MAX; n as usize + 1];
        score_dist[k as usize] = 0; // start node is always at latency time = 0

        // main dijkstra Algorithm loop

        scheduler_min_heap.push(Reverse((0, k as usize)));

        while !scheduler_min_heap.is_empty() {
            let cheapest_u = scheduler_min_heap.pop().unwrap().0;

            // what if it comes later after already cheapest exists because of min heap of same node(u)?
            // stale guard

            // if cost of u > distance[u] // that  means this is even more heavy cost than recorded
            if cheapest_u.0 > score_dist[cheapest_u.1] {
                continue;
            }

            // relaxation (checks all neighbor nodes (v) of u) so we can push them
            // just like BFS neighbor exploring based on spread from (u) to (v)
            // relaxation => reaching towards target (v) from lowering costs (inf -> cheapest)

            for neib_v in &adj_vec[cheapest_u.1] {
                // we would only push that neighbor node (v) in heap
                // if it got really cheapest latency (d + w) < dist[v]
                // other wise omit to push it !!
                // and that's why min heap could not tells us we would query score_dist !!

                if (cheapest_u.0 + neib_v.1) < score_dist[neib_v.0] {
                    // the current total cost is cheapest to reach (u -> v)
                    // from explored neighbor list of u

                    score_dist[neib_v.0] = cheapest_u.0 + neib_v.1; // update new score_dist for cheapest path
                    scheduler_min_heap.push(Reverse(((cheapest_u.0 + neib_v.1), neib_v.0)));
                }
            }
        }

        // now we have to find the max time latency taken to reach from k to all nodes (n)

        // skip 0 because it would be always max (1-based index leaves it as max)
        time_taken = *score_dist.iter().skip(1).max().unwrap();
        if time_taken == i32::MAX {
            -1
        } else {
            time_taken
        }
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    operations_trace: &'static str,
    times: Vec<Vec<i32>>,
    n: i32,
    k: i32,
    expected: i32,
}

fn build_dense_weighted_network(n: i32) -> Vec<Vec<i32>> {
    // True shortest distance from node 1 to node m is always `2 * (m - 1)` -> max at m=n is `2 * (n - 1)`.
    let mut times = Vec::new();
    for u in 1..n {
        // Primary spine: u -> u + 1 costs 2
        times.push(vec![u, u + 1, 2]);
        // Slower forward detours that try to tempt greedy BFS!
        if u + 3 <= n {
            times.push(vec![u, u + 3, 8]); // 8 > 3*2=6
        }
        if u + 7 <= n {
            times.push(vec![u, u + 7, 20]); // 20 > 7*2=14
        }
        // Backwards cycle edge u+1 -> u with small weight 1 (never improves already-settled u!)
        times.push(vec![u + 1, u, 1]);
    }
    times
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use network_visualizers::*;
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #743: Network Delay Time (Medium · Domain 3 Chapter 4B Dijkstra)",
        &format!(
            "{}\n{}",
            "Verifying Weighted Directed Adjacency Lists, Min-Heap Relaxation & Stale Guards"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 01_lc743_network_delay_time`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "LC Example 1 (Parallel Broadcast Fan-Out + Chain)",
            operations_trace: "k=2: 2->1 (1), 2->3 (1) -> 3->4 (2); max(0,1,1,2) = 2",
            times: vec![vec![2, 1, 1], vec![2, 3, 1], vec![3, 4, 1]],
            n: 4,
            k: 2,
            expected: 2,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "LC Example 2 (Two-Node Simple Directed Hop)",
            operations_trace: "k=1: 1->2 (cost 1) -> max = 1",
            times: vec![vec![1, 2, 1]],
            n: 2,
            k: 1,
            expected: 1,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "LC Example 3 (Directed Dead-End / Unreachable Node)",
            operations_trace: "k=2, edge is 1->2 only (NOT 2->1!) -> node 1 stays INF -> -1",
            times: vec![vec![1, 2, 1]],
            n: 2,
            k: 2,
            expected: -1,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Minimum Boundary (Single Node N = 1, Zero Edges)",
            operations_trace: "n=1, k=1, empty times -> signal already at k at t=0 -> 0",
            times: vec![],
            n: 1,
            k: 1,
            expected: 0,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Dijkstra Detour vs Greedy BFS + Stale Heap Receipt Trap",
            operations_trace: "1->3 (10) pushed early, beaten by 1->2 (1) -> 2->3 (2)=3 -> 3->4 (1)=4!",
            times: vec![vec![1, 2, 1], vec![2, 3, 2], vec![1, 3, 10], vec![3, 4, 1]],
            n: 4,
            k: 1,
            expected: 4,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Zero-Weight Edges + Directed Cycle Survival",
            operations_trace: "1->2 (0), 2->3 (0), 3->1 (5 cycle), 2->4 (3) -> max = 3 without looping",
            times: vec![vec![1, 2, 0], vec![2, 3, 0], vec![3, 1, 5], vec![2, 4, 3]],
            n: 4,
            k: 1,
            expected: 3,
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Scale Stress Test (N = 100 Max Constraint + Detours & Back-Edges)",
            operations_trace: "100 nodes, ~390 weighted directed/cyclic edges -> spine max = 198",
            times: build_dense_weighted_network(100),
            n: 100,
            k: 1,
            expected: 198,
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
            Cell::new("Network / Relaxation Trace")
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

        let input_snapshot = visualize_weighted_network(&tc.times, tc.n, tc.k);
        print_panel(
            &format!("🔍 Network State — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let times_clone = tc.times.clone();
        let exec_res = run_captured(|| Solution::network_delay_time(times_clone, tc.n, tc.k));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_delay_invariants(tc.n, actual, tc.expected);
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
        "📊 LC #743 BENCHMARK EXECUTION SUMMARY"
            .bold()
            .bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — Chapter 4B Dijkstra Mastery Verified!",
            &format!(
                "{}",
                format!("🎉 ALL {passed_count}/{total_count} LC #743 BENCHMARK TESTS PASSED!")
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
