#![allow(unused)]
//! ==============================================================================
//! ⛰️ SECTION 0: PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ==============================================================================
//! PROBLEM: LeetCode #692 — Top K Frequent Words (Medium / Boss)
//! ARCHETYPE: Domain 2 — Archetype 04 (Multi-Key Custom Comparators)
//!
//! CONSTRAINTS:
//! - 1 <= words.len <= 500
//! - 1 <= words[i].len <= 10
//! - words[i] consists of lowercase English letters.
//! - k is in the range [1, The number of unique words[i]]
//! - Return the answer sorted by the frequency from highest to lowest.
//! - Sort words with the same frequency by their lexicographical order.
//!
//! CORE INVARIANTS (The Opposing Polarity Dilemma):
//! 1. Opposing Polarities:
//!    - Primary Metric (Frequency): Higher is more desirable (descending).
//!    - Secondary Metric (Alphabetical): Lexicographically smaller is more desirable (ascending: "a" > "b").
//!    - String negation is impossible (-"word" is illegal in Rust and Python).
//! 2. Min-Heap Vulnerability Rule:
//!    - Inside a size-K Min-Heap gatekeeper, the root must hold the LEAST DESIRABLE candidate.
//!    - Candidate A is "Less" (worse than B) if:
//!      • A.freq < B.freq (lower frequency is worse)
//!      • OR (A.freq == B.freq AND A.word > B.word) (alphabetically larger word is worse!)
//!    - This is encoded in `Ord` as: `self.freq.cmp(&other.freq).then_with(|| other.word.cmp(&self.word))`.
//! 3. Extraction & Final Reversal:
//!    - Draining the Min-Heap pops candidates from worst to best.
//!    - Calling `result.reverse()` inverts this order, producing the required highest-to-lowest frequency
//!      with alphabetical tie-breaking!
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - WHAT: `struct WordFreq` with manual `impl Ord`
//!   WHY: Rust's `#[derive(Ord)]` can only compare all fields in standard ascending order.
//!        Custom `Ord` lets us flip the polarity of the secondary `word` field using `other.word.cmp(&self.word)`.
//! - WHAT: `Ordering::then_with(|| ...)`
//!   WHY: Evaluates the secondary tie-breaker closure ONLY when primary frequencies are equal.
//! - WHAT: `HashMap::entry(word).or_insert(0)`
//!   WHY: In-place frequency accumulation in O(N) with single hash calculation.
//!
//! RUN INTERACTIVE RICH BENCHMARK:
//!   cargo run --bin 08_lc692_top_k_frequent_words

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================

/// Custom comparator struct holding word and frequency for size-K Min-Heap gatekeeping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordFreq {
    pub word: String,
    pub freq: usize,
}

impl WordFreq {
    pub fn new(word: String, freq: usize) -> Self {
        Self { word, freq }
    }
}

// In a size-K Min-Heap, the root must hold the "least desirable" candidate.
// Desirability: higher freq is better; on tie, alphabetically smaller word is better.
// Vulnerability: lower freq is worse; on tie, alphabetically larger word is worse.
impl Ord for WordFreq {
    fn cmp(&self, other: &Self) -> Ordering {
        self.freq
            .cmp(&other.freq) // Lower frequency is "Less" (worse)
            .then_with(|| other.word.cmp(&self.word)) // Inverted: larger word is "Less" (worse)
    }
}

impl PartialOrd for WordFreq {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// ==============================================================================
// 🛑 SECTION 2: RICH TUI DIAGNOSTICS, VISUALIZERS & INVARIANT VALIDATORS
// ==============================================================================

pub mod rich_console {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Row, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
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

    /// Produces an inline word-level diff using `similar`.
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

    /// Renders a full Rich failure diagnostic panel.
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
            Cell::new("Failing Operation")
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
                Cell::new("Live State Snapshot")
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold),
                Cell::new(state_snapshot),
            ]);
        }

        println!("\n{diag}");
    }
}

// ------------------------------------------------------------------------------
// Domain Visualizer & Invariant Validator (Actively Called by Section 4)
// ------------------------------------------------------------------------------

/// Visualizes input words, their frequency tally, and the target K value.
pub fn visualize_word_counts(words: &[String], k: usize) -> String {
    use owo_colors::OwoColorize;
    let mut tally = HashMap::new();
    for w in words {
        *tally.entry(w.as_str()).or_insert(0usize) += 1;
    }
    let mut pairs: Vec<(&str, usize)> = tally.into_iter().collect();
    pairs.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    let mut out = format!(
        "  {} (Total Words: {}, Target K = {}):\n",
        "Frequency Tally".bold().cyan(),
        words.len(),
        k
    );
    for (w, count) in pairs.iter().take(10) {
        out.push_str(&format!(
            "    Word {:<12} ──► freq = {}\n",
            format!("\"{}\"", w).bold().bright_white(),
            count.bold().bright_yellow()
        ));
    }
    if pairs.len() > 10 {
        out.push_str(&format!("    {} ...\n", "(truncated)".dimmed()));
    }
    out.trim_end().to_string()
}

/// Structural Invariant Validator for Top K Frequent Words:
/// 1. Length must equal exactly K.
/// 2. Exact ordered sequence match (frequency descending, then alphabetical ascending).
pub fn validate_word_ranking_invariants(
    actual: &[String],
    expected: &[String],
) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err(format!(
            "Length mismatch: expected {} words, but observed {}",
            expected.len(),
            actual.len()
        ));
    }

    if actual != expected {
        return Err(format!(
            "Ordering mismatch: expected sequence {:?}, but observed {:?}",
            expected, actual
        ));
    }

    Ok(())
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (Sacred Zone — Implement Method Here)
// ==============================================================================

#[derive(PartialEq, Eq)]
pub struct Candidate<'a> {
    freq: i32,
    word: &'a str,
}

// custom implementation of Ord

impl<'a> Ord for Candidate<'a> {
    fn cmp(&self, other: &Self) -> Ordering {
        match &self.freq.cmp(&other.freq) {
            Ordering::Equal => self.word.cmp(&other.word),
            &Ordering::Greater => Ordering::Less,
            &Ordering::Less => Ordering::Greater,
        }
    }
}

impl<'a> PartialOrd for Candidate<'a> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
pub struct Solution;

impl Solution {
    // WHAT: Finds the K most frequent words sorted by frequency descending,
    //       with ties broken lexicographically ascending.
    // WHY: In a size-K Min-Heap of `WordFreq`, the root holds the weakest VIP
    //      (lower frequency, or on tie, alphabetically larger word).
    // MENTAL BRIDGE: College admissions tie-breaker. Equal test scores defer to
    //               applicant with lower income (inverted priority).
    pub fn top_k_frequent(words: Vec<String>, k: i32) -> Vec<String> {
        // strategy 1 :- max-heap(reverse(freq), word)
        //
        // well rust standard cmp for the tuple is short circuit !!
        // it would compare freq and if it equals root .. then it would gonna compare
        // the wording of the word !! in the tuple of max-heap(reverse(freq), word)
        // we could use reverse to gatekeep min heap the kth position and when someone
        // larger comes it would overwrite it up !! and when the freq would be same it gonna
        // compare the word only then !!
        //
        // but i would use
        // strategy 2 :- implement custom Ord implementation on custom new type tuple struct !!
        // for rust default max-heap to evict smallest we have to do like that
        // self.freq < other.freq return true !! (to make other.freq to be sit in root)
        //

        let freq_word_map = words
            .iter()
            .fold(HashMap::<&str, i32>::new(), |mut map, word| {
                *map.entry(word).or_insert(0) += 1;
                map
            });

        // even we are having max heap but rules says create min heap for k-larger queries
        // we gonna implement with max heap + custom Ord implementation
        let mut max_heap_reversed_nature =
            BinaryHeap::<(Candidate)>::with_capacity((k + 1) as usize);

        for pair in freq_word_map {
            if max_heap_reversed_nature.len() < k as usize {
                max_heap_reversed_nature.push(Candidate {
                    freq: pair.1,
                    word: pair.0,
                });
            } else {
                // make sure to maintain the ord custom logic here to !!
                let mut peak_candidate = max_heap_reversed_nature.peek_mut().unwrap();
                // even tho we manage stronger to be evict but the stronger is the reverse(weaker)
                // so while pushing we have to push only stronger !!
                if pair.1 > peak_candidate.freq {
                    *peak_candidate = Candidate {
                        freq: pair.1,
                        word: pair.0,
                    };
                } else if pair.1 == peak_candidate.freq {
                    if pair.0 < peak_candidate.word {
                        *peak_candidate = Candidate {
                            freq: pair.1,
                            word: pair.0,
                        };
                    }
                }
            }
        }

        // now because we need strict order drain the min heap !! from leaves !! because we need
        // largest first !!

        let mut word_list: Vec<String> = Vec::with_capacity(max_heap_reversed_nature.len() + 1);

        while let Some(pair) = max_heap_reversed_nature.pop() {
            word_list.push(pair.word.into());
        }

        word_list.reverse();
        word_list
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    operations_trace: &'static str,
    words: Vec<String>,
    k: i32,
    expected: Vec<String>,
}

pub fn run_benchmark_tests() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    // 1. Top Title Panel
    print_panel(
        "🦀 LeetCode #692: Top K Frequent Words (Medium / Boss)",
        &format!(
            "{}\n{}",
            "Verifying Multi-Key Custom Comparators, Opposing Polarities & Lexicographical Inversion"
                .bold()
                .cyan(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 08_lc692_top_k_frequent_words`)"
                .dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "Standard Case with Frequency Tie (\"i\" vs \"love\")",
            operations_trace: "words: [\"i\",\"love\",\"leetcode\",\"i\",\"love\",\"coding\"], K = 2",
            words: vec!["i", "love", "leetcode", "i", "love", "coding"]
                .into_iter()
                .map(String::from)
                .collect(),
            k: 2,
            // "i" has 2, "love" has 2. "i" < "love" lexicographically -> ["i", "love"]
            expected: vec!["i", "love"].into_iter().map(String::from).collect(),
        },
        BenchmarkCase {
            id: "TC-02",
            description: "Multi-Word Multi-Frequency Distribution",
            operations_trace: "words: [\"the\",\"day\",\"is\",\"sunny\",\"the\",\"the\",\"the\",\"sunny\",\"is\",\"is\"], K = 4",
            words: vec![
                "the", "day", "is", "sunny", "the", "the", "the", "sunny", "is", "is",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            k: 4,
            // counts: "the": 4, "is": 3, "sunny": 2, "day": 1
            expected: vec!["the", "is", "sunny", "day"]
                .into_iter()
                .map(String::from)
                .collect(),
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Single Word Array (K = 1)",
            operations_trace: "words: [\"hello\"], K = 1",
            words: vec!["hello"].into_iter().map(String::from).collect(),
            k: 1,
            expected: vec!["hello"].into_iter().map(String::from).collect(),
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Strict Alphabetical Tie-Breaker (All Frequencies Equal)",
            operations_trace: "words: [\"a\",\"b\",\"c\",\"a\",\"b\",\"c\"], K = 2",
            words: vec!["a", "b", "c", "a", "b", "c"]
                .into_iter()
                .map(String::from)
                .collect(),
            k: 2,
            // all have freq 2. Alphabetical: "a", "b"
            expected: vec!["a", "b"].into_iter().map(String::from).collect(),
        },
        BenchmarkCase {
            id: "TC-05",
            description: "K Equals Unique Count (Full Lexicographical Sort)",
            operations_trace: "words: [\"rust\",\"blazing\",\"fast\",\"rust\",\"fast\"], K = 3",
            words: vec!["rust", "blazing", "fast", "rust", "fast"]
                .into_iter()
                .map(String::from)
                .collect(),
            k: 3,
            // "fast": 2, "rust": 2, "blazing": 1. "fast" < "rust" -> ["fast", "rust", "blazing"]
            expected: vec!["fast", "rust", "blazing"]
                .into_iter()
                .map(String::from)
                .collect(),
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Prefix Word Overlap Tie-Breaker",
            operations_trace: "words: [\"app\",\"apple\",\"apply\",\"app\",\"apple\"], K = 2",
            words: vec!["app", "apple", "apply", "app", "apple"]
                .into_iter()
                .map(String::from)
                .collect(),
            k: 2,
            // "app": 2, "apple": 2, "apply": 1. "app" < "apple" -> ["app", "apple"]
            expected: vec!["app", "apple"].into_iter().map(String::from).collect(),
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
            Cell::new("Input Trace")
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

        // Render visual input state panel
        let input_snapshot = visualize_word_counts(&tc.words, tc.k as usize);
        print_panel(
            &format!("🔍 Input State — {} ({})", tc.id, tc.description),
            &input_snapshot,
            Color::Blue,
        );

        // Execute learner solution sequentially (Learner's println! / dbg! stream live here!)
        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = std::time::Instant::now();
        let words_clone = tc.words.clone();
        let k_val = tc.k;
        let exec_res = run_captured(|| Solution::top_k_frequent(words_clone, k_val));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_word_ranking_invariants(&actual, &tc.expected);
                let is_match = inv_res.is_ok();

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Observed: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        format!("{actual:?}").bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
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
                        Cell::new(tc.id)
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold),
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

    // Print Final Execution Summary Table
    println!(
        "\n{}",
        "📊 BENCHMARK EXECUTION SUMMARY".bold().bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — All Invariants Verified",
            &format!(
                "{}",
                format!(
                    "🎉 ALL {passed_count}/{total_count} BENCHMARK TEST CASES PASSED SUCCESSFULLY!"
                )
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
