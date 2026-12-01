use crate::errors::ModError;

pub fn encode_u64(mut value: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(10);
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
    out
}

pub fn decode_u64(bytes: &[u8]) -> Result<crate::types::DecodedVarint, ModError> {
    if bytes.is_empty() {
        return Err(ModError::EmptyInput);
    }
    let mut result = 0u64;
    let mut shift = 0u32;
    for (index, &byte) in bytes.iter().enumerate() {
        if index >= 10 {
            return Err(ModError::InvalidInput("varint longer than ten bytes"));
        }
        let payload = (byte & 0x7F) as u64;
        if shift > 63 {
            return Err(ModError::InvalidInput("varint shift overflow"));
        }
        if shift == 63 && payload > 1 {
            return Err(ModError::InvalidInput("varint value overflow"));
        }
        result |= payload << shift;
        if byte & 0x80 == 0 {
            return Ok(crate::types::DecodedVarint { value: result, consumed: index + 1 });
        }
        shift += 7;
    }
    Err(ModError::InvalidInput("truncated varint"))
}

pub fn encode_i64(value: i64) -> Vec<u8> {
    let zigzag = ((value as u64) << 1) ^ ((value >> 63) as u64);
    encode_u64(zigzag)
}

pub fn decode_i64(bytes: &[u8]) -> Result<crate::types::DecodedVarint, ModError> {
    let decoded = decode_u64(bytes)?;
    let value = ((decoded.value >> 1) as i64) ^ (-((decoded.value & 1) as i64));
    Ok(crate::types::DecodedVarint { value: value as u64, consumed: decoded.consumed })
}
