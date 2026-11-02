#![allow(unused)]
//! ==============================================================================
//! ⛰️ SECTION 0: PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ==============================================================================
//! PROBLEM: LeetCode #347 — Top K Frequent Elements (Medium)
//! ARCHETYPE: Domain 2 — Archetype 02 (Two-Stage Counter + Gatekeeper)
//!
//! CONSTRAINTS:
//! - 1 <= nums.len() <= 10^5
//! - -10^4 <= nums[i] <= 10^4
//! - k is in the range [1, the number of unique elements in the array].
//! - It is guaranteed that the answer is unique (in terms of the top K frequent set).
//! - Your algorithm's time complexity must be better than O(N log N), where N is the array's size.
//!
//! CORE INVARIANTS:
//! 1. Two-Stage Decoupling:
//!    - Stage 1 (Frequency Tally): Scan all N elements once into a `HashMap<i32, i32>`
//!      to compute accurate total frequencies in O(N) time.
//!    - Stage 2 (Size-K Min-Heap Gatekeeper): Stream the U unique (val, freq) pairs into
//!      a Min-Heap of capacity K.
//! 2. Inverted Tuple Ordering:
//!    - We want the K elements with HIGHEST frequencies.
//!    - Opposite-Heap Law: Maintain a MIN-HEAP of size K.
//!    - In Rust, tuples compare from index 0. We store `(Reverse(freq), val)` so the heap
//!      orders by frequency and keeps the LEAST frequent top-K winner at `heap.peek()`.
//! 3. Bounded Heap Eviction:
//!    - When heap.len() exceeds K, call `heap.pop()` to evict the lowest frequency.
//!    - Alternatively, check `if freq > min_heap.peek().unwrap().0.0` before pushing.
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - WHAT: `counts.entry(num).or_insert(0)`
//!   WHY: In-place hash map counter that avoids double hashing (`contains_key` followed by `insert`).
//! - WHAT: `BinaryHeap<(Reverse<i32>, i32)>`
//!   WHY: Tuple where index 0 is `Reverse(freq)` and index 1 is `val`. Rust compares index 0 first.
//! - WHAT: `min_heap.into_iter().map(|(_, val)| val).collect()`
//!   WHY: Consumes the heap, discards the frequencies, and creates the final `Vec<i32>` return
//!        with zero intermediate allocations.
//!
//! COMMANDS:
//! Run tests:  cargo test --bin 06_lc347_top_k_frequent -- --nocapture
//! Run binary: cargo run --bin 06_lc347_top_k_frequent

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

fn main() {
    println!(
        "🦀 Run `cargo test --bin 06_lc347_top_k_frequent -- --nocapture` to test your solution!"
    );
}

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (Standard library `HashMap`, `BinaryHeap`, and `Reverse` are used)

// ==============================================================================
// 🛠️ SECTION 2: TEST HARNESS BUILDERS & RICH ASCII STATE VISUALIZERS (DO NOT MODIFY)
// ==============================================================================

/// Visualizes the frequency map and size-K Min-Heap gatekeeper state.
pub fn format_counter_gatekeeper(
    counts: &HashMap<i32, i32>,
    min_heap: &BinaryHeap<(Reverse<i32>, i32)>,
    k: usize,
) -> String {
    let mut heap_items: Vec<(i32, i32)> = min_heap
        .iter()
        .map(|&(Reverse(freq), val)| (val, freq))
        .collect();
    heap_items.sort_unstable_by_key(|&(_, freq)| freq);

    format!(
        "Total Unique: {} | Heap [{}/{}]: {:?}",
        counts.len(),
        min_heap.len(),
        k,
        heap_items
    )
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (Sacred Zone — Implement Method Here)
// ==============================================================================

pub struct Solution;

impl Solution {
    // WHAT: Finds the K most frequent elements using a 2-stage HashMap -> Min-Heap pipeline.
    // WHY: O(N + U log K) time and O(U + K) space beats O(N log N) full sorting.
    // MENTAL BRIDGE: Tally election ballots first (HashMap), then award podium seats (Size-K Min-Heap).
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        // problem demands better than o(n log n) -to- o(n log k)
        // so instead of building frequency then making sorting on behalf of frequencies is o(n log n)
        // we have to opt for 2 stage heap pipeline !!
        //
        // stage 1 build freq map !!
        // stage 2 propagate heap using the tuple(freq, val) !! from freq map !!
        //

        // stage 1
        //              // {val : freq}
        let freq_map = nums
            .iter()
            .fold(HashMap::<i32, i32>::new(), |mut frequency_map, num| {
                *frequency_map.entry(*num).or_insert(0) += 1;
                frequency_map
            });

        // stage 2
        //                              (freq,   value)
        let mut min_heap: BinaryHeap<(Reverse<i32>, i32)> =
            BinaryHeap::with_capacity((k + 1) as usize);

        for candidate_pair in freq_map {
            if min_heap.len() < k as usize {
                // flip the candidate_pair because of (freq : val)
                min_heap.push((Reverse(candidate_pair.1), candidate_pair.0));
            } else {
                let mut peak_candidate_pair = min_heap.peek_mut().unwrap();
                // candidate wins
                if candidate_pair.1 > peak_candidate_pair.0.0 {
                    *peak_candidate_pair = (Reverse(candidate_pair.1), candidate_pair.0);
                }
            }
        }

        // now drain that heap and collect the candidates only ignore the freq its not demanded by
        // the problem !!
        min_heap
            .into_iter()
            .map(|(freq, val)| val)
            .collect::<Vec<i32>>()
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE & DESCRIPTIVE DIAGNOSTIC TEST SUITE (DO NOT MODIFY)
// ==============================================================================
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn assert_set_eq(mut observed: Vec<i32>, mut expected: Vec<i32>, test_name: &str) {
        observed.sort_unstable();
        expected.sort_unstable();
        assert_eq!(
            observed, expected,
            "❌ {} Failed! Expected set {:?}, but observed {:?}",
            test_name, expected, observed
        );
    }

    #[test]
    fn test_1_standard_case() {
        println!("\n🔍 [TEST 1] Standard Array: [1, 1, 1, 2, 2, 3] with K = 2...");
        let nums = vec![1, 1, 1, 2, 2, 3];
        let k = 2;
        let expected = vec![1, 2];

        println!("   ► Input Array : {:?}", nums);
        println!("   ► Target K    : {} most frequent", k);
        println!("   ► Expected    : {:?}", expected);

        let result = Solution::top_k_frequent(nums, k);
        println!("   ► Observed    : {:?}", result);

        assert_set_eq(result, expected, "[TEST 1]");
        println!("   ✅ [TEST 1] Passed!\n");
    }

    #[test]
    fn test_2_single_element() {
        println!("\n🔍 [TEST 2] Single Element: [1] with K = 1...");
        let nums = vec![1];
        let k = 1;
        let expected = vec![1];

        let result = Solution::top_k_frequent(nums, k);
        println!("   ► Observed    : {:?}", result);

        assert_set_eq(result, expected, "[TEST 2]");
        println!("   ✅ [TEST 2] Passed!\n");
    }

    #[test]
    fn test_3_negative_numbers() {
        println!("\n🔍 [TEST 3] Array with Negatives: [4, 1, -1, 2, -1, 2, 3] with K = 2...");
        // Frequencies: -1: 2, 2: 2, 4: 1, 1: 1, 3: 1
        // Top 2 most frequent are -1 and 2
        let nums = vec![4, 1, -1, 2, -1, 2, 3];
        let k = 2;
        let expected = vec![-1, 2];

        println!("   ► Input Array : {:?}", nums);
        println!("   ► Target K    : {} most frequent", k);
        println!("   ► Expected    : {:?}", expected);

        let result = Solution::top_k_frequent(nums, k);
        println!("   ► Observed    : {:?}", result);

        assert_set_eq(result, expected, "[TEST 3]");
        println!("   ✅ [TEST 3] Passed!\n");
    }

    #[test]
    fn test_4_all_same_frequency() {
        println!(
            "\n🔍 [TEST 4] All Unique Elements (Same Frequency 1): [10, 20, 30] with K = 1..."
        );
        let nums = vec![10, 20, 30];
        let k = 1;

        let result = Solution::top_k_frequent(nums, k);
        println!("   ► Observed    : {:?}", result);

        assert_eq!(
            result.len(),
            1,
            "❌ [TEST 4] Failed: Expected exactly 1 element in top-1 frequent!"
        );
        let valid_choices: HashSet<i32> = [10, 20, 30].into_iter().collect();
        assert!(
            valid_choices.contains(&result[0]),
            "❌ [TEST 4] Failed: Result {} not in original elements!",
            result[0]
        );
        println!("   ✅ [TEST 4] Passed!\n");
    }

    #[test]
    fn test_5_k_equals_unique_count() {
        println!("\n🔍 [TEST 5] K Equals Unique Count: [1, 2, 2, 3, 3, 3] with K = 3...");
        let nums = vec![1, 2, 2, 3, 3, 3];
        let k = 3;
        let expected = vec![1, 2, 3];

        let result = Solution::top_k_frequent(nums, k);
        println!("   ► Observed    : {:?}", result);

        assert_set_eq(result, expected, "[TEST 5]");
        println!("   ✅ [TEST 5] Passed!\n");
    }
}
