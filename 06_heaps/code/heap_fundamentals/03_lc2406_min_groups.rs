#![allow(unused)]
//! ==============================================================================
//! ⛰️ SECTION 0: PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ==============================================================================
//! PROBLEM: LeetCode #2406 — Divide Intervals Into Minimum Number of Groups (Medium)
//! (The 100% Free Equivalent of Meeting Rooms II / Conference Room Allocator)
//!
//! CONSTRAINTS:
//! - 1 <= intervals.len() <= 10^5
//! - intervals[i].len() == 2
//! - 1 <= left_i <= right_i <= 10^6
//!
//! CORE INVARIANTS:
//! 1. Chronological Processing:
//!    - Must sort intervals by `start` time ascending (`left_i`).
//! 2. Min-Heap of Active Resource End-Times:
//!    - Min-Heap stores the departure/end time (`right_i`) of each active group.
//!    - Root of Min-Heap represents the group that frees up the EARLIEST.
//! 3. Inclusive Intersection Rule:
//!    - Intervals are INCLUSIVE `[left, right]`.
//!    - If `earliest_end < current_start`, the group is completely free:
//!      Pop `earliest_end` and reuse the group with `current_end`.
//!    - If `earliest_end >= current_start`, all existing groups are still occupied:
//!      Allocate a brand new group by pushing `current_end`.
//! 4. Minimum Groups Needed = Peak Heap Size (`heap.len()`).
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - Unstable Sorting: Use `intervals.sort_unstable_by_key(|x| x[0])` for cache-hot,
//!   in-place O(N log N) sorting without allocating memory.
//! - Min-Heap with `Reverse<T>`:
//!   `BinaryHeap` is a Max-Heap. Wrap values in `std::cmp::Reverse` for a zero-cost Min-Heap:
//!   `use std::cmp::Reverse;`
//!   `let mut min_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::new();`
//! - Peeking the Root:
//!   `if let Some(&Reverse(earliest_end)) = min_heap.peek() { ... }`
//!
//! COMMANDS:
//! Run tests:  cargo test --bin 03_lc2406_min_groups -- --nocapture
//! Run binary: cargo run --bin 03_lc2406_min_groups

use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    println!(
        "🦀 Run `cargo test --bin 03_lc2406_min_groups -- --nocapture` to test your solution!"
    );
}

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (Standard library `std::collections::BinaryHeap` with `std::cmp::Reverse` is used)

// ==============================================================================
// 🛠️ SECTION 2: TEST HARNESS BUILDERS & RICH ASCII STATE VISUALIZERS (DO NOT MODIFY)
// ==============================================================================

pub fn format_min_heap(heap: &BinaryHeap<Reverse<i32>>) -> String {
    let mut clone = heap.clone();
    let mut elements = Vec::new();
    while let Some(Reverse(val)) = clone.pop() {
        elements.push(val);
    }
    format!("{:?}", elements)
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (Sacred Zone — Implement Method Here)
// ==============================================================================

pub struct Solution;

impl Solution {
    pub fn min_groups(mut intervals: Vec<Vec<i32>>) -> i32 {
        // todo!("Implement min_groups using Min-Heap with Reverse<i32> here!")
        // first sort ascending the all intervals basis of their start !! because first group would be created
        // on based on smallest and then the all the groups would be compared between the end of the
        // current groups !!

        // sort using Pattern-defeating Quicksort based on the start !!
        intervals.sort_unstable_by_key(|group| group[0]);
        println!("{intervals:?}");
        // this is max heap must use the reverse wrapper struct while passing the i32 into it
        // to make it acts like min heap wrap i32 into reverse in order to reverse the ord trait
        // implementations !!
        let mut groups_heap = BinaryHeap::<Reverse<i32>>::new();
        for g in (0..intervals.len()) {
            // push the end !! because the upcomming group start (entering) is based on when the previous group is leaving
            // push the end if upcomming start < end of settled prevuous that would required extra room because of overlap !!
            if groups_heap.is_empty() {
                groups_heap.push(Reverse(intervals[g][1]));
            // existing lowest group's end time >= start time of upcomming group do not bother to
            // (yes this question demands inclusiveness that end(5) >= start(5) so start have to
            // allocate new room)
            // check others our group have to allocated room !!
            } else if groups_heap.peek().unwrap().0 >= intervals[g][0] {
                groups_heap.push(Reverse(intervals[g][1]));
            } else {
                // that means the existing lowest end's < start of upcomming group so that group can
                // replace it !!
                groups_heap.pop();
                groups_heap.push(Reverse(intervals[g][1]));
            }
        }
        groups_heap.len() as i32
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE DIAGNOSTIC TEST SUITE (#[cfg(test)])
// ==============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_01_standard_example_1() {
        println!("\n🔍 [TEST 1] Standard Example 1 (Multiple Overlaps)...");
        let intervals = vec![vec![5, 10], vec![6, 8], vec![1, 5], vec![2, 3], vec![1, 10]];
        println!("   ► Input Intervals: {:?}", intervals);

        let result = Solution::min_groups(intervals);
        println!("   ► Observed Result: {}", result);
        assert_eq!(result, 3, "❌ Invariant Broken: Expected 3 groups!");
        println!("   ✅ Test 1 Passed!");
    }

    #[test]
    fn test_02_no_overlaps() {
        println!("\n🔍 [TEST 2] Disjoint Intervals (Zero Overlap)...");
        let intervals = vec![vec![1, 3], vec![5, 6], vec![8, 10], vec![11, 13]];
        println!("   ► Input Intervals: {:?}", intervals);

        let result = Solution::min_groups(intervals);
        println!("   ► Observed Result: {}", result);
        assert_eq!(
            result, 1,
            "❌ Invariant Broken: Disjoint intervals require only 1 group!"
        );
        println!("   ✅ Test 2 Passed!");
    }

    #[test]
    fn test_03_inclusive_touching_boundary() {
        println!("\n🔍 [TEST 3] Inclusive Touching Boundary [1, 5] and [5, 10]...");
        // Point 5 is shared, so they intersect and CANNOT be in the same group!
        let intervals = vec![vec![1, 5], vec![5, 10]];
        println!("   ► Input Intervals: {:?}", intervals);

        let result = Solution::min_groups(intervals);
        println!("   ► Observed Result: {}", result);
        assert_eq!(
            result, 2,
            "❌ Invariant Broken: Inclusive endpoints intersect, requiring 2 groups!"
        );
        println!("   ✅ Test 3 Passed!");
    }

    #[test]
    fn test_04_single_interval() {
        println!("\n🔍 [TEST 4] Single Interval Boundary...");
        let intervals = vec![vec![1, 1]];
        println!("   ► Input Intervals: {:?}", intervals);

        let result = Solution::min_groups(intervals);
        println!("   ► Observed Result: {}", result);
        assert_eq!(
            result, 1,
            "❌ Invariant Broken: Single interval requires 1 group!"
        );
        println!("   ✅ Test 4 Passed!");
    }

    #[test]
    fn test_05_all_identical_intervals() {
        println!("\n🔍 [TEST 5] Completely Identical Overlapping Intervals...");
        let intervals = vec![vec![1, 10], vec![1, 10], vec![1, 10]];
        println!("   ► Input Intervals: {:?}", intervals);

        let result = Solution::min_groups(intervals);
        println!("   ► Observed Result: {}", result);
        assert_eq!(
            result, 3,
            "❌ Invariant Broken: 3 identical intervals require 3 separate groups!"
        );
        println!("   ✅ Test 5 Passed!");
    }
}
