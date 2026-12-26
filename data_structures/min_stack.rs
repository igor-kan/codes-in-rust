//! Stack supporting O(1) push, pop, top, and minimum element retrieval.

/// A stack that tracks the running minimum at every depth.
pub struct MinStack<T> {
    items: Vec<(T, T)>,
}

impl<T: Ord + Copy> Default for MinStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord + Copy> MinStack<T> {
    /// Creates an empty `MinStack`.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Pushes `value` onto the stack in O(1) time.
    pub fn push(&mut self, value: T) {
        let current_min = match self.items.last() {
            Some(&(_, m)) => m.min(value),
            None => value,
        };
        self.items.push((value, current_min));
    }

    /// Pops and returns the top element, if any.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop().map(|(v, _)| v)
    }

    /// Returns the top element without removing it.
    pub fn top(&self) -> Option<T> {
        self.items.last().map(|&(v, _)| v)
    }

    /// Returns the minimum element currently in the stack in O(1) time.
    pub fn get_min(&self) -> Option<T> {
        self.items.last().map(|&(_, m)| m)
    }

    /// Returns the number of elements in the stack.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if the stack is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_minimum_across_pushes_and_pops() {
        let mut s = MinStack::new();
        assert_eq!(s.get_min(), None);
        s.push(5);
        s.push(3);
        s.push(7);
        s.push(3);
        assert_eq!(s.get_min(), Some(3));
        assert_eq!(s.top(), Some(3));
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.get_min(), Some(3));
        assert_eq!(s.pop(), Some(7));
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.get_min(), Some(5));
        assert_eq!(s.pop(), Some(5));
        assert!(s.is_empty());
    }
}
