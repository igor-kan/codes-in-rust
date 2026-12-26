//! Immutable persistent stack with O(1) structural sharing via `Rc`.
//!
//! Every `push` or `pop` returns a new version sharing the unmodified tail.

use std::rc::Rc;

struct Node<T> {
    value: T,
    next: Option<Rc<Node<T>>>,
    len: usize,
}

/// An immutable, versioned singly-linked stack.
#[derive(Clone)]
pub struct PersistentStack<T> {
    head: Option<Rc<Node<T>>>,
}

impl<T> Default for PersistentStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> PersistentStack<T> {
    /// Creates an empty persistent stack.
    pub fn new() -> Self {
        Self { head: None }
    }

    /// Returns a new stack version with `value` pushed onto the top.
    pub fn push(&self, value: T) -> Self {
        let len = self.len() + 1;
        Self {
            head: Some(Rc::new(Node {
                value,
                next: self.head.clone(),
                len,
            })),
        }
    }

    /// Returns the popped value reference and the previous version, if non-empty.
    pub fn pop(&self) -> Option<(&T, Self)> {
        self.head.as_ref().map(|node| {
            (
                &node.value,
                Self {
                    head: node.next.clone(),
                },
            )
        })
    }

    /// Returns a reference to the top element.
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.value)
    }

    /// Returns the number of elements in this version.
    pub fn len(&self) -> usize {
        self.head.as_ref().map_or(0, |n| n.len)
    }

    /// Returns `true` if this version is empty.
    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branching_versions_share_tail() {
        let v0 = PersistentStack::new();
        let v1 = v0.push(10);
        let v2a = v1.push(20);
        let v2b = v1.push(30);

        assert_eq!(v0.len(), 0);
        assert_eq!(v1.peek(), Some(&10));
        assert_eq!(v2a.peek(), Some(&20));
        assert_eq!(v2b.peek(), Some(&30));

        let (val, back) = v2a.pop().unwrap();
        assert_eq!(*val, 20);
        assert_eq!(back.peek(), Some(&10));
        assert_eq!(v2b.len(), 2);
    }
}
