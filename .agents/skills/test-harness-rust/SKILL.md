---
name: test-harness-rust
description: >
  Industrial-grade Rich-equivalent TUI benchmark harness skill for `DSA_RUST`.
  MUST be used whenever creating, scaffolding, or upgrading ANY `.rs` problem file
  in `DSA_RUST`. Strictly blacklists `#[test]`, `#[cfg(test)]`, `cargo test`, and
  raw `assert_eq!`. Uses real Rust TUI & diagnostic crates (`comfy-table`, `owo-colors`,
  `similar`) orchestrated inside a single-threaded `fn main()` binary (`cargo run --bin <name>`)
  to deliver true Rich Panels, Auto-Wrapping Colored Tables, Token-Level Diffs, Live
  Data-Structure Visualizers, Structural Invariant Validators, and Source-Code Line
  Crash Windows (matching and exceeding Python's `rich` + `traceback.extract_tb`).
---

# 🦀🎨 `test-harness-rust` — Full-Crate Rich TUI Benchmark Architecture for `DSA_RUST`

> **The Law of Visual Obsessiveness:**
> In `DSA_PYTHON`, `pytest` and basic `print`/`assert` were blacklisted in favor of `rich` (`Console`, `Panel`, `Table`, and `traceback` source-line extraction inside `if __name__ == "__main__":`).
> In `DSA_RUST`, **native `#[test]`, `#[cfg(test)]`, `cargo test`, and raw `assert_eq!` are STRICTLY BLACKLISTED.** Every `.rs` problem file is an interactive, single-threaded **TUI Binary** invoked via **`cargo run --bin <name>`**, powered by **`comfy-table`**, **`owo-colors`**, and **`similar`**.

---

## 📦 1. Mandatory Workspace Dependencies (`DSA_RUST/Cargo.toml`)

Before scaffolding or running any `.rs` binary, ensure `DSA_RUST/Cargo.toml` has these exact dependencies under `[dependencies]`. If they are missing from `Cargo.toml`, **add them immediately**:

```toml
[dependencies]
# Rich-equivalent Auto-Wrapping UTF-8 Tables & Bordered Panels
comfy-table = { version = "7.1", features = ["custom_styling"] }
# Ergonomic Inline ANSI/TrueColor Styling (.bold().cyan(), .bright_red(), etc.)
owo-colors = { version = "4.1", features = ["supports-colors"] }
# Inline Token & Line Diffing for Expected vs. Observed Diagnostic Panels
similar = { version = "2.6", features = ["inline"] }
```

And every `.rs` problem file MUST be registered as a `[[bin]]` target in `DSA_RUST/Cargo.toml`:

```toml
[[bin]]
name = "05_lc215_kth_largest"
path = "06_heaps/code/top_k/05_lc215_kth_largest.rs"
```

---

## 🚫 2. The 4 Blacklisted Anti-Patterns (Zero Tolerance)

| # | Blacklisted Anti-Pattern | Why It Is Forbidden | Mandatory Rich-TUI Replacement |
|---|---|---|---|
| **1** | **`#[test]` & `#[cfg(test)] mod tests`** | Spawns parallel OS threads, scrambles the learner's `println!()` / `dbg!()` debug stream, and hides visual panels unless flags are passed. | **100% Single-Threaded `fn main()` Binary** calling `run_benchmark_tests()` via `cargo run --bin <name>`. |
| **2** | **Dummy `fn main() { println!("Run cargo test..."); }`** | Wastes the binary entry point and forces the learner back into `cargo test`. | `fn main() -> std::process::ExitCode` **IS** the Rich TUI runner. |
| **3** | **Raw `assert_eq!` or Uncaught Panics** | Crashes the binary on Test 1 when hitting `todo!()`, `.unwrap()`, index out-of-bounds, or `usize` underflow—hiding Tests 2..N. | **`run_captured(|| ...)`** with custom `std::panic::set_hook` + `fs::read_to_string` source-line window extractor (prints the exact crashing `.rs` line with `>>>` inside a Red `comfy_table` Panel!). |
| **4** | **Unwired Section 2 Visualizers (`format_state` never called)** | Writing a helper in Section 2 and never calling it in Section 4 leaves the learner blind. | Every Section 2 visualizer (`visualize_*`) and invariant validator (`validate_*`) **MUST** be rendered inside `comfy_table` Panels during Section 4 execution. |

---

## 📐 3. The Mandatory 5-Section `.rs` File Architecture

Every `.rs` file in `DSA_RUST` MUST contain these exact 5 sections in order:

1. **Section 0 — Problem Header, Invariants & Ergonomic Mantras (`//!`)**:
   - Complete problem statement, constraints, target Time/Space complexity, core algorithmic invariants, Rust ergonomic mantras, and the exact command: `cargo run --bin <name>`.
2. **Section 1 — Bare Data Structure Definitions (`DO NOT MODIFY`)**:
   - Minimal LeetCode-compatible `ListNode`, `TreeNode`, `Node`, or custom struct with `#[derive(Debug, Clone, PartialEq, Eq)]` and `new()` constructor ONLY. Cycle-safe `Display` implementation where pointers exist. Zero algorithmic helpers.
3. **Section 2 — `comfy-table` + `owo-colors` Rich Diagnostic Engine & Visualizers (`DO NOT MODIFY`)**:
   - `rich_console` helper functions (`print_panel`, `render_failure_diagnostic`, `install_panic_hook`, `run_captured`, `extract_source_snippet`, `format_inline_diff`).
   - Domain-specific ASCII/Unicode State Visualizer (`visualize_<domain>_state`) rendered inside a styled `comfy_table` Panel.
   - Structural Invariant Validator (`validate_<domain>_invariants`) returning `Result<(), String>`.
4. **Section 3 — Learner Workspace (`SACRED ZONE — LEARNER WRITES 100% OF LOGIC`)**:
   - Comment-only architectural hints above `pub struct Solution;` or target struct.
   - Bare method signatures with `todo!("...")` body so the file compiles out-of-the-box and displays clean "Unimplemented / Panic" cards in the TUI.
   - **Sacred Code Law**: Never write working helpers or logic in Section 3. Never touch, format, or delete the learner's comments, ASCII drawings, or `println!()` / `dbg!()` statements.
5. **Section 4 — Interactive Rich Benchmark Suite (`run_benchmark_tests` + `fn main`)**:
   - Sequential loop over 5–7 comprehensive test cases.
   - Prints **Top Header Panel**, **Per-Test Input State Panel**, **Live Learner `println!` Debug Stream**, **Pass/Fail Diagnostic Panel with Source-Line Crash Window & `similar` Diff**, and the **Final `comfy_table` Summary Grid**.

---

## 🧰 4. The Complete Section 2 Rich TUI Engine (`comfy-table` + `owo-colors` + `similar`)

Embed this exact crate-powered diagnostic engine in **Section 2** of every `.rs` problem file (adapting the domain visualizer & invariant validator at the bottom of Section 2 to match the problem's data structure):

```rust
// ==============================================================================
// 🛑 SECTION 2: RICH TUI DIAGNOSTICS, VISUALIZERS & INVARIANT VALIDATORS
// ==============================================================================

pub mod rich_console {
    use comfy_table::{
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Attribute, Cell, CellAlignment, Color,
        ContentArrangement, Row, Table,
    };
    use owo_colors::OwoColorize;
    use similar::{ChangeTag, TextDiff};
    use std::cell::RefCell;
    use std::fs;
    use std::panic::{self, AssertUnwindSafe};

    /// Captures exact panic message, file:line:col, and source-code window (like Python's traceback.extract_tb)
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

    /// Equivalent to Python's `console.print(Panel(body, title=title, border_style=color))`
    /// Uses `comfy_table` with UTF8 rounded corners and dynamic terminal width arrangement.
    pub fn print_panel(title: &str, body: &str, border_color: Color) {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic);

        if !title.is_empty() {
            table.set_header(vec![Cell::new(title)
                .fg(border_color)
                .add_attribute(Attribute::Bold)]);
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

    /// Equivalent to `DSA_PYTHON`'s `render_failure_diagnostic(...)` using a Rich `comfy_table`.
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
            Cell::new("Failing Operation").fg(Color::Yellow).add_attribute(Attribute::Bold),
            Cell::new(step_description).fg(Color::Cyan).add_attribute(Attribute::Bold),
        ]);
        diag.add_row(vec![
            Cell::new("Expected Target").fg(Color::Yellow).add_attribute(Attribute::Bold),
            Cell::new(expected_output).fg(Color::Green).add_attribute(Attribute::Bold),
        ]);
        diag.add_row(vec![
            Cell::new("Inner Actual Reality").fg(Color::Yellow).add_attribute(Attribute::Bold),
            Cell::new(actual_output).fg(Color::Red).add_attribute(Attribute::Bold),
        ]);

        if expected_output != actual_output && crash.is_none() {
            diag.add_row(vec![
                Cell::new("Token Diff (-Exp / +Act)").fg(Color::Yellow),
                Cell::new(format_diff(expected_output, actual_output)),
            ]);
        }

        if let Some(inv) = invariant_error {
            diag.add_row(vec![
                Cell::new("Broken Invariant").fg(Color::Red).add_attribute(Attribute::Bold),
                Cell::new(inv).fg(Color::Red).add_attribute(Attribute::Bold),
            ]);
        }

        if let Some(c) = crash {
            diag.add_row(vec![
                Cell::new("Panic / Exception").fg(Color::Red).add_attribute(Attribute::Bold),
                Cell::new(&c.message).fg(Color::Red).add_attribute(Attribute::Bold),
            ]);
            diag.add_row(vec![
                Cell::new("Crash Location").fg(Color::Yellow).add_attribute(Attribute::Bold),
                Cell::new(format!("{}:{}:{}", c.file, c.line, c.col))
                    .fg(Color::Magenta)
                    .add_attribute(Attribute::Bold),
            ]);
            if !c.source_window.is_empty() {
                diag.add_row(vec![
                    Cell::new("Failing Source Code").fg(Color::Cyan).add_attribute(Attribute::Bold),
                    Cell::new(&c.source_window),
                ]);
            }
        }

        if !state_snapshot.is_empty() {
            diag.add_row(vec![
                Cell::new("Live State Snapshot").fg(Color::Cyan).add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}
```

---

## 🌳 5. Mandatory Domain Visualizers & Invariant Validators (Section 2 Catalog)

Every `.rs` file MUST include a domain-specific visualizer AND an invariant validator in Section 2 that are **actively called in Section 4**:

### 5.1 Binary Tree Visualizer (`Option<Rc<RefCell<TreeNode>>>`)
```rust
pub fn format_tree_ascii(
    root: &Option<Rc<RefCell<TreeNode>>>,
    prefix: &str,
    is_left: bool,
    out: &mut String,
) {
    use owo_colors::OwoColorize;
    if let Some(rc) = root {
        let node = rc.borrow();
        if prefix.is_empty() {
            out.push_str(&format!(
                "  {} {}\n",
                "Root:".bold().cyan(),
                format!("[{}]", node.val).bold().bright_yellow()
            ));
        } else {
            let branch = if is_left { "├── (L) " } else { "└── (R) " };
            out.push_str(&format!(
                "  {}{}\n",
                format!("{prefix}{branch}").dimmed(),
                format!("[{}]", node.val).bold().bright_yellow()
            ));
        }
        let next_prefix = if prefix.is_empty() {
            String::new()
        } else if is_left {
            format!("{prefix}│   ")
        } else {
            format!("{prefix}    ")
        };
        if node.left.is_some() || node.right.is_some() {
            if node.left.is_some() {
                format_tree_ascii(&node.left, &next_prefix, true, out);
            } else {
                out.push_str(&format!("  {}\n", format!("{next_prefix}├── (L) None").dimmed()));
            }
            if node.right.is_some() {
                format_tree_ascii(&node.right, &next_prefix, false, out);
            } else {
                out.push_str(&format!("  {}\n", format!("{next_prefix}└── (R) None").dimmed()));
            }
        }
    }
}
```

### 5.2 Heap / Priority Queue Pyramid Visualizer (`&[T]` or `BinaryHeap<T>`)
```rust
pub fn visualize_heap_array<T: std::fmt::Display>(slice: &[T], label: &str) -> String {
    use owo_colors::OwoColorize;
    if slice.is_empty() {
        return format!("  {} {}", label.bold().cyan(), "(Empty Heap)".dimmed());
    }
    let mut out = format!("  {} Backing Array (len={}): [", label.bold().cyan(), slice.len());
    for (i, v) in slice.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&format!("{}:{}", i.dimmed(), v.bold().bright_yellow()));
    }
    out.push_str("]\n  Tree Levels:\n");

    let mut level = 0usize;
    let mut count = 1usize;
    let mut idx = 0usize;
    while idx < slice.len() {
        out.push_str(&format!("    L{level}: "));
        for _ in 0..count {
            if idx < slice.len() {
                let p_info = if idx == 0 {
                    "root".to_string()
                } else {
                    format!("p={}", (idx - 1) / 2)
                };
                out.push_str(&format!(
                    "[{} ({})] ",
                    slice[idx].bold().bright_cyan(),
                    p_info.dimmed()
                ));
                idx += 1;
            }
        }
        out.push('\n');
        level += 1;
        count *= 2;
    }
    out.trim_end().to_string()
}
```

### 5.3 Cycle-Safe Linked List / DLL Cache Bucket Visualizer
- Always track visited node pointers via `std::rc::Rc::as_ptr(&node) as usize` (or raw reference address) inside a `HashSet<usize>` so an accidental pointer cycle in the learner's code prints `[⚠️ CYCLE DETECTED -> Node(k)]` instead of hanging the terminal!

---

## 🚀 6. Complete Section 4 Benchmark Runner Template (`run_benchmark_tests` + `fn main`)

Every `.rs` file MUST end with this exact single-threaded `comfy-table` + `owo-colors` orchestration in **Section 4**:

```rust
// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase<I, O> {
    id: &'static str,
    description: &'static str,
    operations_trace: &'static str,
    input: I,
    expected: O,
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Attribute, Cell, CellAlignment, Color,
        ContentArrangement, Table,
    };
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    // 1. Top Title Panel (Equivalent to Python's cs.print(Panel.fit(...)))
    print_panel(
        "🦀 LeetCode #<ID>: <Problem Title> (<Difficulty>)",
        &format!(
            "{}\n{}",
            "Verifying Core Algorithmic Invariants, Edge Cases & Rust Zero-Cost Ergonomics"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin <name>`)".dimmed()
        ),
        Color::Cyan,
    );

    let cases: Vec<BenchmarkCase<_, _>> = vec![
        // Populate 5–7 rich test cases (Standard, Zero/Empty Boundary, Single Element,
        // Tie-Breaker / Duplicates, Skewed / Large / Underflow Stress Case)
    ];

    let mut summary_table = Table::new();
    summary_table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Test Case").fg(Color::Magenta).add_attribute(Attribute::Bold),
            Cell::new("Description").fg(Color::Magenta).add_attribute(Attribute::Bold),
            Cell::new("Operations / Input Trace").fg(Color::Magenta).add_attribute(Attribute::Bold),
            Cell::new("Observed vs Expected").fg(Color::Magenta).add_attribute(Attribute::Bold),
            Cell::new("Latency").fg(Color::Magenta).add_attribute(Attribute::Bold),
            Cell::new("Status").fg(Color::Magenta).add_attribute(Attribute::Bold),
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

        // Render visual input state panel
        let input_snapshot = visualize_input_state(&tc.input);
        print_panel(
            &format!("🔍 Input State — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        // Execute learner solution sequentially (Learner's println! / dbg! stream live here!)
        println!("{}", "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed());
        let start = std::time::Instant::now();
        let input_clone = tc.input.clone();
        let exec_res = run_captured(|| Solution::solve(input_clone));
        let elapsed_us = start.elapsed().as_micros();
        println!("{}", "  └────────────────────────────────────────────────────────────".dimmed());

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_invariants(&tc.input, &actual, &tc.expected);
                let is_match = actual == tc.expected && inv_res.is_ok();

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        format!("{actual:?}").bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id).fg(Color::Cyan).add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(tc.operations_trace),
                        Cell::new(format!("CORRECT ({actual:?})")).fg(Color::Green),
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
                        &format!("{:?}", tc.expected),
                        &format!("{:?}", actual),
                        &input_snapshot,
                        inv_err.as_deref(),
                        None,
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id).fg(Color::Red).add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(tc.operations_trace),
                        Cell::new(format!("FAIL (got {actual:?}, exp {:?})", tc.expected))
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
                    &format!("{:?}", tc.expected),
                    "RUNTIME PANIC / UNIMPLEMENTED",
                    &input_snapshot,
                    None,
                    Some(&crash),
                );
                summary_table.add_row(vec![
                    Cell::new(tc.id).fg(Color::Yellow).add_attribute(Attribute::Bold),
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

    // Print Final Execution Summary Table
    println!("\n{}", "📊 BENCHMARK EXECUTION SUMMARY".bold().bright_magenta());
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — All Invariants Verified",
            &format!(
                "{}",
                format!("🎉 ALL {passed_count}/{total_count} BENCHMARK TEST CASES PASSED SUCCESSFULLY!")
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

fn main() -> std::process::ExitCode {
    if run_benchmark_tests() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
```

---

## ✅ 7. Mandatory Pre-Handoff Checklist (Agent Must Run Before Replying)

Whenever you create or upgrade any `.rs` file in `DSA_RUST`, you **MUST** execute these 4 steps before handing control back to the learner:

1. **Verify `Cargo.toml` Dependencies & `[[bin]]` Target:**
   - Ensure `comfy-table`, `owo-colors`, and `similar` are in `[dependencies]` and the new `.rs` file has a `[[bin]]` entry in `DSA_RUST/Cargo.toml`.
2. **Zero `#[test]` Audit:**
   - Confirm there are **ZERO** `#[test]` or `#[cfg(test)]` blocks anywhere in the `.rs` file.
3. **Active Section 2 Visualizer & Invariant Audit:**
   - Confirm Section 4 actively calls both the Section 2 State Visualizer (`visualize_*`) and Structural Invariant Validator (`validate_*`).
4. **Live Smoke Run (`cargo run --bin <name>`):**
   - Run `cargo run --bin <name>` to verify it compiles with zero warnings and renders the full `comfy-table` Panels, Source-Code Line Crash Window (pointing at `todo!()`), and Final Summary Table cleanly in the terminal.