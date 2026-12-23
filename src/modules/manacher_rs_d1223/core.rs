pub fn longest_palindrome(s: &[u8]) -> (usize, usize) {
    let n = s.len();
    if n == 0 { return (0, 0); }
    let mut d1 = vec![0usize; n];
    let (mut l, mut r) = (0isize, -1isize);
    for i in 0..n {
        let ii = i as isize;
        let mut k = if ii > r { 1usize } else { d1[(l + r - ii) as usize].min((r - ii + 1) as usize) };
        while ii - (k as isize) >= 0 && i + k < n && s[i - k] == s[i + k] { k += 1; }
        d1[i] = k;
        if ii + (k as isize) - 1 > r { l = ii - (k as isize) + 1; r = ii + (k as isize) - 1; }
    }
    let mut d2 = vec![0usize; n];
    l = 0; r = -1;
    for i in 0..n {
        let ii = i as isize;
        let mut k = if ii > r { 0usize } else { d2[(l + r - ii + 1) as usize].min((r - ii + 1) as usize) };
        while ii - (k as isize) - 1 >= 0 && i + k < n && s[i - k - 1] == s[i + k] { k += 1; }
        d2[i] = k;
        if ii + (k as isize) - 1 > r { l = ii - (k as isize); r = ii + (k as isize) - 1; }
    }
    let (mut bst, mut bln) = (0usize, 1usize);
    for i in 0..n {
        if 2 * d1[i] - 1 > bln { bln = 2 * d1[i] - 1; bst = i + 1 - d1[i]; }
        if 2 * d2[i] > bln { bln = 2 * d2[i]; bst = i - d2[i]; }
    }
    (bst, bln)
}
