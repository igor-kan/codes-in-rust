//! Playfair 5x5 digraph substitution cipher (merging J into I).

/// Key square for Playfair encryption and decryption.
pub struct Playfair {
    grid: [[u8; 5]; 5],
    pos: [(usize, usize); 26],
}

impl Playfair {
    /// Builds a 5x5 Playfair square from an ASCII keyword.
    pub fn new(keyword: &str) -> Self {
        let mut seen = [false; 26];
        seen[(b'J' - b'A') as usize] = true;
        let mut letters = Vec::with_capacity(25);
        for ch in keyword.bytes().chain(b'A'..=b'Z') {
            let mut up = ch.to_ascii_uppercase();
            if !up.is_ascii_alphabetic() {
                continue;
            }
            if up == b'J' {
                up = b'I';
            }
            let idx = (up - b'A') as usize;
            if !seen[idx] {
                seen[idx] = true;
                letters.push(up);
            }
        }
        let mut grid = [[0u8; 5]; 5];
        let mut pos = [(0, 0); 26];
        for (i, &ch) in letters.iter().enumerate() {
            let r = i / 5;
            let c = i % 5;
            grid[r][c] = ch;
            pos[(ch - b'A') as usize] = (r, c);
        }
        pos[(b'J' - b'A') as usize] = pos[(b'I' - b'A') as usize];
        Self { grid, pos }
    }

    fn prepare(text: &str) -> Vec<(u8, u8)> {
        let cleaned: Vec<u8> = text
            .bytes()
            .filter(|b| b.is_ascii_alphabetic())
            .map(|b| {
                let u = b.to_ascii_uppercase();
                if u == b'J' { b'I' } else { u }
            })
            .collect();
        let mut pairs = Vec::new();
        let mut i = 0;
        while i < cleaned.len() {
            let a = cleaned[i];
            if i + 1 < cleaned.len() {
                let b = cleaned[i + 1];
                if a == b {
                    pairs.push((a, b'X'));
                    i += 1;
                } else {
                    pairs.push((a, b));
                    i += 2;
                }
            } else {
                pairs.push((a, b'X'));
                i += 1;
            }
        }
        pairs
    }

    /// Encrypts ASCII plaintext into uppercase digraph ciphertext.
    pub fn encrypt(&self, text: &str) -> String {
        let mut out = String::new();
        for (a, b) in Self::prepare(text) {
            let (r1, c1) = self.pos[(a - b'A') as usize];
            let (r2, c2) = self.pos[(b - b'A') as usize];
            let (e1, e2) = if r1 == r2 {
                (self.grid[r1][(c1 + 1) % 5], self.grid[r2][(c2 + 1) % 5])
            } else if c1 == c2 {
                (self.grid[(r1 + 1) % 5][c1], self.grid[(r2 + 1) % 5][c2])
            } else {
                (self.grid[r1][c2], self.grid[r2][c1])
            };
            out.push(e1 as char);
            out.push(e2 as char);
        }
        out
    }

    /// Decrypts uppercase even-length Playfair ciphertext.
    pub fn decrypt(&self, cipher: &str) -> String {
        let bytes: Vec<u8> = cipher
            .bytes()
            .filter(|b| b.is_ascii_alphabetic())
            .map(|b| b.to_ascii_uppercase())
            .collect();
        assert!(bytes.len() % 2 == 0, "ciphertext must have even length");
        let mut out = String::new();
        for pair in bytes.chunks_exact(2) {
            let (r1, c1) = self.pos[(pair[0] - b'A') as usize];
            let (r2, c2) = self.pos[(pair[1] - b'A') as usize];
            let (d1, d2) = if r1 == r2 {
                (self.grid[r1][(c1 + 4) % 5], self.grid[r2][(c2 + 4) % 5])
            } else if c1 == c2 {
                (self.grid[(r1 + 4) % 5][c1], self.grid[(r2 + 4) % 5][c2])
            } else {
                (self.grid[r1][c2], self.grid[r2][c1])
            };
            out.push(d1 as char);
            out.push(d2 as char);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_playfair_example() {
        let pf = Playfair::new("PLAYFAIR EXAMPLE");
        let ct = pf.encrypt("Hide the gold in the tree stump");
        assert_eq!(ct, "BMODZBXDNABEKUDMUIXMMOUVIF");
        assert_eq!(pf.decrypt(&ct), "HIDETHEGOLDINTHETREXESTUMP");
    }
}
