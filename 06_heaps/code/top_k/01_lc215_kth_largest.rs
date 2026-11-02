#![allow(unused)]
//! ==============================================================================
//! ⛰️ SECTION 0: PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ==============================================================================
//! PROBLEM: LeetCode #215 — Kth Largest Element in an Array (Medium)
//! ARCHETYPE: Domain 2 — Archetype 01 (Scalar Size-K Gatekeeper)
//!
//! CONSTRAINTS:
//! - 1 <= k <= nums.len() <= 10^5
//! - -10^4 <= nums[i] <= 10^4
//! - Can you solve it in O(N log K) time and O(K) space without full sorting?
//!
//! CORE INVARIANTS (The Opposite-Heap Gatekeeper Law):
//! 1. Opposite Polarity Invariant:
//!    - To retain the K LARGEST elements, maintain a MIN-HEAP of capacity K.
//!    - The root of the Min-Heap is always the SMALLEST of the top K winners.
//!    - This root acts as the gatekeeper threshold.
//! 2. Size Bounding Invariant:
//!    - Heap length never exceeds K.
//!    - When heap.len() == K, any newcomer candidate x <= root can be discarded in O(1).
//!    - If candidate x > root, push candidate and evict the old root in O(log K).
//!    - (Alternative simpler invariant: unconditionally push, and if len > K, pop).
//! 3. Final State Contract:
//!    - When all N stream elements are processed, the root `min_heap.peek()` is the
//!      exact K-th largest element overall!
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - WHAT: `BinaryHeap<Reverse<T>>`
//!   WHY: Rust's std::collections::BinaryHeap is a Max-Heap by default. Wrapping
//!        values in `std::cmp::Reverse` reverses ordering to form a zero-cost Min-Heap.
//! - WHAT: Pre-allocation with `BinaryHeap::with_capacity((k + 1) as usize)`
//!   WHY: Allocates a contiguous buffer upfront so the heap vector never reallocates on the heap.
//! - WHAT: `.peek().unwrap().0`
//!   WHY: `Reverse<T>` is a tuple struct `Reverse(pub T)`. Access the inner scalar payload using `.0`.
//!
//! COMMANDS:
//! Run tests:  cargo test --bin 05_lc215_kth_largest -- --nocapture
//! Run binary: cargo run --bin 05_lc215_kth_largest

use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    println!(
        "🦀 Run `cargo test --bin 05_lc215_kth_largest -- --nocapture` to test your solution!"
    );
}

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (Standard library `std::collections::BinaryHeap` and `std::cmp::Reverse` are used)

// ==============================================================================
// 🛠️ SECTION 2: TEST HARNESS BUILDERS & RICH ASCII STATE VISUALIZERS (DO NOT MODIFY)
// ==============================================================================

/// Visualizes the internal contents and threshold of a size-K Min-Heap gatekeeper.
pub fn format_gatekeeper(min_heap: &BinaryHeap<Reverse<i32>>, k: usize) -> String {
    // Extract elements without mutating the caller's heap
    let mut elements: Vec<i32> = min_heap.iter().map(|&Reverse(val)| val).collect();
    elements.sort_unstable(); // Sort for clean visual display (smallest to largest)

    let threshold = min_heap.peek().map(|&Reverse(v)| v);
    format!(
        "Heap [{}/{} slots] | Weakest VIP (Door Threshold): {:?} | VIPs Inside: {:?}",
        min_heap.len(),
        k,
        threshold,
        elements
    )
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (Sacred Zone — Implement Method Here)
// ==============================================================================

// use std::cmp::Reverse;
// use std::collections::BinaryHeap;
pub struct Solution;

impl Solution {
    // WHAT: Finds the K-th largest element using a size-K Min-Heap gatekeeper.
    // WHY: Bounding heap capacity to K guarantees O(N log K) time and O(K) space.
    // MENTAL BRIDGE: The weakest VIP sits at the door (root). If someone richer arrives,
    //               the weakest gets evicted!
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        // we got len == N
        // in order to return the kth largest maintain the min hip of len == K
        // replace the root on the candidate element > heap[0] then downshift the heap[0] if the min
        // heap is not satisfied !!
        // rust got Max-Heap only as the std library we would use Reverse struct which reverse the
        // comprision

        let mut min_k_heap = BinaryHeap::<Reverse<i32>>::with_capacity((k + 1) as usize);

        for &num in &nums {
            if min_k_heap.len() < k as usize {
                min_k_heap.push(Reverse(num));
            } else {
                if num > min_k_heap.peek().unwrap().0 {
                    // even tho it said swap with root but we have to pop the root and then push the
                    // candidate !! for idiomatic way !
                    // min_k_heap.pop();
                    // min_k_heap.push(Reverse(num));
                    // -- but we got rust another single shift down instead of shift up way
                    // we can use peek_mut where we trigger the inplace mutating the root and
                    // make the shift down to the swapped value !! cause less shifts

                    let mut top = min_k_heap.peek_mut().unwrap();
                    *top = Reverse(num);
                    // when the top gaurd goes out of the scope it would trigger the shift down !!
                    // on on drop trait triggered !!
                }
            }
        }

        // the K-th largest is the root of the min heap !!
        min_k_heap.pop().unwrap().0
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE & DESCRIPTIVE DIAGNOSTIC TEST SUITE (DO NOT MODIFY)
// ==============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1_standard_kth_largest() {
        println!("\n🔍 [TEST 1] Standard Array: [3, 2, 1, 5, 6, 4] with K = 2...");
        let nums = vec![3, 2, 1, 5, 6, 4];
        let k = 2;
        let expected = 5;

        println!("   ► Input Array : {:?}", nums);
        println!("   ► Target K    : {} (2nd Largest)", k);
        println!("   ► Expected    : {}", expected);

        let result = Solution::find_kth_largest(nums, k);
        println!("   ► Observed    : {}", result);

        assert_eq!(
            result, expected,
            "❌ Test 1 Failed: Expected 2nd largest to be {} but observed {}",
            expected, result
        );
        println!("   ✅ [TEST 1] Passed!\n");
    }

    #[test]
    fn test_2_array_with_duplicates() {
        println!("\n🔍 [TEST 2] Array with Duplicates: [3, 2, 3, 1, 2, 4, 5, 5, 6] with K = 4...");
        let nums = vec![3, 2, 3, 1, 2, 4, 5, 5, 6];
        let k = 4;
        let expected = 4;

        println!("   ► Input Array : {:?}", nums);
        println!("   ► Target K    : {} (4th Largest)", k);
        println!("   ► Expected    : {}", expected);

        let result = Solution::find_kth_largest(nums, k);
        println!("   ► Observed    : {}", result);

        assert_eq!(
            result, expected,
            "❌ Test 2 Failed: Expected 4th largest to be {} but observed {}",
            expected, result
        );
        println!("   ✅ [TEST 2] Passed!\n");
    }

    #[test]
    fn test_3_single_element() {
        println!("\n🔍 [TEST 3] Single Element Array: [1] with K = 1...");
        let nums = vec![1];
        let k = 1;
        let expected = 1;

        let result = Solution::find_kth_largest(nums, k);
        println!("   ► Observed    : {}", result);

        assert_eq!(
            result, expected,
            "❌ Test 3 Failed on single element array!"
        );
        println!("   ✅ [TEST 3] Passed!\n");
    }

    #[test]
    fn test_4_k_equals_array_length_finding_min() {
        println!("\n🔍 [TEST 4] K equals Array Length: [7, 10, 4, 3, 20, 15] with K = 6...");
        let nums = vec![7, 10, 4, 3, 20, 15];
        let k = 6; // 6th largest out of 6 elements is the absolute minimum (3)
        let expected = 3;

        println!("   ► Input Array : {:?}", nums);
        println!("   ► Target K    : {} (6th Largest = Minimum)", k);
        println!("   ► Expected    : {}", expected);

        let result = Solution::find_kth_largest(nums, k);
        println!("   ► Observed    : {}", result);

        assert_eq!(
            result, expected,
            "❌ Test 4 Failed: Kth largest where K == len should yield absolute minimum!"
        );
        println!("   ✅ [TEST 4] Passed!\n");
    }

    #[test]
    fn test_5_negative_numbers() {
        println!("\n🔍 [TEST 5] Negative Numbers: [-1, -2, 0, 5, -5] with K = 3...");
        let nums = vec![-1, -2, 0, 5, -5];
        let k = 3;
        // Sorted descending: [5, 0, -1, -2, -5] -> 3rd largest is -1
        let expected = -1;

        println!("   ► Input Array : {:?}", nums);
        println!("   ► Target K    : {} (3rd Largest)", k);
        println!("   ► Expected    : {}", expected);

        let result = Solution::find_kth_largest(nums, k);
        println!("   ► Observed    : {}", result);

        assert_eq!(
            result, expected,
            "❌ Test 5 Failed: Negative numbers ordering mismatch!"
        );
        println!("   ✅ [TEST 5] Passed!\n");
    }
}
