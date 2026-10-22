#![allow(unused)]
//! ==============================================================================
//! ⛰️ SECTION 0: PROBLEM HEADER, INVARIANT TARGET & RUST ERGONOMIC NOTES
//! ==============================================================================
//! PROBLEM: LeetCode #621 — Task Scheduler (Medium)
//!
//! CONSTRAINTS:
//! - 1 <= tasks.len <= 10^4
//! - tasks[i] is an uppercase English letter ('A' ..= 'Z')
//! - 0 <= n <= 100
//!
//! CORE INVARIANTS:
//! 1. Frequency Priority (Greedy Choice):
//!    - The task with the highest remaining count creates the most potential idle slots.
//!    - Always dispatch the highest-frequency task available at current clock tick `time`.
//! 2. Dual-Structure State Machine:
//!    - Ready Pool (Max-Heap): Stores frequencies of tasks that are READY TO RUN NOW.
//!    - Cooling Pen (FIFO VecDeque): Stores tasks currently waiting out their cooldown:
//!      `(remaining_count, ready_time)`.
//! 3. Clock Tick Lifecycle:
//!    - Advance clock: `time += 1`.
//!    - If `max_heap` has a task: pop it, decrement count by 1. If count > 0, send to queue with
//!      `ready_time = time + n`.
//!    - Check `wait_q`: If the front task has `ready_time <= time`, pop it and return it to `max_heap`.
//!    - Stop when BOTH `max_heap` and `wait_q` are empty!
//!
//! RUST SYSTEMS & ERGONOMIC RULES:
//! - Fast Frequency Ingestion:
//!   Instead of a heavy `HashMap`, you can count frequencies with a stack array `[i32; 26]`:
//!   `let mut counts = [0i32; 26];`
//!   `for ch in tasks { counts[(ch as u8 - b'A') as usize] += 1; }`
//!   Filter non-zero counts into `BinaryHeap`:
//!   `let mut max_heap: BinaryHeap<i32> = counts.into_iter().filter(|&c| c > 0).collect();`
//! - FIFO Queue:
//!   Use `std::collections::VecDeque<(i32, usize)>` for O(1) push_back and pop_front.
//! - Inspecting Queue Front:
//!   `if let Some(&(cnt, ready_time)) = wait_q.front() { if ready_time <= time { ... } }`
//!
//! COMMANDS:
//! Run tests:  cargo test --bin 04_lc621_task_scheduler -- --nocapture
//! Run binary: cargo run --bin 04_lc621_task_scheduler

use std::collections::{BinaryHeap, VecDeque};

fn main() {
    println!(
        "🦀 Run `cargo test --bin 04_lc621_task_scheduler -- --nocapture` to test your solution!"
    );
}

// ==============================================================================
// 📦 SECTION 1: BARE DATA STRUCTURE DEFINITIONS (DO NOT MODIFY)
// ==============================================================================
// (Standard library `std::collections::BinaryHeap` and `VecDeque` are used)

// ==============================================================================
// 🛠️ SECTION 2: TEST HARNESS BUILDERS & RICH ASCII STATE VISUALIZERS (DO NOT MODIFY)
// ==============================================================================

pub fn format_state(max_heap: &BinaryHeap<i32>, wait_q: &VecDeque<(i32, usize)>) -> String {
    let heap_elements: Vec<i32> = max_heap.clone().into_sorted_vec();
    format!(
        "Heap (ready): {:?} | Queue (cooling): {:?}",
        heap_elements, wait_q
    )
}

// ==============================================================================
// ✍️ SECTION 3: LEARNER WORKSPACE (Sacred Zone — Implement Method Here)
// ==============================================================================

pub struct Solution;

impl Solution {
    pub fn least_interval(mut tasks: Vec<char>, n: i32) -> i32 {
        /*
         *
         * derive question in easy words
         * !! what question is ask is very simple that in order to execute task "A" in the
         * timeline the rule are we have to execute next "A" after n slots so use other task to fill
         * those slotes other wise make it go with idle !! timeline is from tick 1..infinite
         * executions : A,   _,    _,    A (n=2)
         *             t1    t2    t3    t4   -> so either fill like (B) on -t2- or let it go (idle)
         *                   B,    C,     (if there are B and C to fill them up)
         *
         * strategy :- (*) in order to then execute task we have to pick from most frequent because
         *                if we didnt the most frequent would rule the CPU because there would be no one there to
         *                fill slots !!
         *                --thats why Max-Heap to figure out next most frequent task to place next slot
         *
         *             (*) in order to like cool down because if the current task remained freq is
         *             still the max it would be terrible to run it again !! instead if after pop
         *             from heap the current max freq didnt reached (0) we have to through it into FIFO-Deque
         *             because that is the cooldown task holder and realise the tasks into heap
         *             in order to fill the next slots with remained freq of current suspended task stored in the deque[0]
         *             deque would store pairs of (remainded_freq, wake_up_time) where the
         *             (remainded_freq) is what the max heap handed over after previous execution of
         *             that task, and (wake_up_time) is (t + n) time where the task can be get
         *             executed in order to satisfy (n) cooldown from last (t)time of execution ..
         *
         * */

        // because we have to track tasks which are A-Z against frequencies we can do like array[freq;26]
        // instead of tracking the whole char just maintain char freq in heap and deque

        let mut freq_tasks = vec![0i32; 26];

        for char in tasks {
            let idx_0_based = ((char as u8) - b'A');
            println!("{idx_0_based:?}");
            //-- (A)101-> (100 - 100) -> 0
            // convert the char to index A -> 0, B -> 1 ... Z -> 25; 0 based index from (A)
            freq_tasks[idx_0_based as usize] += 1;
        }

        let freq_tasks = freq_tasks
            .into_iter()
            .filter(|freq| *freq > 0)
            .collect::<Vec<i32>>();
        println!("{freq_tasks:?}");
        //-- so we already got the index convert it to freq based on indexes
        // to the freq value !!
        let mut execution_heap = BinaryHeap::<i32>::from(freq_tasks);
        let mut cool_down_tasks = VecDeque::<(i32, i32)>::new();

        let mut time_tick = 0;
        while !execution_heap.is_empty() || !cool_down_tasks.is_empty() {
            // check for the queue first
            if let Some(peek) = cool_down_tasks.front() {
                if peek.1 <= time_tick {
                    execution_heap.push(cool_down_tasks.pop_front().unwrap().0);
                } else {
                    // tasks are getting cool down !
                }
            }
            if let Some(cur_task) = execution_heap.pop() {
                let remained_task = cur_task - 1;
                if remained_task != 0 {
                    cool_down_tasks.push_back((remained_task, (time_tick + n) + 1));
                }
            } else {
                // sit idle no task in heap !!
            }
            time_tick += 1;
        }
        time_tick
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
        println!("\n🔍 [TEST 1] Standard Interleaving Example...");
        let tasks = vec!['A', 'A', 'A', 'B', 'B', 'B'];
        let n = 2;
        println!("   ► Tasks: {:?}, n = {}", tasks, n);

        let result = Solution::least_interval(tasks, n);
        println!("   ► Observed Result: {} cycles", result);
        // Possible schedule: A -> B -> idle -> A -> B -> idle -> A -> B (total 8)
        assert_eq!(result, 8, "❌ Invariant Broken: Expected 8 cycles!");
        println!("   ✅ Test 1 Passed!");
    }

    #[test]
    fn test_02_zero_cooldown() {
        println!("\n🔍 [TEST 2] Zero Cooldown (n = 0)...");
        let tasks = vec!['A', 'A', 'A', 'B', 'B', 'B'];
        let n = 0;
        println!("   ► Tasks: {:?}, n = {}", tasks, n);

        let result = Solution::least_interval(tasks, n);
        println!("   ► Observed Result: {} cycles", result);
        // With n = 0, no cooling is needed: total cycles = tasks.len()
        assert_eq!(
            result, 6,
            "❌ Invariant Broken: With n = 0, cycles must equal task count (6)!"
        );
        println!("   ✅ Test 2 Passed!");
    }

    #[test]
    fn test_03_dominant_frequency_with_fillers() {
        println!("\n🔍 [TEST 3] Dominant Frequency with Many Filler Tasks...");
        let tasks = vec!['A', 'A', 'A', 'A', 'A', 'A', 'B', 'C', 'D', 'E', 'F', 'G'];
        let n = 2;
        println!("   ► Tasks: {:?}, n = {}", tasks, n);

        let result = Solution::least_interval(tasks, n);
        println!("   ► Observed Result: {} cycles", result);
        // A -> B -> C -> A -> D -> E -> A -> F -> G -> A -> idle -> idle -> A -> idle -> idle -> A
        assert_eq!(result, 16, "❌ Invariant Broken: Expected 16 cycles!");
        println!("   ✅ Test 3 Passed!");
    }

    #[test]
    fn test_04_single_task() {
        println!("\n🔍 [TEST 4] Single Task Boundary...");
        let tasks = vec!['A'];
        let n = 2;
        println!("   ► Tasks: {:?}, n = {}", tasks, n);

        let result = Solution::least_interval(tasks, n);
        println!("   ► Observed Result: {} cycles", result);
        assert_eq!(
            result, 1,
            "❌ Invariant Broken: Single task must complete in 1 cycle!"
        );
        println!("   ✅ Test 4 Passed!");
    }

    #[test]
    fn test_05_all_distinct_tasks() {
        println!("\n🔍 [TEST 5] All Distinct Tasks (No Cooldown Conflicts)...");
        let tasks = vec!['A', 'B', 'C', 'D'];
        let n = 2;
        println!("   ► Tasks: {:?}, n = {}", tasks, n);

        let result = Solution::least_interval(tasks, n);
        println!("   ► Observed Result: {} cycles", result);
        assert_eq!(
            result, 4,
            "❌ Invariant Broken: All distinct tasks must complete in 4 cycles!"
        );
        println!("   ✅ Test 5 Passed!");
    }
}
