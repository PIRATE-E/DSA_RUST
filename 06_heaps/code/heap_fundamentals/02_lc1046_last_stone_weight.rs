#![allow(unused)]
//! ==============================================================================
//! ⛰️ SECTION 0: PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ==============================================================================
//! PROBLEM: LeetCode #1046 — Last Stone Weight (Easy)
//!
//! CONSTRAINTS:
//! - 1 <= stones.len() <= 30
//! - 1 <= stones[i] <= 1000
//!
//! CORE INVARIANTS:
//! 1. Simulation Loop:
//!    - While heap.len() >= 2:
//!      - Pop largest stone `y`
//!      - Pop second largest stone `x` (where y >= x)
//!      - If y != x, push `y - x` back into heap.
//! 2. Terminal State:
//!    - If heap has 1 stone, return it.
//!    - If heap is empty (mutual annihilation), return 0.
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - Native Max-Heap: `std::collections::BinaryHeap<i32>` is a Max-Heap by default!
//!   Unlike Python's `heapq` (which requires negating `[-x for x in stones]`),
//!   Rust gives you the largest element directly on `pop()`.
//! - O(N) Construction: `BinaryHeap::from(stones)` calls Floyd's bottom-up
//!   algorithm in-place (the exact algorithm you just implemented in `MaxHeap::from_vec`!).
//! - Owned Pops: `heap.pop()` returns `Option<T>` with ownership, so you can do:
//!   `heap.pop().unwrap_or(0)` at the end.
//!
//! COMMANDS:
//! Run tests:  cargo test --bin 02_lc1046_last_stone_weight -- --nocapture
//! Run binary: cargo run --bin 02_lc1046_last_stone_weight

use std::collections::BinaryHeap;

fn main() {
    println!(
        "🦀 Run `cargo test --bin 02_lc1046_last_stone_weight -- --nocapture` to test your solution!"
    );
}

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (Standard library `std::collections::BinaryHeap<i32>` is used)

// ==============================================================================
// 🛠️ SECTION 2: TEST HARNESS BUILDERS & RICH ASCII STATE VISUALIZERS (DO NOT MODIFY)
// ==============================================================================

pub fn format_heap(heap: &BinaryHeap<i32>) -> String {
    let mut clone = heap.clone();
    let mut elements = Vec::new();
    while let Some(val) = clone.pop() {
        elements.push(val);
    }
    format!("{:?}", elements)
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (Sacred Zone — Implement Method Here)
// ==============================================================================

pub struct Solution;

impl Solution {
    pub fn last_stone_weight(mut stones: Vec<i32>) -> i32 {
        // use heap to pick stone_n1 stone_n2
        if !(stones.len() > 1) {
            // return 0 or last and first one !!
            return stones.pop().unwrap_or(0);
        }
        let mut heap_stones = BinaryHeap::from(stones);
        while heap_stones.len() >= 2 {
            // upto when there are 2 stones !!
            let stone_n1 = heap_stones.pop().unwrap();
            let stone_n2 = heap_stones.pop().unwrap();

            let debri = stone_n1 - stone_n2;
            if debri != 0 {
                heap_stones.push(debri);
            }
        }
        // if all stones made neutral to every body around them !!
        // because we are strictly appending all non zero so if last were [2,2] there zero never pushed, making heap empty in the end
        heap_stones.pop().unwrap_or(0)
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE DIAGNOSTIC TEST SUITE (#[cfg(test)])
// ==============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_01_standard_example() {
        println!("\n🔍 [TEST 1] Standard Collision Simulation...");
        let stones = vec![2, 7, 4, 1, 8, 1];
        println!("   ► Input Stones: {:?}", stones);

        let result = Solution::last_stone_weight(stones);
        println!("   ► Observed Result: {}", result);
        assert_eq!(result, 1, "❌ Invariant Broken: Expected 1!");
        println!("   ✅ Test 1 Passed!");
    }

    #[test]
    fn test_02_single_stone() {
        println!("\n🔍 [TEST 2] Single Stone Boundary...");
        let stones = vec![1];
        println!("   ► Input Stones: {:?}", stones);

        let result = Solution::last_stone_weight(stones);
        println!("   ► Observed Result: {}", result);
        assert_eq!(result, 1, "❌ Invariant Broken: Expected 1!");
        println!("   ✅ Test 2 Passed!");
    }

    #[test]
    fn test_03_total_annihilation() {
        println!("\n🔍 [TEST 3] Total Mutual Annihilation...");
        let stones = vec![2, 2];
        println!("   ► Input Stones: {:?}", stones);

        let result = Solution::last_stone_weight(stones);
        println!("   ► Observed Result: {}", result);
        assert_eq!(
            result, 0,
            "❌ Invariant Broken: Expected 0 when all stones destroy each other!"
        );
        println!("   ✅ Test 3 Passed!");
    }

    #[test]
    fn test_04_three_equal_stones() {
        println!("\n🔍 [TEST 4] Three Equal Stones...");
        let stones = vec![3, 3, 3];
        println!("   ► Input Stones: {:?}", stones);

        let result = Solution::last_stone_weight(stones);
        println!("   ► Observed Result: {}", result);
        assert_eq!(result, 3, "❌ Invariant Broken: Expected 3!");
        println!("   ✅ Test 4 Passed!");
    }

    #[test]
    fn test_05_decreasing_stones() {
        println!("\n🔍 [TEST 5] Decreasing Sequence...");
        let stones = vec![10, 4, 2, 1];
        println!("   ► Input Stones: {:?}", stones);

        let result = Solution::last_stone_weight(stones);
        println!("   ► Observed Result: {}", result);
        assert_eq!(result, 3, "❌ Invariant Broken: Expected 3!");
        println!("   ✅ Test 5 Passed!");
    }
}
