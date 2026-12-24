pub fn lis_length(nums: &[i64]) -> usize {
    let mut tails: Vec<i64> = Vec::new();
    for &x in nums {
        let pos = tails.partition_point(|&v| v < x);
        if pos == tails.len() { tails.push(x); } else { tails[pos] = x; }
    }
    tails.len()
}
