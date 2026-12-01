pub const POLYNOMIAL: u32 = 0xEDB8_8320;

pub fn make_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (index, slot) in table.iter_mut().enumerate() {
        let mut value = index as u32;
        for _ in 0..8 {
            if value & 1 != 0 {
                value = POLYNOMIAL ^ (value >> 1);
            } else {
                value >>= 1;
            }
        }
        *slot = value;
    }
    table
}

pub fn crc32_with_table(table: &[u32; 256], data: &[u8]) -> u32 {
    let mut crc = crate::types::CRC32_INITIAL;
    for &byte in data {
        let index = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = table[index] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

pub fn crc32(data: &[u8]) -> u32 {
    let table = make_table();
    crc32_with_table(&table, data)
}

pub fn crc32_update(seed: u32, data: &[u8]) -> u32 {
    let table = make_table();
    let mut crc = seed ^ 0xFFFF_FFFF;
    for &byte in data {
        let index = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = table[index] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

pub fn digest(data: &[u8]) -> crate::types::Crc32Digest {
    crate::types::Crc32Digest { value: crc32(data), length: data.len() }
}
