#![allow(unused)]
//! ============================================================================
//! SECTION 0 — SCRATCH LAB HEADER, DSU INVARIANTS & RUST ERGONOMIC NOTES
//! ============================================================================
//! Lab: Scratch-Build Disjoint Set Union (Union-Find / DSU) in Rust
//! Topic / Domain: Topic 07 (Graphs) / Domain 4: Union-Find (Chapter 4A)
//!
//! Why Build DSU From Scratch?
//!   Unlike `BinaryHeap<T>` (built into `std::collections`), Rust's standard
//!   library has NO built-in `UnionFind` struct. Every DSU problem (#547, #684,
//!   #1319, #721) and Kruskal's MST (#1584) expects you to craft this clean,
//!   zero-allocation 40-line struct fluently from first principles.
//!
//! Core Invariants to Honor:
//!   1. Identity Initialization (`new(n)`):
//!      - `parent = (0..n).collect()` (every element starts as its own root boss).
//!      - `rank = vec![0; n]` (every singleton tree starts with rank / height 0).
//!      - `count = n` (live count of disjoint components).
//!   2. Representative Root Law:
//!      - Node `r` is the root of its group IF AND ONLY IF `self.parent[r] == r`.
//!   3. Path Compression (`find(&mut self, mut x: usize) -> usize`):
//!      - Walk upward until `self.parent[root] == root`.
//!      - Compress every node along that climbed chain so `self.parent[node] = root`.
//!      - Flattens trees directly to depth <= 1 so future lookups run in ~O(1)!
//!   4. Union by Rank (`union(&mut self, x: usize, y: usize) -> bool`):
//!      - Find both roots sequentially (`let rx = self.find(x); let ry = self.find(y);`).
//!      - If `rx == ry`, they are ALREADY in the same group (cycle / redundant edge!)
//!        ──► return `false` WITHOUT modifying `rank` or decrementing `count`!
//!      - Otherwise attach the LOWER-rank root under the HIGHER-rank root.
//!      - Increment `rank` by 1 ONLY when `rank[rx] == rank[ry]`.
//!      - Decrement `self.count -= 1` and return `true`.
//!   5. Equivalence Query (`connected(&mut self, x: usize, y: usize) -> bool`):
//!      - Sequential `find` comparison: `self.find(x) == self.find(y)`.
//!
//! Rust Systems & Ergonomic Rules Focused Here:
//!   - `&mut self` on `find()` and `connected()`: Path compression writes shortcuts
//!     into `self.parent`, so lookups are mutating methods!
//!   - Sequential Borrow Rule (`E0499` Defense): Bind `let rx = self.find(x);`
//!     and `let ry = self.find(y);` in separate statements before comparing.
//!   - Iterative Two-Pass Compression: Zero recursion stack means 100,000-node
//!     chains never trigger stack overflow.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 01_scratch_dsu
//! ============================================================================

use std::time::Instant;

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnionFind {
    pub(crate) parent: Vec<usize>,
    pub(crate) rank: Vec<u32>,
    pub(crate) count: usize,
}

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
                    "     {:>4} │ {}\n",
                    line_no.dimmed(),
                    code.dimmed()
                ));
            }
        }
        out
    }

    pub fn install_panic_hook() {
        panic::set_hook(Box::new(|info| {
            let message = if let Some(s) = info.payload().downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "Explicit panic or todo!() reached".to_string()
            };

            let (file, line, col) = if let Some(loc) = info.location() {
                (loc.file().to_string(), loc.line(), loc.column())
            } else {
                ("unknown".to_string(), 0, 0)
            };

            let source_window = extract_source_window(&file, line);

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
        let result = panic::catch_unwind(AssertUnwindSafe(f));
        match result {
            Ok(val) => Ok(val),
            Err(_) => {
                let diag = LAST_CRASH.with(|cell| cell.borrow_mut().take());
                Err(diag.unwrap_or_else(|| CrashDiagnostic {
                    message: "Unknown panic without location".to_string(),
                    file: "unknown".to_string(),
                    line: 0,
                    col: 0,
                    source_window: "  (No source available)".to_string(),
                }))
            }
        }
    }

    pub fn print_panel(title: &str, content: &str, border_color: Color) {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic);

        table.set_header(vec![
            Cell::new(title)
                .fg(border_color)
                .add_attribute(Attribute::Bold),
        ]);
        table.add_row(vec![Cell::new(content)]);
        println!("{table}");
    }

    pub fn render_diagnostic_diff(
        test_id: &str,
        test_desc: &str,
        expected_desc: &str,
        observed_desc: &str,
        state_snapshot: &str,
        error_context: Option<&str>,
        crash: Option<&CrashDiagnostic>,
    ) {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic);

        table.set_header(vec![
            Cell::new(format!("🚨 DIAGNOSTIC FAILURE PANEL — {test_id}"))
                .fg(Color::Red)
                .add_attribute(Attribute::Bold),
        ]);

        table.add_row(vec![Cell::new(format!(
            "{} {}",
            "Test Description:".bold(),
            test_desc.yellow()
        ))]);

        table.add_row(vec![Cell::new(format!(
            "{}\n{}",
            "DSU Parent Forest & Rank Snapshot:".bold().cyan(),
            state_snapshot
        ))]);

        let diff = TextDiff::from_lines(expected_desc, observed_desc);
        let mut diff_str = String::new();
        for change in diff.iter_all_changes() {
            let sign = match change.tag() {
                ChangeTag::Delete => "- ".red().to_string(),
                ChangeTag::Insert => "+ ".green().to_string(),
                ChangeTag::Equal => "  ".dimmed().to_string(),
            };
            diff_str.push_str(&format!("{}{}", sign, change.value()));
        }

        table.add_row(vec![Cell::new(format!(
            "{} (Green = Expected, Red = Observed):\n{}",
            "Verification Result Diff".bold().bright_magenta(),
            diff_str.trim_end()
        ))]);

        if let Some(err) = error_context {
            table.add_row(vec![Cell::new(format!(
                "{} {}",
                "Structural Invariant Violation:".bold().bright_red(),
                err.bright_yellow()
            ))]);
        }

        if let Some(c) = crash {
            table.add_row(vec![Cell::new(format!(
                "{} {}\nLocation: {}:{}:{}\n\nSource Crash Window:\n{}",
                "Runtime Crash:".bold().bright_red(),
                c.message.bold().bright_white(),
                c.file.dimmed(),
                c.line.yellow(),
                c.col.yellow(),
                c.source_window
            ))]);
        }

        println!("\n{table}\n");
    }
}

pub mod dsu_visualizers {
    use super::UnionFind;
    use owo_colors::OwoColorize;
    use std::collections::BTreeMap;

    fn trace_root_read_only(parent: &[usize], mut x: usize) -> Option<usize> {
        let n = parent.len();
        if x >= n {
            return None;
        }
        let mut steps = 0;
        while parent[x] != x {
            x = parent[x];
            steps += 1;
            if x >= n || steps > n {
                return None; // Broken bounds or illegal parent cycle
            }
        }
        Some(x)
    }

    /// Renders `UnionFind` parent pointers, ranks, and grouped clusters cleanly.
    pub fn visualize_dsu_state(uf: &UnionFind) -> String {
        let n = uf.parent.len();
        let mut out = String::new();
        out.push_str(&format!(
            "  Nodes (N): {} | Reported Disjoint Count: {}\n",
            n.bold().cyan(),
            uf.count.bold().yellow()
        ));

        if n == 0 {
            out.push_str("  (Empty UnionFind — 0 nodes)");
            return out;
        }
        if n > 24 {
            let root_count = (0..n).filter(|&i| uf.parent.get(i) == Some(&i)).count();
            let max_rank = uf.rank.iter().copied().max().unwrap_or(0);
            out.push_str(&format!(
                "  (Large N={n} forest summary: actual_roots={root_count}, max_rank={max_rank})"
            ));
            return out;
        }

        out.push_str("  ─────────────────────────────────────────────────────────────\n");
        out.push_str("  Node │ Parent │ Rank │ Role / Link\n");
        out.push_str("  ─────┼────────┼──────┼───────────────────────────────────────\n");

        let mut clusters: BTreeMap<usize, Vec<usize>> = BTreeMap::new();

        for i in 0..n {
            let p = uf.parent[i];
            let r = uf.rank.get(i).copied().unwrap_or(0);
            let role = if p == i {
                format!("[ROOT ★ of Group {i}]")
                    .bold()
                    .bright_green()
                    .to_string()
            } else {
                format!("──► points to Parent {p}").cyan().to_string()
            };

            out.push_str(&format!(
                "  {:>4} │ {:>6} │ {:>4} │ {}\n",
                format!("N{i}").bold(),
                p,
                r,
                role
            ));

            if let Some(root) = trace_root_read_only(&uf.parent, i) {
                clusters.entry(root).or_default().push(i);
            }
        }

        out.push_str("  ─────────────────────────────────────────────────────────────\n");
        out.push_str("  Disjoint Clusters:\n");
        for (root, members) in &clusters {
            let list: Vec<String> = members.iter().map(|m| m.to_string()).collect();
            out.push_str(&format!(
                "    Root {}: {{{}}}\n",
                root.bold().bright_green(),
                list.join(", ").cyan()
            ));
        }

        out.trim_end().to_string()
    }

    /// Validates internal structural invariants of `UnionFind`.
    pub fn validate_dsu_invariants(uf: &UnionFind, expected_count: usize) -> Result<(), String> {
        let n = uf.parent.len();
        if uf.rank.len() != n {
            return Err(format!(
                "`parent.len()` ({n}) != `rank.len()` ({})!",
                uf.rank.len()
            ));
        }

        let mut actual_roots = 0usize;
        for i in 0..n {
            if uf.parent[i] >= n {
                return Err(format!(
                    "Out-of-bounds parent pointer: `parent[{i}] = {}` (valid 0..{n})",
                    uf.parent[i]
                ));
            }
            if uf.parent[i] == i {
                actual_roots += 1;
            }
            if trace_root_read_only(&uf.parent, i).is_none() {
                return Err(format!(
                    "Cycle detected in `parent` pointers starting from node {i}! `parent` must form rooted trees, never cycles."
                ));
            }
        }

        if uf.count != actual_roots {
            return Err(format!(
                "Component count drift! `uf.count()` reports {}, but parent array has {actual_roots} actual roots (did a failed union decrement count?).",
                uf.count
            ));
        }

        if uf.count != expected_count {
            return Err(format!(
                "Disjoint group count mismatch! Expected {expected_count}, observed {}.",
                uf.count
            ));
        }

        Ok(())
    }

    /// Verifies that Path Compression flattened all queried nodes straight to `root`.
    pub fn verify_path_compression(
        uf: &UnionFind,
        probed_nodes: &[usize],
        root: usize,
    ) -> Result<(), String> {
        for &node in probed_nodes {
            if uf.parent[node] != root {
                return Err(format!(
                    "Path Compression NOT applied to node {node}! After `find`, `parent[{node}]` is still {}, expected direct shortcut to root {root}.",
                    uf.parent[node]
                ));
            }
        }
        Ok(())
    }
}

// ==============================================================================
// 🧠 SECTION 3: LEARNER WORKSPACE (SACRED LAW — IMPLEMENT ALL METHODS BELOW)
// ==============================================================================

impl UnionFind {
    /// Initializes `n` isolated singleton sets (`0..n`), each as its own root with rank `0`.
    pub fn new(n: usize) -> Self {
        // init DSU for 0 edges (because edges would be streamed)
        // with the each nodes being boss of them selfs that means !!

        // every one is boss of itself
        let parent = (0..n).collect::<Vec<usize>>();
        // every child -> boss is currently at height of 0 (because every on boss of himselfs)
        let rank: Vec<u32> = vec![0; n];
        // components -> islands (un connected remained nodes those got boss of them selfs)
        let components = n;

        Self {
            parent,
            rank,
            count: components,
        }
    }

    /// Returns the live number of disjoint sets/components.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Returns the representative root of `x`'s set and applies Path Compression.
    ///
    /// Note: Takes `&mut self` because Path Compression rewires parent pointers
    /// along the lookup path directly to `root`.
    pub fn find(&mut self, mut x: usize) -> usize {
        // find the boss of (x) condition upto
        // find(x) != x;
        //

        if self.parent[x] == x {
            return x;
        }
        let boss_of_x = self.find(self.parent[x]); // go on top 
        self.parent[x] = boss_of_x; // replace the boss of x with top boss
        boss_of_x
    }

    /// Merges the sets containing `x` and `y` using Union by Rank.
    ///
    /// Returns `true` if `x` and `y` belonged to different sets and were merged;
    /// returns `false` if they were already in the same set (undirected cycle!).
    pub fn union(&mut self, x: usize, y: usize) -> bool {
        // find the boss of (x and y)

        let boss_of_x = self.find(x);
        let boss_of_y = self.find(y);

        if boss_of_x == boss_of_y {
            // cycle they were already related in same tree or graph group !!
            return false;
        }

        // now because they are different group they sould merge based on the rank decision tree
        if self.rank[boss_of_x] > self.rank[boss_of_y] {
            self.parent[boss_of_y] = boss_of_x;
        } else if self.rank[boss_of_y] > self.rank[boss_of_x] {
            self.parent[boss_of_x] = boss_of_y;
        } else if self.rank[boss_of_x] == self.rank[boss_of_y] {
            self.parent[boss_of_y] = boss_of_x;
            self.rank[boss_of_x] += 1;
        }
        // because now the groups being merged we have to update the islands !!
        self.count -= 1;
        true
    }

    /// Returns `true` if `x` and `y` belong to the exact same disjoint set.
    pub fn connected(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin 01_scratch_dsu`)
// ==============================================================================

struct DrillOutcome {
    uf: UnionFind,
    expected_count: usize,
    expected_desc: String,
    observed_desc: String,
    failure_reason: Option<String>,
}

struct ScratchDrillCase {
    id: &'static str,
    description: &'static str,
    trace_summary: &'static str,
    run_fn: fn() -> DrillOutcome,
}

pub fn run_benchmark() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use dsu_visualizers::*;
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 Scratch Lab: Disjoint Set Union (Union-Find / DSU) From First Principles",
        &format!(
            "{}\n{}\n{}",
            "Topic 07 (Graphs) / Chapter 4A — Building `struct UnionFind` Before Solving LC #547 & #684"
                .bold()
                .cyan(),
            "Verifying: Identity Init, Path Compression Flattening, Union by Rank, Cycle Rejection, & O(alpha(N)) Scaling."
                .dimmed(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 01_scratch_dsu`)".dimmed()
        ),
        Color::Cyan,
    );

    let cases: Vec<ScratchDrillCase> = vec![
        ScratchDrillCase {
            id: "TC-01",
            description: "Identity Initialization (n = 5 singletons)",
            trace_summary: "new(5) -> count()==5, each find(i)==i, connected(0,1)==false",
            run_fn: || {
                let mut uf = UnionFind::new(5);
                let mut obs = Vec::new();
                for i in 0..5 {
                    let r = uf.find(i);
                    if r != i {
                        return DrillOutcome {
                            uf,
                            expected_count: 5,
                            expected_desc: format!("find({i}) == {i}"),
                            observed_desc: format!("find({i}) == {r}"),
                            failure_reason: Some("Initial node must be its own root".to_string()),
                        };
                    }
                    obs.push(r);
                }
                if uf.connected(0, 1) {
                    return DrillOutcome {
                        uf,
                        expected_count: 5,
                        expected_desc: "connected(0, 1) == false".to_string(),
                        observed_desc: "connected(0, 1) == true".to_string(),
                        failure_reason: Some(
                            "Disconnected singletons reported connected".to_string(),
                        ),
                    };
                }
                let ok_msg = format!("roots={obs:?}, count={}", uf.count());
                DrillOutcome {
                    uf,
                    expected_count: 5,
                    expected_desc: ok_msg.clone(),
                    observed_desc: ok_msg,
                    failure_reason: None,
                }
            },
        },
        ScratchDrillCase {
            id: "TC-02",
            description: "Basic Merges & Transitive Equivalence",
            trace_summary: "union(0,1), union(1,2), union(3,4) -> count=2, connected(0,2)=true",
            run_fn: || {
                let mut uf = UnionFind::new(5);
                let m1 = uf.union(0, 1);
                let m2 = uf.union(1, 2);
                let m3 = uf.union(3, 4);
                let c02 = uf.connected(0, 2);
                let c03 = uf.connected(0, 3);
                let exp = "merges=[true, true, true], c02=true, c03=false, count=2".to_string();
                let act = format!(
                    "merges=[{m1}, {m2}, {m3}], c02={c02}, c03={c03}, count={}",
                    uf.count()
                );
                let fail = (act != exp)
                    .then(|| "Basic union or transitive connectivity failed".to_string());
                DrillOutcome {
                    uf,
                    expected_count: 2,
                    expected_desc: exp,
                    observed_desc: act,
                    failure_reason: fail,
                }
            },
        },
        ScratchDrillCase {
            id: "TC-03",
            description: "Cycle Rejection & Self-Union Count Guard",
            trace_summary: "union(0,1), union(1,2), union(0,2)->false, union(1,1)->false, count=1",
            run_fn: || {
                let mut uf = UnionFind::new(3);
                let m1 = uf.union(0, 1);
                let m2 = uf.union(1, 2);
                let cyc = uf.union(0, 2);
                let self_u = uf.union(1, 1);
                let exp = "m1=true, m2=true, cycle=false, self=false, count=1".to_string();
                let act = format!(
                    "m1={m1}, m2={m2}, cycle={cyc}, self={self_u}, count={}",
                    uf.count()
                );
                let fail = (act != exp).then(|| {
                    "Failed union (already connected / cycle) must return `false` and NOT decrement `count`!".to_string()
                });
                DrillOutcome {
                    uf,
                    expected_count: 1,
                    expected_desc: exp,
                    observed_desc: act,
                    failure_reason: fail,
                }
            },
        },
        ScratchDrillCase {
            id: "TC-04",
            description: "Union by Rank Height Preservation",
            trace_summary: "rank-1 {0,1} + rank-0 {2} keeps max_rank=1; + rank-1 {3,4} -> max_rank=2",
            run_fn: || {
                let mut uf = UnionFind::new(5);
                uf.union(0, 1); // rank of root becomes 1
                uf.union(0, 2); // singleton rank 0 joins rank 1 -> max rank MUST stay 1!
                let rank_after_small = *uf.rank.iter().max().unwrap_or(&0);
                uf.union(3, 4); // rank 1
                uf.union(0, 3); // equal ranks (1 == 1) -> max rank increments to 2!
                let rank_after_equal = *uf.rank.iter().max().unwrap_or(&0);

                let exp =
                    "max_rank_after_singleton=1, max_rank_after_equal_merge=2, count=1".to_string();
                let act = format!(
                    "max_rank_after_singleton={rank_after_small}, max_rank_after_equal_merge={rank_after_equal}, count={}",
                    uf.count()
                );
                let fail = (act != exp).then(|| {
                    "Union by Rank violation! Attaching smaller tree must NOT increase rank; equal-rank merge increases winner's rank by 1.".to_string()
                });
                DrillOutcome {
                    uf,
                    expected_count: 1,
                    expected_desc: exp,
                    observed_desc: act,
                    failure_reason: fail,
                }
            },
        },
        ScratchDrillCase {
            id: "TC-05",
            description: "Path Compression Proof (Depth-3 Tree Flattening)",
            trace_summary: "Build 8-node rank-3 tree -> find(7) MUST flatten parent[7] == root",
            run_fn: || {
                let mut uf = UnionFind::new(8);
                uf.union(0, 1);
                uf.union(2, 3);
                uf.union(4, 5);
                uf.union(6, 7);
                uf.union(0, 2);
                uf.union(4, 6);
                uf.union(0, 4);

                let root = uf.find(7);
                if let Err(err) = verify_path_compression(&uf, &[7], root) {
                    return DrillOutcome {
                        uf,
                        expected_count: 1,
                        expected_desc: format!("parent[7] == {root}"),
                        observed_desc: "parent[7] != root (uncompressed path)".to_string(),
                        failure_reason: Some(err),
                    };
                }
                let root3 = uf.find(3);
                if let Err(err) = verify_path_compression(&uf, &[3], root3) {
                    return DrillOutcome {
                        uf,
                        expected_count: 1,
                        expected_desc: format!("parent[3] == {root3}"),
                        observed_desc: "parent[3] != root (uncompressed path)".to_string(),
                        failure_reason: Some(err),
                    };
                }
                let ok_msg = format!(
                    "root={root}, parent[7]={}, parent[3]={}, count=1",
                    uf.parent[7], uf.parent[3]
                );
                DrillOutcome {
                    uf,
                    expected_count: 1,
                    expected_desc: ok_msg.clone(),
                    observed_desc: ok_msg,
                    failure_reason: None,
                }
            },
        },
        ScratchDrillCase {
            id: "TC-06",
            description: "Boundary Cases (n = 1 Single Node & n = 0 Empty)",
            trace_summary: "new(1): find(0)=0, union(0,0)=false, count=1; new(0): count=0",
            run_fn: || {
                let uf0 = UnionFind::new(0);
                let c0 = uf0.count();

                let mut uf1 = UnionFind::new(1);
                let r1 = uf1.find(0);
                let u1 = uf1.union(0, 0);
                let c1 = uf1.count();

                let exp = "n0_count=0, n1_root=0, n1_self_union=false, n1_count=1".to_string();
                let act = format!("n0_count={c0}, n1_root={r1}, n1_self_union={u1}, n1_count={c1}");
                let fail = (act != exp).then(|| "Boundary condition n=0 or n=1 failed".to_string());
                DrillOutcome {
                    uf: uf1,
                    expected_count: 1,
                    expected_desc: exp,
                    observed_desc: act,
                    failure_reason: fail,
                }
            },
        },
        ScratchDrillCase {
            id: "TC-07",
            description: "Scale Stress Test (10,000 Sequential Chain Merges)",
            trace_summary: "Chain 0-1-2-...-9999 -> count()==1, connected(0, 9999)==true",
            run_fn: || {
                let n = 10_000;
                let mut uf = UnionFind::new(n);
                for i in 0..(n - 1) {
                    uf.union(i, i + 1);
                }
                let conn = uf.connected(0, n - 1);
                let cnt = uf.count();
                let exp = "connected(0,9999)=true, count=1".to_string();
                let act = format!("connected(0,9999)={conn}, count={cnt}");
                let fail =
                    (act != exp).then(|| "Large chain connectivity or count failed".to_string());
                DrillOutcome {
                    uf,
                    expected_count: 1,
                    expected_desc: exp,
                    observed_desc: act,
                    failure_reason: fail,
                }
            },
        },
    ];

    let mut summary_table = Table::new();
    summary_table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Drill")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Description")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Operations Trace")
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
        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = Instant::now();
        let exec_res = run_captured(tc.run_fn);
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(outcome) => {
                let dsu_snap = visualize_dsu_state(&outcome.uf);
                let inv_res = validate_dsu_invariants(&outcome.uf, outcome.expected_count);
                let err_ctx = outcome.failure_reason.or_else(|| inv_res.err());

                if let Some(err_msg) = err_ctx {
                    render_diagnostic_diff(
                        tc.id,
                        tc.trace_summary,
                        &outcome.expected_desc,
                        &outcome.observed_desc,
                        &dsu_snap,
                        Some(&err_msg),
                        None,
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(tc.trace_summary),
                        Cell::new(format!("FAIL: {}", outcome.observed_desc)).fg(Color::Red),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("FAILED")
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                } else {
                    passed_count += 1;
                    print_panel(
                        &format!("🔍 Verified DSU Forest — {} ({})", tc.id, tc.description),
                        &dsu_snap,
                        Color::Green,
                    );
                    println!(
                        "  {} {} — {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        outcome.observed_desc.bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(tc.trace_summary),
                        Cell::new(format!("CORRECT ({})", outcome.observed_desc)).fg(Color::Green),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("PASSED")
                            .fg(Color::Green)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                }
            }
            Err(crash) => {
                render_diagnostic_diff(
                    tc.id,
                    tc.trace_summary,
                    "All invariants satisfied",
                    "RUNTIME PANIC / UNIMPLEMENTED",
                    "(DSU uninitialized due to panic/todo!())",
                    None,
                    Some(&crash),
                );
                summary_table.add_row(vec![
                    Cell::new(tc.id)
                        .fg(Color::Yellow)
                        .add_attribute(Attribute::Bold),
                    Cell::new(tc.description),
                    Cell::new(tc.trace_summary),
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
        "📊 DSU SCRATCH LAB EXECUTION SUMMARY"
            .bold()
            .bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — UnionFind Scratch Mastery Verified",
            &format!(
                "{}",
                format!("🎉 ALL {passed_count}/{total_count} DSU SCRATCH DRILLS PASSED! Ready for LC #547 & #684!")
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
                format!("{passed_count}/{total_count} Drills Passed — Review the Red Diagnostic Panels Above.")
                    .bold()
                    .bright_yellow(),
                "Compare Expected Invariants vs. Inner Actual Reality, Diff, and Crash Source Line."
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
    if run_benchmark() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
