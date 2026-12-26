//! RC4 stream cipher (KSA + PRGA).
//!
//! Educational implementation only; RC4 is deprecated for real-world security.

/// Stateful RC4 keystream generator.
pub struct Rc4 {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4 {
    /// Initializes RC4 using the Key-Scheduling Algorithm (KSA).
    ///
    /// # Panics
    /// Panics if `key` is empty.
    pub fn new(key: &[u8]) -> Self {
        assert!(!key.is_empty(), "key must not be empty");
        let mut s = [0u8; 256];
        for (idx, slot) in s.iter_mut().enumerate() {
            *slot = idx as u8;
        }
        let mut j: u8 = 0;
        for i in 0..256 {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
            s.swap(i, j as usize);
        }
        Self { s, i: 0, j: 0 }
    }

    /// Generates the next keystream byte using the PRGA.
    pub fn next_byte(&mut self) -> u8 {
        self.i = self.i.wrapping_add(1);
        self.j = self.j.wrapping_add(self.s[self.i as usize]);
        self.s.swap(self.i as usize, self.j as usize);
        let idx = self.s[self.i as usize].wrapping_add(self.s[self.j as usize]);
        self.s[idx as usize]
    }

    /// XORs `data` in place with the generated keystream.
    pub fn apply_keystream(&mut self, data: &mut [u8]) {
        for byte in data.iter_mut() {
            *byte ^= self.next_byte();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wiki_test_vector() {
        let mut rc4 = Rc4::new(b"Key");
        let mut buf = *b"Plaintext";
        rc4.apply_keystream(&mut buf);
        assert_eq!(buf, [0xbb, 0xf3, 0x16, 0xe8, 0xd9, 0x40, 0xaf, 0x0a, 0xd3]);
    }

    #[test]
    fn roundtrip_encryption_decryption() {
        let mut enc = Rc4::new(b"Secret");
        let mut msg = b"Attack at dawn".to_vec();
        enc.apply_keystream(&mut msg);

        let mut dec = Rc4::new(b"Secret");
        dec.apply_keystream(&mut msg);
        assert_eq!(&msg, b"Attack at dawn");
    }
}
