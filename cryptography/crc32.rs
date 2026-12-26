//! CRC-32 (IEEE 802.3 / ISO 3309) checksum with precomputed lookup table.

const POLY: u32 = 0xedb8_8320;

/// Builds the 256-entry reflected CRC-32 lookup table.
pub const fn make_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut j = 0;
        while j < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ POLY;
            } else {
                crc >>= 1;
            }
            j += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

const CRC_TABLE: [u32; 256] = make_table();

/// Computes the IEEE CRC-32 checksum of `data`.
pub fn crc32(data: &[u8]) -> u32 {
    crc32_update(0, data)
}

/// Incrementally updates an existing CRC-32 checksum with more bytes.
pub fn crc32_update(initial: u32, data: &[u8]) -> u32 {
    let mut crc = !initial;
    for &b in data {
        let idx = ((crc ^ b as u32) & 0xff) as usize;
        crc = CRC_TABLE[idx] ^ (crc >> 8);
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0x0000_0000);
    }

    #[test]
    fn incremental_update_matches_one_shot() {
        let first = crc32_update(0, b"1234");
        let full = crc32_update(first, b"56789");
        assert_eq!(full, crc32(b"123456789"));
    }
}
