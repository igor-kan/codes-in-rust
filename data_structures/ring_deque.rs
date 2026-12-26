//! Fixed-capacity double-ended queue backed by a circular buffer.
//!
//! All push, pop, and peek operations run in O(1) time without reallocating.

/// A bounded double-ended queue stored in a ring buffer.
pub struct RingDeque<T> {
    buf: Vec<Option<T>>,
    head: usize,
    len: usize,
}

impl<T> RingDeque<T> {
    /// Creates an empty `RingDeque` with the given fixed `capacity`.
    ///
    /// # Panics
    /// Panics if `capacity == 0`.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(capacity > 0, "capacity must be positive");
        let mut buf = Vec::with_capacity(capacity);
        buf.resize_with(capacity, || None);
        Self {
            buf,
            head: 0,
            len: 0,
        }
    }

    /// Returns the number of elements currently stored.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the deque contains no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns `true` if the deque is at maximum capacity.
    pub fn is_full(&self) -> bool {
        self.len == self.buf.len()
    }

    /// Pushes an element to the front. Returns `Err(value)` if full.
    pub fn push_front(&mut self, value: T) -> Result<(), T> {
        if self.is_full() {
            return Err(value);
        }
        let cap = self.buf.len();
        self.head = (self.head + cap - 1) % cap;
        self.buf[self.head] = Some(value);
        self.len += 1;
        Ok(())
    }

    /// Pushes an element to the back. Returns `Err(value)` if full.
    pub fn push_back(&mut self, value: T) -> Result<(), T> {
        if self.is_full() {
            return Err(value);
        }
        let cap = self.buf.len();
        let tail = (self.head + self.len) % cap;
        self.buf[tail] = Some(value);
        self.len += 1;
        Ok(())
    }

    /// Removes and returns the front element, or `None` if empty.
    pub fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let item = self.buf[self.head].take();
        self.head = (self.head + 1) % self.buf.len();
        self.len -= 1;
        item
    }

    /// Removes and returns the back element, or `None` if empty.
    pub fn pop_back(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let cap = self.buf.len();
        let idx = (self.head + self.len - 1) % cap;
        self.len -= 1;
        self.buf[idx].take()
    }

    /// Returns a reference to the front element.
    pub fn front(&self) -> Option<&T> {
        if self.is_empty() {
            None
        } else {
            self.buf[self.head].as_ref()
        }
    }

    /// Returns a reference to the back element.
    pub fn back(&self) -> Option<&T> {
        if self.is_empty() {
            None
        } else {
            let idx = (self.head + self.len - 1) % self.buf.len();
            self.buf[idx].as_ref()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_and_pop_both_ends() {
        let mut dq = RingDeque::with_capacity(4);
        assert!(dq.is_empty());
        assert_eq!(dq.push_back(2), Ok(()));
        assert_eq!(dq.push_front(1), Ok(()));
        assert_eq!(dq.push_back(3), Ok(()));
        assert_eq!(dq.push_front(0), Ok(()));
        assert!(dq.is_full());
        assert_eq!(dq.push_back(9), Err(9));
        assert_eq!(dq.front(), Some(&0));
        assert_eq!(dq.back(), Some(&3));
        assert_eq!(dq.pop_front(), Some(0));
        assert_eq!(dq.pop_back(), Some(3));
        assert_eq!(dq.pop_front(), Some(1));
        assert_eq!(dq.pop_back(), Some(2));
        assert_eq!(dq.pop_front(), None);
    }

    #[test]
    fn wrap_around_behavior() {
        let mut dq = RingDeque::with_capacity(3);
        assert_eq!(dq.push_back(10), Ok(()));
        assert_eq!(dq.push_back(20), Ok(()));
        assert_eq!(dq.pop_front(), Some(10));
        assert_eq!(dq.push_back(30), Ok(()));
        assert_eq!(dq.push_back(40), Ok(()));
        assert_eq!(dq.pop_front(), Some(20));
        assert_eq!(dq.pop_front(), Some(30));
        assert_eq!(dq.pop_front(), Some(40));
        assert!(dq.is_empty());
    }
}
