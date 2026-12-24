use crate::types::Span;

pub fn merge_spans(mut spans: Vec<Span>) -> Vec<Span> {
    if spans.is_empty() { return spans; }
    spans.sort_by_key(|s| (s.lo, s.hi));
    let mut out = vec![spans[0]];
    for s in spans.into_iter().skip(1) {
        let last = out.last_mut().unwrap();
        if s.lo <= last.hi { last.hi = last.hi.max(s.hi); } else { out.push(s); }
    }
    out
}
