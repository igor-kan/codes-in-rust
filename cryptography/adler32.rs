//! Adler-32 rolling checksum (RFC 1950 / zlib).

const MOD_ADLER: u32 = 65_521;

/// Computes the Adler-32 checksum of `data`.
pub fn adler32(data: &[u8]) -> u32 {
    adler32_update(1, data)
}

/// Incrementally updates an Adler-32 checksum with additional bytes.
pub fn adler32_update(initial: u32, data: &[u8]) -> u32 {
    let mut a = initial & 0xffff;
    let mut b = (initial >> 16) & 0xffff;
    for &byte in data {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

/// Combines two Adler-32 checksums where `len2` is the byte length of the second chunk.
pub fn adler32_combine(adler1: u32, adler2: u32, len2: usize) -> u32 {
    let rem = (len2 as u64 % MOD_ADLER as u64) as u32;
    let mut sum1 = adler1 & 0xffff;
    let mut sum2 = (rem * sum1) % MOD_ADLER;
    sum1 += (adler2 & 0xffff) + MOD_ADLER - 1;
    sum2 += ((adler1 >> 16) & 0xffff) + ((adler2 >> 16) & 0xffff) + MOD_ADLER - rem;
    sum1 %= MOD_ADLER;
    sum2 %= MOD_ADLER;
    (sum2 << 16) | sum1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        assert_eq!(adler32(b""), 1);
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn combine_matches_concatenation() {
        let a = b"Hello, ";
        let b = b"Adler-32!";
        let mut both = Vec::new();
        both.extend_from_slice(a);
        both.extend_from_slice(b);
        assert_eq!(adler32_combine(adler32(a), adler32(b), b.len()), adler32(&both));
    }
}
