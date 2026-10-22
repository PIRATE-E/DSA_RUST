#![allow(unused)]
//! ==============================================================================
//! ⛰️ SECTION 0: PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ==============================================================================
//! PROBLEM: Build a Binary Max-Heap from Scratch in Rust
//!
//! CORE INVARIANTS:
//! 1. Complete Binary Tree: Backed by a contiguous `Vec<T>` with ZERO pointer indirection.
//! 2. 0-Indexed Arithmetic Navigation:
//!    - Parent(i)      = (i - 1) / 2      [for i > 0]
//!    - LeftChild(i)   = 2 * i + 1
//!    - RightChild(i)  = 2 * i + 2
//!    - Leaf Boundary  = N / 2 .. N       [nodes from N/2 to N-1 have NO children]
//! 3. Max-Heap Order Invariant:
//!    - For every node at index `i`, data[Parent(i)] >= data[i].
//!    - Root at index `0` is always the global maximum.
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - Contiguous Memory: Nodes live inline in `Vec<T>`, giving L1/L2 cache prefetching.
//! - In-Place Swapping: Use `self.data.swap(i, j)` to mutate places without moving elements.
//! - Slice Bounds Safety: Always guard children comparisons with `left < len` and `right < len`.
//! - Safe `usize` Arithmetic: Guard parent calculations with `while idx > 0` to prevent underflow.
//!
//! COMMANDS:
//! Run tests:  cargo test --bin 01_scratch_heap -- --nocapture
//! Run binary: cargo run --bin 01_scratch_heap

use std::cmp::max;

fn main() {
    println!("🦀 Run `cargo test --bin 01_scratch_heap -- --nocapture` to test your MaxHeap!");
}

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaxHeap<T> {
    pub(crate) data: Vec<T>,
}

// ==============================================================================
// 🛠️ SECTION 2: TEST HARNESS BUILDERS & RICH ASCII STATE VISUALIZERS (DO NOT MODIFY)
// ==============================================================================

pub fn visualize_heap_tree<T: std::fmt::Display>(arr: &[T]) -> String {
    if arr.is_empty() {
        return String::from("   (Empty Heap)\n");
    }

    let mut out = String::new();
    let n = arr.len();
    let mut level = 0;
    let mut level_nodes = 1;
    let mut i = 0;

    while i < n {
        let indent = " ".repeat((4 - level.min(3)) * 3);
        out.push_str(&format!("   Level {}: {}", level, indent));
        for _ in 0..level_nodes {
            if i < n {
                out.push_str(&format!("[{:^3}] ", arr[i]));
                i += 1;
            }
        }
        out.push('\n');
        level += 1;
        level_nodes *= 2;
    }
    out
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (Sacred Zone — Implement Methods Here)
// ==============================================================================

impl<T: Ord> MaxHeap<T> {
    /// Creates an empty Max-Heap.
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    /// Creates an empty Max-Heap with pre-allocated capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
        }
    }

    /// Returns the number of elements in the heap.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns true if the heap contains no elements.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Read-only borrow of the root element in O(1) time without moving it.
    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    /// Access the underlying contiguous slice.
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    // -------------------------------------------------------------------------
    // 🎯 YOUR TASK: Implement the 4 core algorithmic methods below!
    // -------------------------------------------------------------------------

    /// Sifts the element at `idx` upward until parent >= child, or idx reaches 0.
    ///
    /// Algorithmic steps:
    /// 1. While idx > 0:
    ///    a. parent = (idx - 1) / 2
    ///    b. If self.data[idx] > self.data[parent]: swap them, and set idx = parent
    ///    c. Else: break!
    pub fn sift_up(&mut self, mut idx: usize) {
        // log n shift up !!
        while idx > 0 && idx < self.data.len() {
            let parent_idx = (idx - 1) / 2;
            if self.data[parent_idx] < self.data[idx] {
                self.data.swap(parent_idx, idx);
                // shift up from downwards to upwards
                idx = parent_idx;
            } else {
                break;
            }
        }
    }

    /// Sifts the element at `idx` downward until child <= parent, or idx is a leaf.
    ///
    /// Algorithmic steps:
    /// 1. Loop:
    ///    a. left = 2 * idx + 1, right = 2 * idx + 2
    ///    b. Find the index of the LARGEST element among idx, left, and right (guarding bounds!).
    ///    c. If largest != idx: swap idx and largest, and set idx = largest
    ///    d. Else: break!
    pub fn sift_down(&mut self, mut idx: usize) {
        // log n shift down !!
        let ln = self.data.len();

        while idx < ln {
            let child_idx_l = (2 * idx) + 1;
            let child_idx_r = (2 * idx) + 2;

            let strong_child = if child_idx_l > ln - 1 {
                // if left child > ln means no execution further !!
                break;
            } else {
                if child_idx_r > ln - 1 {
                    child_idx_l
                } else {
                    match self.data[child_idx_l] > self.data[child_idx_r] {
                        true => child_idx_l,
                        false => child_idx_r,
                    }
                }
            };
            if self.data[idx] < self.data[strong_child] {
                self.data.swap(idx, strong_child);
                // shift down from upwards to downupward
                idx = strong_child;
            } else {
                // child is now already parent than the child !!
                break;
            }
        }
    }

    /// Pushes a new element into the heap in O(log N) time.
    ///
    /// Algorithmic steps:
    /// 1. Append `val` to the end of self.data
    /// 2. Call self.sift_up on the new element's index (self.data.len() - 1)
    pub fn push(&mut self, val: T) {
        // on insertion there would shift up !!
        self.data.push(val);
        self.sift_up(self.data.len() - 1);
    }

    /// Pops and returns the maximum element (root) in O(log N) time.
    ///
    /// Algorithmic steps:
    /// 1. If self.is_empty(), return None.
    /// 2. Swap index 0 with the last index (self.data.len() - 1).
    /// 3. Pop the last element (this is our max!).
    /// 4. If the heap is not empty, call self.sift_down(0).
    /// 5. Return Some(max).
    pub fn pop(&mut self) -> Option<T> {
        let ln = self.data.len();
        if self.data.is_empty() {
            None
        } else {
            self.data.swap(0, ln - 1);
            let rs = self.data.pop();
            if !self.data.is_empty() {
                self.sift_down(0);
            }
            rs
        }
    }

    /// Floyd's O(N) linear-time bottom-up heap construction.
    ///
    /// Algorithmic steps:
    /// 1. Take ownership of `vec` as self.data.
    /// 2. If len <= 1, return Self.
    /// 3. Starting from the last internal node (len / 2 - 1) down to 0:
    ///    Call self.sift_down(i) on each!
    pub fn from_vec(mut vec: Vec<T>) -> Self {
        // O(n) heapify !
        let mut heap = Self { data: vec };
        let ln = heap.len();
        let mut idx = (ln / 2) - 1;

        // already that is 0-to-((n/2)-1)
        // ((n/2)-1..0) actually when start > end makes empty range by default !!
        for idx in (0..ln / 2).rev() {
            heap.sift_down(idx);
            // move backwards !
        }

        heap
    }
}

// ==============================================================================
// 🧪 SECTION 4: INTERACTIVE DIAGNOSTIC TEST SUITE (#[cfg(test)])
// ==============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_01_empty_and_peek() {
        println!("\n🔍 [TEST 1] Empty Heap and Peek Invariant...");
        let heap: MaxHeap<i32> = MaxHeap::new();
        assert_eq!(heap.len(), 0);
        assert!(heap.is_empty());
        assert_eq!(heap.peek(), None);
        println!("   ✅ Test 1 Passed: Empty heap behaves correctly.");
    }

    #[test]
    fn test_02_push_and_sift_up() {
        println!("\n🔍 [TEST 2] Push Elements & Sift-Up Invariant...");
        let mut heap = MaxHeap::new();
        let inputs = [10, 30, 20, 50, 40, 90, 80];

        for &x in &inputs {
            println!("   ► Pushing {} ...", x);
            heap.push(x);
        }

        println!("   ► Resulting Heap Array: {:?}", heap.as_slice());
        println!(
            "   ► Visual Heap Tree:\n{}",
            visualize_heap_tree(heap.as_slice())
        );

        // Invariant check: Root must be 90
        assert_eq!(heap.peek(), Some(&90), "Root must be 90 after all pushes!");
        assert_eq!(heap.len(), 7);

        // Invariant check: Every parent >= children
        for i in 0..heap.len() {
            let left = 2 * i + 1;
            let right = 2 * i + 2;
            if left < heap.len() {
                assert!(
                    heap.as_slice()[i] >= heap.as_slice()[left],
                    "MaxHeap invariant broken at left child: parent {} < child {}",
                    heap.as_slice()[i],
                    heap.as_slice()[left]
                );
            }
            if right < heap.len() {
                assert!(
                    heap.as_slice()[i] >= heap.as_slice()[right],
                    "MaxHeap invariant broken at right child: parent {} < child {}",
                    heap.as_slice()[i],
                    heap.as_slice()[right]
                );
            }
        }
        println!("   ✅ Test 2 Passed: Push and Sift-Up maintained Max-Heap invariant!");
    }

    #[test]
    fn test_03_pop_and_sift_down() {
        println!("\n🔍 [TEST 3] Pop Root & Sift-Down Invariant...");
        let mut heap = MaxHeap::new();
        for &x in &[10, 50, 30, 90, 40, 80, 20] {
            heap.push(x);
        }

        println!(
            "   ► Initial Heap Tree:\n{}",
            visualize_heap_tree(heap.as_slice())
        );

        let mut extracted = Vec::new();
        while let Some(val) = heap.pop() {
            println!("   ► Popped root: {}", val);
            extracted.push(val);
        }

        println!("   ► Extracted Sequence: {:?}", extracted);
        // Heap pop must yield strictly descending sorted order!
        assert_eq!(
            extracted,
            vec![90, 80, 50, 40, 30, 20, 10],
            "Extracting all elements from a MaxHeap must yield descending sorted order!"
        );
        assert!(heap.is_empty());
        println!(
            "   ✅ Test 3 Passed: Pop and Sift-Down extracted elements in perfect priority order!"
        );
    }

    #[test]
    fn test_04_floyd_from_vec_heapify() {
        println!("\n🔍 [TEST 4] Floyd's O(N) In-Place Heapify...");
        let raw = vec![20, 50, 10, 40, 90, 80];
        println!(
            "   ► Raw Array Before Heapify:\n{}",
            visualize_heap_tree(&raw)
        );

        let heap = MaxHeap::from_vec(raw);
        println!(
            "   ► Array After Floyd Heapify:\n{}",
            visualize_heap_tree(heap.as_slice())
        );

        // Invariant check: Root must be 90
        assert_eq!(
            heap.peek(),
            Some(&90),
            "Root of heapified array must be 90!"
        );

        // Invariant check: Every parent >= children
        for i in 0..heap.len() {
            let left = 2 * i + 1;
            let right = 2 * i + 2;
            if left < heap.len() {
                assert!(heap.as_slice()[i] >= heap.as_slice()[left]);
            }
            if right < heap.len() {
                assert!(heap.as_slice()[i] >= heap.as_slice()[right]);
            }
        }
        println!("   ✅ Test 4 Passed: Floyd's O(N) heapify satisfied Max-Heap invariant!");
    }

    #[test]
    fn test_05_duplicates_and_negatives() {
        println!("\n🔍 [TEST 5] Duplicates and Negative Numbers...");
        let mut heap = MaxHeap::new();
        for &x in &[5, -10, 5, 0, 100, -10, 50] {
            heap.push(x);
        }

        let mut sorted = Vec::new();
        while let Some(x) = heap.pop() {
            sorted.push(x);
        }

        assert_eq!(sorted, vec![100, 50, 5, 5, 0, -10, -10]);
        println!("   ✅ Test 5 Passed: Handled duplicates and negatives flawlessly!");
    }
}
