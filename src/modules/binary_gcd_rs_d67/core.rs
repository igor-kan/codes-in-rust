fn to_magnitude(x: i64) -> u64 {
    if x < 0 {
        let magnitude = -(x + 1);
        magnitude as u64 + 1
    } else {
        x as u64
    }
}

pub fn binary_gcd(a: i64, b: i64) -> i64 {
    let mut x = to_magnitude(a);
    let mut y = to_magnitude(b);
    if x == 0 {
        return y as i64;
    }
    if y == 0 {
        return x as i64;
    }
    let mut shift = 0u32;
    while ((x | y) & 1) == 0 {
        x >>= 1;
        y >>= 1;
        shift += 1;
    }
    while (x & 1) == 0 {
        x >>= 1;
    }
    while y != 0 {
        while (y & 1) == 0 {
            y >>= 1;
        }
        if x > y {
            std::mem::swap(&mut x, &mut y);
        }
        y -= x;
    }
    (x << shift) as i64
}
