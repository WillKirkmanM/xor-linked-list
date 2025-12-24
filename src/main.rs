use std::ptr::NonNull;
use std::marker::PhantomData;

// The Node struct holds the data and the XOR'd address.
// We use 'usize' for the pointer because we need to perform bitwise operations.
struct Node<T> {
    elem: T,
    xor_ptr: usize,
}

impl<T> Node<T> {
    fn new(elem: T, xor_ptr: usize) -> Self {
        Node { elem, xor_ptr }
    }
}

pub struct XorLinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>, // Kept to allow O(1) push_back
    len: usize,
    // PhantomData tells the compiler that this struct logically owns the Nodes,
    // which is important for Drop check and generic variance.
    _marker: PhantomData<Box<Node<T>>>,
}

impl<T> XorLinkedList<T> {
    pub fn new() -> Self {
        XorLinkedList {
            head: None,
            tail: None,
            len: 0,
            _marker: PhantomData,
        }
    }

    /// Helper to convert an Option<NonNull<Node<T>>> to a usize address.
    /// Returns 0 if None (representing null).
    fn to_addr(ptr: Option<NonNull<Node<T>>>) -> usize {
        ptr.map(|p| p.as_ptr() as usize).unwrap_or(0)
    }

    /// Pushes an element to the front of the list.
    pub fn push_front(&mut self, elem: T) {
        unsafe {
            let head_addr = Self::to_addr(self.head);
            
            // New node's xor_ptr = 0 (prev) ^ head_addr (next)
            let new_node = Box::new(Node::new(elem, head_addr));
            let new_node_ptr = NonNull::new_unchecked(Box::into_raw(new_node));
            let new_node_addr = new_node_ptr.as_ptr() as usize;

            if let Some(mut head) = self.head {
                // Update the old head.
                // Old head's xor_ptr was: 0 ^ next
                // New xor_ptr should be: new_node ^ next
                // effectively: current_xor_ptr ^ 0 ^ new_node
                head.as_mut().xor_ptr ^= new_node_addr;
            } else {
                // If list was empty, head is also tail
                self.tail = Some(new_node_ptr);
            }

            self.head = Some(new_node_ptr);
            self.len += 1;
        }
    }

    /// Pushes an element to the back of the list.
    pub fn push_back(&mut self, elem: T) {
        unsafe {
            let tail_addr = Self::to_addr(self.tail);
            
            // New node's xor_ptr = tail_addr (prev) ^ 0 (next)
            let new_node = Box::new(Node::new(elem, tail_addr));
            let new_node_ptr = NonNull::new_unchecked(Box::into_raw(new_node));
            let new_node_addr = new_node_ptr.as_ptr() as usize;

            if let Some(mut tail) = self.tail {
                // Update old tail.
                // Old tail's xor_ptr was: prev ^ 0
                // New xor_ptr should be: prev ^ new_node
                tail.as_mut().xor_ptr ^= new_node_addr;
            } else {
                // If list was empty, tail is also head
                self.head = Some(new_node_ptr);
            }

            self.tail = Some(new_node_ptr);
            self.len += 1;
        }
    }

    /// Removes the first element and returns it.
    pub fn pop_front(&mut self) -> Option<T> {
        unsafe {
            self.head.map(|head_ptr| {
                let head = Box::from_raw(head_ptr.as_ptr()); // Reclaim ownership to drop/return
                let next_addr = head.xor_ptr; // Since prev is 0, xor_ptr IS the next address

                if next_addr != 0 {
                    let mut next_ptr = NonNull::new_unchecked(next_addr as *mut Node<T>);
                    // Update the next node (which becomes the new head)
                    // Its current xor_ptr is: old_head ^ next_next
                    // It needs to become: 0 ^ next_next
                    // We achieve this by XORing with old_head's address again.
                    next_ptr.as_mut().xor_ptr ^= head_ptr.as_ptr() as usize;
                    self.head = Some(next_ptr);
                } else {
                    self.head = None;
                    self.tail = None;
                }

                self.len -= 1;
                head.elem
            })
        }
    }

    pub fn iter(&self) -> Iter<T> {
        Iter {
            curr: self.head,
            prev_addr: 0,
            _marker: PhantomData,
        }
    }
}

// Ensure we clean up memory properly.
impl<T> Drop for XorLinkedList<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

// --- Iterator Implementation ---

pub struct Iter<'a, T> {
    curr: Option<NonNull<Node<T>>>,
    prev_addr: usize,
    _marker: PhantomData<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        unsafe {
            self.curr.map(|node_ptr| {
                let node = &*node_ptr.as_ptr();
                let next_addr = node.xor_ptr ^ self.prev_addr;
                
                self.prev_addr = node_ptr.as_ptr() as usize;
                self.curr = if next_addr == 0 {
                    None
                } else {
                    Some(NonNull::new_unchecked(next_addr as *mut Node<T>))
                };

                &node.elem
            })
        }
    }
}

// --- Example Usage ---

fn main() {
    let mut list = XorLinkedList::new();
    
    println!("Pushing elements...");
    list.push_front(10); // List: 10
    list.push_front(20); // List: 20 <-> 10
    list.push_back(30);  // List: 20 <-> 10 <-> 30

    println!("Iterating forward:");
    for val in list.iter() {
        print!("{} -> ", val);
    }
    println!("End");

    println!("\nPopping elements:");
    while let Some(val) = list.pop_front() {
        println!("Popped: {}", val);
    }
}