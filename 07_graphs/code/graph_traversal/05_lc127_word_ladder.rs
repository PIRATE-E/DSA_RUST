#![allow(unused)]
//! ============================================================================
//! SECTION 0 — PROBLEM HEADER, CONTRACT TARGET & BENCHMARK COMMAND
//! ============================================================================
//! Problem: LeetCode #127 — Word Ladder (Hard)
//! Topic / Domain: Topic 07 (Graphs) / Domain 1: Graph Traversal (BFS Wavefront)
//!
//! Problem Statement:
//!   A transformation sequence from word `begin_word` to word `end_word` using
//!   a dictionary `word_list` is a sequence of words:
//!     begin_word -> s_1 -> s_2 -> ... -> s_k
//!   such that:
//!     1. Every adjacent pair of words differs by a single letter.
//!     2. Every `s_i` for `1 <= i <= k` is in `word_list`.
//!        (Note: `begin_word` does NOT need to be in `word_list`.)
//!     3. `s_k == end_word`.
//!
//!   Given two words, `begin_word` and `end_word`, and a dictionary `word_list`,
//!   return the NUMBER OF WORDS in the shortest transformation sequence from
//!   `begin_word` to `end_word`, or `0` if no such sequence exists.
//!
//! Constraints:
//!   - 1 <= begin_word.len() <= 10
//!   - end_word.len() == begin_word.len()
//!   - 1 <= word_list.len() <= 5000
//!   - word_list[i].len() == begin_word.len()
//!   - All words consist of lowercase English letters (`'a'..='z'`).
//!   - begin_word != end_word
//!   - All strings in `word_list` are unique.
//!
//! Contract Invariants (Verified by Section 2 Harness):
//!   - Unreachable or missing `end_word` returns `0` (NOT `-1`!).
//!   - Sequence length counts TOTAL WORDS (including `begin_word` and `end_word`),
//!     so a direct 1-letter hop has length `2`.
//!
//! Run Interactive Visual Benchmark:
//!   cargo run --bin 05_lc127_word_ladder
//! ============================================================================

use std::collections::{HashSet, VecDeque};
use std::time::Instant;

// ==============================================================================
// SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (LeetCode #127 operates on Strings and Vec<String>:
//  pub fn ladder_length(begin_word: String, end_word: String, word_list: Vec<String>) -> i32)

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
            "Word Ladder State-Space Input:".bold().cyan(),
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
            "Sequence Length Diff".bold().bright_magenta(),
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

pub mod ladder_visualizers {
    use owo_colors::OwoColorize;

    fn hamming_distance(a: &str, b: &str) -> usize {
        a.bytes().zip(b.bytes()).filter(|(ca, cb)| ca != cb).count()
    }

    /// Renders `begin_word`, `end_word`, dictionary status, and 1-letter neighbors from start.
    pub fn visualize_word_ladder_input(
        begin_word: &str,
        end_word: &str,
        word_list: &[String],
    ) -> String {
        let word_len = begin_word.len();
        let dict_count = word_list.len();
        let end_present = word_list.iter().any(|w| w == end_word);
        let begin_present = word_list.iter().any(|w| w == begin_word);

        let end_badge = if end_present {
            format!("\"{end_word}\" [IN DICT ✔]")
                .bold()
                .bright_green()
                .to_string()
        } else {
            format!("\"{end_word}\" [MISSING ✖ -> Must Return 0]")
                .bold()
                .bright_red()
                .to_string()
        };

        let begin_note = if begin_present {
            "(Also present in dict)".dimmed().to_string()
        } else {
            "(Not in dict — permitted start)".dimmed().to_string()
        };

        let mut out = String::new();
        out.push_str(&format!(
            "  Start: {} {}  ──►  Target: {}\n",
            format!("\"{begin_word}\"").bold().bright_cyan(),
            begin_note,
            end_badge
        ));
        out.push_str(&format!(
            "  Word Length (L): {} | Dictionary Size (W): {}\n",
            word_len.bold().yellow(),
            dict_count.bold().yellow()
        ));
        out.push_str("  ─────────────────────────────────────────────────────────────\n");

        let step1_neighbors: Vec<String> = word_list
            .iter()
            .filter(|w| hamming_distance(begin_word, w) == 1)
            .map(|w| format!("\"{w}\""))
            .collect();

        let step1_str = if step1_neighbors.is_empty() {
            "None (0 one-letter matches from start!)"
                .bright_red()
                .to_string()
        } else {
            step1_neighbors.join(", ").bright_green().to_string()
        };
        out.push_str(&format!("  1-Char Hops from Start: [{}]\n", step1_str));

        // Display dictionary words cleanly (cap preview for massive test cases)
        let preview_limit = 16usize;
        let formatted_words: Vec<String> = word_list
            .iter()
            .take(preview_limit)
            .map(|w| {
                if w == end_word {
                    format!("[{w}★]").bold().bright_green().to_string()
                } else if w == begin_word {
                    format!("[{w}●]").bold().bright_cyan().to_string()
                } else {
                    w.clone()
                }
            })
            .collect();

        let suffix = if dict_count > preview_limit {
            format!(" ... (+{} more words)", dict_count - preview_limit)
        } else {
            String::new()
        };

        out.push_str(&format!(
            "  Dictionary: [{}]{}",
            formatted_words.join(", "),
            suffix.dimmed()
        ));

        out
    }

    /// Validates fundamental Word Ladder contract invariants before checking exact length.
    pub fn validate_word_ladder_invariants(
        begin_word: &str,
        end_word: &str,
        word_list: &[String],
        actual: i32,
        expected: i32,
    ) -> Result<(), String> {
        // 1. Non-negativity invariant: unreachable returns 0, never -1
        if actual < 0 {
            return Err(format!(
                "Negative sequence length ({actual}) returned! LC #127 returns `0` (not `-1`) when no transformation sequence exists."
            ));
        }

        // 2. End-word dictionary presence invariant
        let end_in_dict = word_list.iter().any(|w| w == end_word);
        if !end_in_dict && actual != 0 {
            return Err(format!(
                "`end_word` (\"{end_word}\") is missing from `word_list`! Every sequence word must belong to the dictionary, so answer MUST be 0, observed {actual}."
            ));
        }

        // 3. Minimum 2-word bound when reachable and begin != end
        if begin_word != end_word && actual == 1 {
            return Err(format!(
                "Observed length `1` while `begin_word` (\"{begin_word}\") != `end_word` (\"{end_word}\")! A valid ladder counts total words including both endpoints (>= 2)."
            ));
        }

        // 4. Upper bound: simple path visits begin_word + at most all dictionary words
        let max_possible = (word_list.len() + 1) as i32;
        if actual > max_possible {
            return Err(format!(
                "Sequence length {actual} exceeds maximum unique-word limit ({max_possible})! A cycle or repeated word revisit occurred."
            ));
        }

        // 5. Exact optimality match
        if actual != expected {
            return Err(format!(
                "Transformation sequence length mismatch! Expected {expected}, but observed {actual}."
            ));
        }

        Ok(())
    }
}

// ==============================================================================
// 🧠 SECTION 3: LEARNER WORKSPACE (SACRED LAW — IMPLEMENTATION STUB)
// ==============================================================================

pub struct Solution;

impl Solution {
    /// Returns the number of words in the shortest transformation sequence
    /// from `begin_word` to `end_word` (each consecutive pair differing by
    /// exactly one letter and intermediate/target words belonging to `word_list`),
    /// or `0` if no such sequence exists.
    pub fn ladder_length(begin_word: String, end_word: String, word_list: Vec<String>) -> i32 {
        // Constraints len(start word) == len(end word)
        // because we have to find min hop to reach the end word !
        //
        // we would use classic - BFS
        // this is invariant of implicit dynamic (undirected) graph where we have to
        // explore and visualize the graph on the fly link the edges between vertexes on the fly
        // mapped from the transformation rules !!
        //
        // travel from start state (begin_word) -> target state (end word)

        // begin_word is allowed to not exists in the word_list
        // and begin_word != end word
        //
        // we would transform the word list -> word_hash_dict so look up is o(1)
        // word_hash_dict acts as visited set to if we only maintain and obey as it contains not visited words
        // so if we visited any new word from the start word we have to pop the new word from it at
        // all so we cant accidentally reach's back to the new word again in the future ..
        //
        // HOW IMPLICIT NEIGHBORS ARE GENERATED (Word = "hit", L=3):
        //
        // 1. Put wordList into HashSet (O(1) lookup + acts as visited!)
        //    dict_set = {"hot", "dot", "dog", "lot", "log", "cog"}
        //
        // 2. Pop "hit" -> Mutate 1 char at a time (L x 26 = 78 tries):
        //    Index 0: _it  -> ait, bit, ..., zit  (none in set)
        //    Index 1: h_t  -> hat, hbt, ..., "hot" <-- HIT IN SET!
        //    Index 2: hi_  -> hia, hib, ..., hiz  (none in set)
        //
        // 3. On Hit ("hot"):
        //    ├── dict_set.remove("hot")   <-- Sink it! (Push-Mark!)
        //    └── wave_queue.push("hot")   <-- Next wave (steps + 1)

        // because in order to reach the end word it must be reachable from the given transformation
        // rules (word_hash_dict or word_list)
        if !word_list.contains(&end_word) {
            return 0;
        }

        let mut hops_to_end = 0;
        // maintain hash set of raw bytes of string for candidates string comparison
        // (avoids Lx26 string allocations)
        let mut word_hash_dict: HashSet<&[u8]> = word_list.iter().map(|w| w.as_bytes()).collect();
        // if start word in the word_list pop it from it
        word_hash_dict.take(begin_word.as_bytes());

        // because we havent provided the actually 2-D grid or edges list we have to explore each
        // permutation of every char of the start or current word with range in a..=z

        //FINDING NEIGHBORS OF "hit" (NO RANDOMNESS — JUST 2 LOOPS!):
        //
        // Slot 0 (replace 'h'):  "ait", "bit", "cit" ... "zit"
        //                          └─► Ask HashSet O(1): Any match? NO
        //
        // Slot 1 (replace 'i'):  "hat", "hbt", ... "hot" ... "hzt"
        //                                            └─► MATCH IN SET!
        //                                                1. Remove "hot"
        //                                                2. Push "hot" to Q
        //
        // Slot 2 (replace 't'):  "hia", "hib", "hic" ... "hiz"
        //                          └─► Ask HashSet O(1): Any match? NO
        //
        // TOTAL WORK FOR "hit":  3 slots x 26 letters = 78 checks!
        // (vs Scanning 5,000 dictionary words = 5,000 checks!)

        let mut wave_queue: VecDeque<&[u8]> = VecDeque::new();
        wave_queue.push_back(begin_word.as_bytes());

        //
        // owned scratch pad buff so we can copy the immutable buffer from the
        // wave_queue and like try several combinations for the candidates

        let mut scratch_pad_buff = Vec::<u8>::new();
        let mut end_word_found_flag = false;

        while !end_word_found_flag && !wave_queue.is_empty() {
            for _ in 0..wave_queue.len() {
                let mut curr_word_buff = wave_queue.pop_front().unwrap();

                // what if we now found the end word
                if curr_word_buff == end_word.as_bytes() {
                    end_word_found_flag = true;
                    break;
                }

                // h.o.t
                //(^) cursor for every char have to swap of current word !!
                //

                scratch_pad_buff.clear();
                scratch_pad_buff.extend_from_slice(curr_word_buff);
                for char_inx in 0..curr_word_buff.len() {
                    // we have to mutate the curr_word_buff a..=z in order to create candidate
                    // but we cant leave if it fails or exhausted because we need to make it reverse if
                    // the candidate_word is not in the actual allowed word_list ..
                    let orig_char = curr_word_buff[char_inx];

                    // now because we have to swap the curr_word_buff[i] each char to a..=z

                    for alphabet in b'a'..=b'z' {
                        // now if the candidate word is in the word_hash_dict take out that word
                        // (remove that word)from the word_list (mark it visited so we cannt reach it again !!)

                        scratch_pad_buff[char_inx] = alphabet;
                        // prob in the hash set

                        // try found the candidate using the &[u8] slice from the owned vector
                        if let Some(next_word_found) =
                            word_hash_dict.take(scratch_pad_buff.as_slice())
                        {
                            wave_queue.push_back(next_word_found);
                        }
                    }

                    // restore from the failed candidate
                    scratch_pad_buff[char_inx] = orig_char;
                }
            }
            hops_to_end += 1;
        }

        if end_word_found_flag { hops_to_end } else { 0 }
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE RICH BENCHMARK SUITE (`cargo run --bin <name>`)
// ==============================================================================

struct BenchmarkCase {
    id: &'static str,
    description: &'static str,
    begin_word: &'static str,
    end_word: &'static str,
    word_list: Vec<&'static str>,
    expected: i32,
}

pub fn run_benchmark() -> bool {
    use comfy_table::{
        Attribute, Cell, CellAlignment, Color, ContentArrangement, Table,
        modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL,
    };
    use ladder_visualizers::*;
    use owo_colors::OwoColorize;
    use rich_console::*;

    install_panic_hook();

    print_panel(
        "🦀 LeetCode #127: Word Ladder (Hard)",
        &format!(
            "{}\n{}\n{}",
            "Domain 1: Graph Traversal — Implicit State-Space BFS & Word Transformations"
                .bold()
                .cyan(),
            "Contract: Count total words in shortest 1-letter edit chain (begin -> ... -> end), or 0 if unreachable."
                .dimmed(),
            "Runner: Single-Threaded Sequential TUI Binary (`cargo run --bin 05_lc127_word_ladder`)".dimmed()
        ),
        Color::Cyan,
    );

    let cases = vec![
        BenchmarkCase {
            id: "TC-01",
            description: "LC Example 1 — Classic 5-Word Chain (hit -> cog)",
            begin_word: "hit",
            end_word: "cog",
            word_list: vec!["hot", "dot", "dog", "lot", "log", "cog"],
            expected: 5,
        },
        BenchmarkCase {
            id: "TC-02",
            description: "LC Example 2 — Missing End Word Gate (returns 0)",
            begin_word: "hit",
            end_word: "cog",
            word_list: vec!["hot", "dot", "dog", "lot", "log"],
            expected: 0,
        },
        BenchmarkCase {
            id: "TC-03",
            description: "Single-Letter Direct Hop Boundary (a -> c = 2 words)",
            begin_word: "a",
            end_word: "c",
            word_list: vec!["a", "b", "c"],
            expected: 2,
        },
        BenchmarkCase {
            id: "TC-04",
            description: "Disconnected Dict — 2-Letter Gap Without Bridge",
            begin_word: "hot",
            end_word: "dog",
            word_list: vec!["hot", "dog"],
            expected: 0,
        },
        BenchmarkCase {
            id: "TC-05",
            description: "Multi-Branch Diamond Convergence (red -> tax)",
            begin_word: "red",
            end_word: "tax",
            word_list: vec!["ted", "tex", "red", "tax", "tad", "den", "rex", "pee"],
            expected: 4,
        },
        BenchmarkCase {
            id: "TC-06",
            description: "Cyclic Neighborhoods — Loop Defense (kiss -> tusk)",
            begin_word: "kiss",
            end_word: "tusk",
            word_list: vec![
                "miss", "dusk", "kiss", "musk", "tusk", "diss", "disk", "sang", "ties", "muss",
            ],
            expected: 5,
        },
        BenchmarkCase {
            id: "TC-07",
            description: "Dense 95-Word Graph — Queue Bloat / TLE Stress Test (qa -> sq)",
            begin_word: "qa",
            end_word: "sq",
            word_list: vec![
                "si", "go", "se", "cm", "so", "ph", "mt", "db", "mb", "sb", "kr", "ln", "tm", "le",
                "av", "sm", "ar", "ci", "ca", "br", "ti", "ba", "to", "ra", "fa", "yo", "ow", "sn",
                "ya", "cr", "po", "fe", "ho", "ma", "re", "or", "rn", "au", "ur", "rh", "sr", "tc",
                "lt", "lo", "as", "fr", "nb", "yb", "if", "pb", "ge", "th", "pm", "rb", "sh", "co",
                "ga", "li", "ha", "hz", "no", "bi", "di", "hi", "qa", "pi", "os", "uh", "wm", "an",
                "me", "mo", "na", "la", "st", "er", "sc", "ne", "mn", "mi", "am", "ex", "pt", "io",
                "be", "fm", "ta", "tb", "ni", "mr", "pa", "he", "lr", "sq", "ye",
            ],
            expected: 5,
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
            Cell::new("Route / Dict Size")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Expected")
                .fg(Color::Magenta)
                .add_attribute(Attribute::Bold),
            Cell::new("Observed")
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

        let word_list_owned: Vec<String> = tc.word_list.iter().map(|&s| s.to_string()).collect();
        let state_snapshot =
            visualize_word_ladder_input(tc.begin_word, tc.end_word, &word_list_owned);
        print_panel(
            &format!("🔍 State-Space Input — {} ({})", tc.id, tc.description),
            &state_snapshot,
            Color::Blue,
        );

        println!(
            "{}",
            "  ┌── Learner Debug Stream (println! / dbg!) ──────────────────".dimmed()
        );
        let start = Instant::now();
        let begin_owned = tc.begin_word.to_string();
        let end_owned = tc.end_word.to_string();
        let dict_clone = word_list_owned.clone();
        let exec_res = run_captured(|| Solution::ladder_length(begin_owned, end_owned, dict_clone));
        let elapsed_us = start.elapsed().as_micros();
        println!(
            "{}",
            "  └────────────────────────────────────────────────────────────".dimmed()
        );

        let route_col = format!(
            "{} -> {} (W={})",
            tc.begin_word,
            tc.end_word,
            tc.word_list.len()
        );

        match exec_res {
            Ok(actual) => {
                let inv_res = validate_word_ladder_invariants(
                    tc.begin_word,
                    tc.end_word,
                    &word_list_owned,
                    actual,
                    tc.expected,
                );
                let is_match = actual == tc.expected && inv_res.is_ok();

                let obs_str = format!("{actual}");
                let exp_str = format!("{}", tc.expected);

                if is_match {
                    passed_count += 1;
                    println!(
                        "  {} {} — Sequence Words: {} ({elapsed_us} µs)",
                        "✔ PASSED:".bold().bright_green(),
                        tc.id.bold(),
                        obs_str.bright_green()
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(&route_col),
                        Cell::new(&exp_str).fg(Color::Green),
                        Cell::new(&obs_str).fg(Color::Green),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("PASSED")
                            .fg(Color::Green)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                } else {
                    let inv_err = inv_res.err();
                    render_diagnostic_diff(
                        tc.id,
                        tc.description,
                        &exp_str,
                        &obs_str,
                        &state_snapshot,
                        inv_err.as_deref(),
                        None,
                    );
                    summary_table.add_row(vec![
                        Cell::new(tc.id)
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold),
                        Cell::new(tc.description),
                        Cell::new(&route_col),
                        Cell::new(&exp_str).fg(Color::Green),
                        Cell::new(&obs_str).fg(Color::Red),
                        Cell::new(format!("{elapsed_us} µs")).set_alignment(CellAlignment::Right),
                        Cell::new("FAILED")
                            .fg(Color::Red)
                            .add_attribute(Attribute::Bold)
                            .set_alignment(CellAlignment::Center),
                    ]);
                }
            }
            Err(crash) => {
                let exp_str = format!("{}", tc.expected);
                render_diagnostic_diff(
                    tc.id,
                    tc.description,
                    &exp_str,
                    "RUNTIME PANIC / UNIMPLEMENTED",
                    &state_snapshot,
                    None,
                    Some(&crash),
                );
                summary_table.add_row(vec![
                    Cell::new(tc.id)
                        .fg(Color::Yellow)
                        .add_attribute(Attribute::Bold),
                    Cell::new(tc.description),
                    Cell::new(&route_col),
                    Cell::new(&exp_str).fg(Color::Green),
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
        "📊 BENCHMARK EXECUTION SUMMARY".bold().bright_magenta()
    );
    println!("{summary_table}");

    let all_passed = passed_count == total_count;
    if all_passed {
        print_panel(
            "🏆 Execution Status — Word Ladder Invariants Verified",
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
                "Compare Expected Length vs. Inner Actual Reality, Diff, and Crash Source Line."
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
