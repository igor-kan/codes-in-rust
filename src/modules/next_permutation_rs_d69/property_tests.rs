#![allow(dead_code)]
mod types;
mod errors;
mod interface;
mod core;
mod validation;
mod fast_path;
mod concurrent;
mod invariants;

#[test]
fn test_prop_next_permutation_rs_d69() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::next_permutation;
    fn lex_less(a: &[i64], b: &[i64]) -> bool {
        for i in 0..a.len().min(b.len()) {
            if a[i] != b[i] {
                return a[i] < b[i];
            }
        }
        a.len() < b.len()
    }
    fn rec(cur: &mut Vec<i64>, k: usize, input: &[i64], best: &mut Option<Vec<i64>>) {
        if k == cur.len() {
            let better = lex_less(input, cur) && best.as_ref().map_or(true, |b| lex_less(cur, b));
            if better {
                *best = Some(cur.clone());
            }
            return;
        }
        for i in k..cur.len() {
            cur.swap(k, i);
            rec(cur, k + 1, input, best);
            cur.swap(k, i);
        }
    }
    fn brute_next(input: &[i64]) -> (Vec<i64>, bool) {
        let n = input.len();
        if n < 2 {
            return (input.to_vec(), false);
        }
        let mut cur = input.to_vec();
        let mut best: Option<Vec<i64>> = None;
        rec(&mut cur, 0, input, &mut best);
        match best {
            Some(values) => (values, true),
            None => (input.to_vec(), false),
        }
    }
    let mut seed: u64 = 690200;
    for trial in 0..120 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 7) as usize;
        let mut values = vec![0i64; n];
        for slot in values.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = (seed % 3) as i64;
        }
        let original = values.clone();
        let step = next_permutation(&values);
        let (want_values, want_changed) = brute_next(&values);
        assert_eq!(step.changed, want_changed, "trial {trial} changed");
        assert_eq!(values, original, "trial {trial} input mutated");
        if want_changed {
            assert_eq!(step.values, want_values, "trial {trial} successor");
        }
    }
}
