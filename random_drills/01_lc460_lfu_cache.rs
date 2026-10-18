fn main() {
    println!("Hello, world!");
}

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

pub type NodeRef = Rc<RefCell<Node>>;
pub type WeakNodeRef = Weak<RefCell<Node>>;

#[derive(Debug, Clone)]
struct Node {
    value: i32,
    // key is necessary to store because in order to evict the LFU Node
    key: i32,
    // freq is necessary in order to actually evict the node from previous and insert into new freq
    // mapping !!
    freq: usize,
    next: Option<NodeRef>,
    prev: Option<WeakNodeRef>,
}

struct DoublyLinkedList {
    head: Option<NodeRef>,
    tail: Option<NodeRef>,
    curr_len: usize,
}

impl DoublyLinkedList {
    fn new() -> Self {
        let mut sent_head = Rc::new(RefCell::new(Node {
            value: -1,
            key: -1,
            freq: 1,
            next: None,
            prev: None,
        }));

        let tail = Rc::new(RefCell::new(Node {
            value: -10,
            key: -10,
            freq: 1,
            next: None,
            prev: Some(Rc::downgrade(&sent_head)),
        }));

        sent_head.borrow_mut().next = Some(tail.clone());

        Self {
            head: Some(sent_head),
            tail: Some(tail),
            curr_len: 0,
        }
    }
    fn add_head(&mut self, new_node: NodeRef) {
        // curr_head = head.next
        let sent_head = self.head.as_ref().unwrap();
        let curr_head = sent_head.borrow().next.as_ref().unwrap().clone();

        // because we are already maintaining the sentinel tail so !! curr_head is always Some

        sent_head.borrow_mut().next = Some(new_node.clone());
        new_node.borrow_mut().prev = Some(Rc::downgrade(sent_head));

        new_node.borrow_mut().next = Some(curr_head.clone());
        curr_head.borrow_mut().prev = Some(Rc::downgrade(&new_node));

        self.curr_len += 1;
    }

    fn add_tail(&mut self, new_node: NodeRef) {
        // curr_tail = tail.prev
        let send_tail = self.tail.as_ref().unwrap();
        let curr_tail = Weak::upgrade(send_tail.borrow().prev.as_ref().unwrap());
        let curr_tail = curr_tail.unwrap();

        curr_tail.borrow_mut().next = Some(Rc::clone(&new_node));
        new_node.borrow_mut().prev = Some(Rc::downgrade(&curr_tail));

        new_node.borrow_mut().next = Some(Rc::clone(send_tail));
        send_tail.borrow_mut().prev = Some(Rc::downgrade(&new_node));

        self.curr_len += 1;
    }

    fn pop_any(&mut self, exists_node: NodeRef) {
        // Small scope so the RefCell borrow guard is dropped before we move
        // `exists_node`. One owned binding per neighbor, no Option intermediates.

        let (prev_node, next_node) = {
            let exists = exists_node.borrow();
            let prev_strong = exists.prev.as_ref().unwrap().upgrade().unwrap();
            // CLONE the Rc so we own it — does not borrow from `exists`
            let next_strong = exists.next.as_ref().unwrap().clone();
            (prev_strong, next_strong)
        };

        prev_node.borrow_mut().next = Some(next_node.clone());
        next_node.borrow_mut().prev = Some(Rc::downgrade(&prev_node));
        // make the evicted exists node next and prev to None
        exists_node.borrow_mut().next = None;
        exists_node.borrow_mut().prev = None;

        self.curr_len -= 1;
    }

    fn pop_left(&mut self) -> Option<NodeRef> {
        let sent_head = self.head.as_ref().unwrap().clone();
        let evict_head = sent_head.borrow().next.as_ref().unwrap().clone();
        let sent_tail = self.tail.as_ref().unwrap().clone();
        // if it is sentinel tail do not go further
        if Rc::ptr_eq(&evict_head, &sent_tail) {
            // echo they are the same !! so no next of sent tail no actual head is there
            None
        } else {
            let next_of_evict_head = evict_head.borrow().next.as_ref().unwrap().clone();
            sent_head.borrow_mut().next = Some(next_of_evict_head.clone());
            next_of_evict_head.borrow_mut().prev = Some(Rc::downgrade(&sent_head));

            // make the evicted node to point None rather the actual nodes !!
            evict_head.borrow_mut().next = None;
            evict_head.borrow_mut().prev = None;

            self.curr_len -= 1;
            Some(evict_head)
        }
    }
}

struct LFUCache {
    // freq : Head
    key_to_node: HashMap<i32, NodeRef>,
    freq_to_dll: HashMap<usize, DoublyLinkedList>,
    curr_len: usize,
    capacity: usize,
    min_freq: usize,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl LFUCache {
    fn new(capacity: i32) -> Self {
        Self {
            key_to_node: HashMap::with_capacity(capacity as usize),
            // initialize with the defualt 1 freq
            freq_to_dll: HashMap::from([(1, DoublyLinkedList::new())]),
            curr_len: 0,
            capacity: capacity as usize,
            min_freq: 1,
        }
    }

    fn get(&mut self, key: i32) -> i32 {
        let mut freq_to_past_dll_becomes_0_flag = false;
        if let Some(key_node_rc_ref) = self.key_to_node.get(&key) {
            let old_freq = key_node_rc_ref.borrow().freq;
            if let Some(past_freq_dll) = self.freq_to_dll.get_mut(&old_freq) {
                // evict from the past dll
                past_freq_dll.pop_any(key_node_rc_ref.clone());
                // if the len of past_freq_dll becomes 0 after popping
                if past_freq_dll.curr_len == 0 {
                    freq_to_past_dll_becomes_0_flag = true;
                }
            }
            // to avoid mutable aliasing error
            if freq_to_past_dll_becomes_0_flag {
                // do not remove the dll its cost heap allocation on new nodes
                // self.freq_to_dll.remove(&key_node_rc_ref.borrow().freq);
                // min_freq should be changes !!
                if old_freq == self.min_freq {
                    self.min_freq += 1;
                }
            }

            // increase the freq of the node throw into that new freq_to_dll's dll
            key_node_rc_ref.borrow_mut().freq += 1;
            let new_freq = old_freq + 1;
            // the new freq_to_dll could be there check it out !!
            self.freq_to_dll
                .entry(new_freq)
                .or_insert_with(DoublyLinkedList::new)
                .add_tail(key_node_rc_ref.clone());
            key_node_rc_ref.borrow().value
        } else {
            -1
        }
    }

    fn put(&mut self, key: i32, value: i32) {
        // check does the key presents if yes overwrite it !!
        if self.capacity == 0 {
            return;
        }
        if self.get(key) != -1 {
            // that means the key is there and freq is already got now updated !!
            // just overwrite the value !!
            let present_key = self.key_to_node.get(&key).unwrap();
            present_key.borrow_mut().value = value;
            return;
        }
        // the key is not there handle the both case if the curr_len == capacity
        // avoid putting it !! or else make it dump into the freq_to_dll
        if self.curr_len == self.capacity {
            // pop from the freq no 1 dll on MRU
            self.freq_to_dll.entry(self.min_freq).and_modify(|dll| {
                let evicted_node = dll.pop_left();
                if let Some(evictedNode) = evicted_node {
                    // remove that node from the mapping
                    self.key_to_node.remove(&evictedNode.borrow().key);
                    self.curr_len -= 1;
                } else {
                    // echo this is not possible !
                }
            });
            // now the space is created !!
        }
        // add it
        let ddl_1_freq = self
            .freq_to_dll
            .entry(1)
            .or_insert_with(DoublyLinkedList::new);
        let new_node = NodeRef::new(RefCell::new(Node {
            value,
            key,
            freq: 1,
            next: None,
            prev: None,
        }));
        ddl_1_freq.add_tail(new_node.clone());
        self.key_to_node.insert(key, new_node);
        self.curr_len += 1;
        self.min_freq = 1; // the new node means the freq resets to 1
    }
}

/*
 * Your LFUCache object will be instantiated and called as such:
 * let obj = LFUCache::new(capacity);
 * let ret_1: i32 = obj.get(key);
 * obj.put(key, value);
 */
