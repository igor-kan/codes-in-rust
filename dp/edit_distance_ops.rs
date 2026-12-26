//! Edit distance with full edit-script reconstruction (Match, Insert, Delete, Replace).

/// An elementary edit operation transforming source slice `a` into target slice `b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditOp {
    Match(char),
    Insert(char),
    Delete(char),
    Replace(char, char),
}

/// Computes the Levenshtein distance and an optimal edit script from `a` to `b`.
pub fn edit_distance_script(a: &str, b: &str) -> (usize, Vec<EditOp>) {
    let sa: Vec<char> = a.chars().collect();
    let sb: Vec<char> = b.chars().collect();
    let m = sa.len();
    let n = sb.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for (i, row) in dp.iter_mut().enumerate().take(m + 1) {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate().take(n + 1) {
        *cell = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            if sa[i - 1] == sb[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1]);
            }
        }
    }

    let mut ops = Vec::new();
    let (mut i, mut j) = (m, n);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && sa[i - 1] == sb[j - 1] {
            ops.push(EditOp::Match(sa[i - 1]));
            i -= 1;
            j -= 1;
        } else if i > 0 && j > 0 && dp[i][j] == dp[i - 1][j - 1] + 1 {
            ops.push(EditOp::Replace(sa[i - 1], sb[j - 1]));
            i -= 1;
            j -= 1;
        } else if i > 0 && dp[i][j] == dp[i - 1][j] + 1 {
            ops.push(EditOp::Delete(sa[i - 1]));
            i -= 1;
        } else {
            ops.push(EditOp::Insert(sb[j - 1]));
            j -= 1;
        }
    }
    ops.reverse();
    (dp[m][n], ops)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kitten_to_sitting_script_reconstructs_target() {
        let (dist, ops) = edit_distance_script("kitten", "sitting");
        assert_eq!(dist, 3);
        let mut rebuilt = String::new();
        let mut edits = 0;
        for op in ops {
            match op {
                EditOp::Match(c) => rebuilt.push(c),
                EditOp::Insert(c) => {
                    rebuilt.push(c);
                    edits += 1;
                }
                EditOp::Replace(_, c) => {
                    rebuilt.push(c);
                    edits += 1;
                }
                EditOp::Delete(_) => edits += 1,
            }
        }
        assert_eq!(rebuilt, "sitting");
        assert_eq!(edits, dist);
    }
}
