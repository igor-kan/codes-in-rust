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
fn test_prop_optimal_word_wrap_rs_d66() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::optimal_word_wrap;
    use crate::types::WrapResult;
    let brute = |lengths: &[i64], width: i64| -> i64 {
        let n = lengths.len();
        if n == 0 {
            return 0;
        }
        for &l in lengths {
            if l < 0 || l > width {
                return -1;
            }
        }
        let mut best = 1i64 << 62;
        for mask in 0u32..(1u32 << (n - 1)) {
            let mut line_len = lengths[0];
            let mut total = 0i64;
            let mut feasible = true;
            for i in 1..n {
                if mask & (1 << (i - 1)) != 0 {
                    if line_len > width {
                        feasible = false;
                        break;
                    }
                    let slack = width - line_len;
                    total += slack * slack;
                    line_len = lengths[i];
                } else {
                    line_len += 1 + lengths[i];
                }
            }
            if !feasible || line_len > width {
                continue;
            }
            if total < best {
                best = total;
            }
        }
        if best >= 1i64 << 62 {
            -1
        } else {
            best
        }
    };
    let reconstruct = |lengths: &[i64], width: i64, result: &WrapResult| -> i64 {
        if result.cost < 0 {
            return -1;
        }
        let mut total = 0i64;
        for (idx, &start) in result.breaks.iter().enumerate() {
            let end = if idx + 1 < result.breaks.len() {
                result.breaks[idx + 1]
            } else {
                lengths.len()
            };
            if start >= end {
                return -2;
            }
            let mut line_len = (end - start - 1) as i64;
            for w in start..end {
                line_len += lengths[w];
            }
            if line_len > width {
                return -2;
            }
            if idx + 1 < result.breaks.len() {
                let slack = width - line_len;
                total += slack * slack;
            }
        }
        total
    };
    let mut seed: u64 = 27182818;
    for trial in 0..120 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let width = 3 + (seed % 6) as i64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 1 + (seed % 8) as usize;
        let mut lengths = vec![0i64; n];
        for value in lengths.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *value = 1 + (seed % width as u64) as i64;
        }
        let result = optimal_word_wrap(&lengths, width);
        let want = brute(&lengths, width);
        assert_eq!(result.cost, want, "trial {trial}");
        assert_eq!(reconstruct(&lengths, width, &result), result.cost, "trial {trial}");
    }
}
