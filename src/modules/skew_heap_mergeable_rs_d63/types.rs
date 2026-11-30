#[derive(Debug)]
pub struct SkewNode {
    pub value: i64,
    pub left: Option<Box<SkewNode>>,
    pub right: Option<Box<SkewNode>>,
}

#[derive(Debug, Default)]
pub struct SkewHeap {
    root: Option<Box<SkewNode>>,
    size: usize,
}

fn merge_nodes(a: Option<Box<SkewNode>>, b: Option<Box<SkewNode>>) -> Option<Box<SkewNode>> {
    match (a, b) {
        (None, other) => other,
        (other, None) => other,
        (Some(mut left), Some(right)) => {
            if left.value > right.value {
                return merge_nodes(Some(right), Some(left));
            }
            let merged = merge_nodes(left.right.take(), Some(right));
            left.right = left.left.take();
            left.left = merged;
            Some(left)
        }
    }
}

impl SkewHeap {
    pub fn new() -> Self {
        Self { root: None, size: 0 }
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn peek(&self) -> Option<i64> {
        self.root.as_ref().map(|node| node.value)
    }

    pub fn push(&mut self, value: i64) {
        let node = Box::new(SkewNode { value, left: None, right: None });
        self.root = merge_nodes(self.root.take(), Some(node));
        self.size += 1;
    }

    pub fn pop(&mut self) -> Option<i64> {
        let node = self.root.take()?;
        let value = node.value;
        self.root = merge_nodes(node.left, node.right);
        self.size -= 1;
        Some(value)
    }

    pub fn merge(&mut self, other: SkewHeap) {
        let SkewHeap { root, size } = other;
        self.root = merge_nodes(self.root.take(), root);
        self.size += size;
    }
}

pub const MODULE_TAG: &str = "skew_heap_mergeable_rs_d63";
