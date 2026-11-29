use crate::types::GapSnapshot;

pub struct GapBuffer {
    buf: Vec<u8>,
    gap_start: usize,
    gap_end: usize,
}

impl GapBuffer {
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(8);
        Self { buf: vec![0; cap], gap_start: 0, gap_end: cap }
    }

    fn reserve(&mut self, extra: usize) {
        if self.gap_end - self.gap_start >= extra {
            return;
        }
        let text_len = self.gap_start + (self.buf.len() - self.gap_end);
        let mut new_cap = self.buf.len() * 2;
        if new_cap < text_len + extra + 8 {
            new_cap = text_len + extra + 8;
        }
        let mut next = vec![0u8; new_cap];
        next[..self.gap_start].copy_from_slice(&self.buf[..self.gap_start]);
        let suffix = self.buf.len() - self.gap_end;
        let destination = new_cap - suffix;
        next[destination..].copy_from_slice(&self.buf[self.gap_end..]);
        self.buf = next;
        self.gap_end = destination;
    }

    pub fn insert(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.reserve(text.len());
        let bytes = text.as_bytes();
        let start = self.gap_start;
        self.buf[start..start + bytes.len()].copy_from_slice(bytes);
        self.gap_start += bytes.len();
    }

    pub fn delete_back(&mut self, n: usize) -> usize {
        let n = n.min(self.gap_start);
        for i in (self.gap_start - n)..self.gap_start {
            self.buf[i] = 0;
        }
        self.gap_start -= n;
        n
    }

    pub fn move_left(&mut self, n: usize) -> usize {
        let n = n.min(self.gap_start);
        for _ in 0..n {
            self.gap_start -= 1;
            self.gap_end -= 1;
            self.buf[self.gap_end] = self.buf[self.gap_start];
        }
        n
    }

    pub fn move_right(&mut self, n: usize) -> usize {
        let after = self.buf.len() - self.gap_end;
        let n = n.min(after);
        for _ in 0..n {
            self.buf[self.gap_start] = self.buf[self.gap_end];
            self.gap_start += 1;
            self.gap_end += 1;
        }
        n
    }

    pub fn cursor(&self) -> usize {
        self.gap_start
    }

    pub fn len(&self) -> usize {
        self.gap_start + (self.buf.len() - self.gap_end)
    }

    pub fn text(&self) -> String {
        let mut out = Vec::with_capacity(self.len());
        out.extend_from_slice(&self.buf[..self.gap_start]);
        out.extend_from_slice(&self.buf[self.gap_end..]);
        String::from_utf8(out).unwrap_or_default()
    }

    pub fn snapshot(&self) -> GapSnapshot {
        GapSnapshot { text: self.text(), cursor: self.cursor(), length: self.len() }
    }
}
