use crate::types::{CoderStats, CODER_ALPHABET, CODER_EOF};

const TOP: u64 = 0xFFFF_FFFF;
const HALF: u64 = 0x8000_0000;
const QUARTER: u64 = 0x4000_0000;
const THREE_QUARTERS: u64 = 0xC000_0000;
const CODE_BITS: usize = 32;
const MAX_TOTAL: u32 = 1 << 15;

struct BitWriter {
    buf: Vec<u8>,
    cur: u8,
    used: u8,
}

impl BitWriter {
    fn new() -> Self {
        Self { buf: Vec::new(), cur: 0, used: 0 }
    }

    fn write(&mut self, bit: u64) {
        self.cur = (self.cur << 1) | (bit as u8 & 1);
        self.used += 1;
        if self.used == 8 {
            self.buf.push(self.cur);
            self.cur = 0;
            self.used = 0;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.used > 0 {
            self.cur <<= 8 - self.used;
            self.buf.push(self.cur);
        }
        self.buf
    }
}

struct BitReader {
    data: Vec<u8>,
    pos: usize,
    cur: u8,
    left: u8,
}

impl BitReader {
    fn new(data: &[u8]) -> Self {
        Self { data: data.to_vec(), pos: 0, cur: 0, left: 0 }
    }

    fn read(&mut self) -> u64 {
        if self.left == 0 {
            if self.pos >= self.data.len() {
                return 0;
            }
            self.cur = self.data[self.pos];
            self.pos += 1;
            self.left = 8;
        }
        let bit = (self.cur >> 7) & 1;
        self.cur <<= 1;
        self.left -= 1;
        u64::from(bit)
    }
}

struct Model {
    freq: [u32; CODER_ALPHABET],
    total: u32,
}

impl Model {
    fn new() -> Self {
        Self { freq: [1u32; CODER_ALPHABET], total: CODER_ALPHABET as u32 }
    }

    fn cumulative(&self, sym: usize) -> (u64, u64, u64) {
        let mut cum = 0u64;
        for i in 0..sym {
            cum += u64::from(self.freq[i]);
        }
        (cum, u64::from(self.freq[sym]), u64::from(self.total))
    }

    fn update(&mut self, sym: usize) {
        self.freq[sym] += 1;
        self.total += 1;
        if self.total >= MAX_TOTAL {
            self.total = 0;
            for i in 0..CODER_ALPHABET {
                let mut f = (self.freq[i] + 1) / 2;
                if f == 0 {
                    f = 1;
                }
                self.freq[i] = f;
                self.total += f;
            }
        }
    }

    fn lookup(&self, target: u64) -> (usize, u64, u64, u64) {
        let mut acc = 0u64;
        for i in 0..CODER_ALPHABET {
            let f = u64::from(self.freq[i]);
            if target >= acc && target < acc + f {
                return (i, acc, f, u64::from(self.total));
            }
            acc += f;
        }
        let f = u64::from(self.freq[CODER_EOF]);
        (CODER_EOF, u64::from(self.total) - f, f, u64::from(self.total))
    }
}

struct Encoder {
    low: u64,
    high: u64,
    pending: usize,
    out: BitWriter,
}

impl Encoder {
    fn new() -> Self {
        Self { low: 0, high: TOP, pending: 0, out: BitWriter::new() }
    }

    fn emit(&mut self, bit: u64) {
        self.out.write(bit);
        while self.pending > 0 {
            self.out.write(bit ^ 1);
            self.pending -= 1;
        }
    }

    fn encode(&mut self, cum: u64, freq: u64, total: u64) {
        let range = self.high - self.low + 1;
        self.high = self.low + range * (cum + freq) / total - 1;
        self.low += range * cum / total;
        loop {
            if self.high < HALF {
                self.emit(0);
            } else if self.low >= HALF {
                self.emit(1);
                self.low -= HALF;
                self.high -= HALF;
            } else if self.low >= QUARTER && self.high < THREE_QUARTERS {
                self.pending += 1;
                self.low -= QUARTER;
                self.high -= QUARTER;
            } else {
                break;
            }
            self.low <<= 1;
            self.high = (self.high << 1) | 1;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        self.pending += 1;
        if self.low < QUARTER {
            self.emit(0);
        } else {
            self.emit(1);
        }
        self.out.finish()
    }
}

struct Decoder {
    low: u64,
    high: u64,
    code: u64,
    input: BitReader,
}

impl Decoder {
    fn new(data: &[u8]) -> Self {
        let mut decoder = Self {
            low: 0,
            high: TOP,
            code: 0,
            input: BitReader::new(data),
        };
        for _ in 0..CODE_BITS {
            decoder.code = (decoder.code << 1) | decoder.input.read();
        }
        decoder
    }

    fn target(&self, total: u64) -> u64 {
        let range = self.high - self.low + 1;
        ((self.code - self.low + 1) * total - 1) / range
    }

    fn update(&mut self, cum: u64, freq: u64, total: u64) {
        let range = self.high - self.low + 1;
        self.high = self.low + range * (cum + freq) / total - 1;
        self.low += range * cum / total;
        loop {
            if self.high < HALF {
            } else if self.low >= HALF {
                self.code -= HALF;
                self.low -= HALF;
                self.high -= HALF;
            } else if self.low >= QUARTER && self.high < THREE_QUARTERS {
                self.code -= QUARTER;
                self.low -= QUARTER;
                self.high -= QUARTER;
            } else {
                break;
            }
            self.low <<= 1;
            self.high = (self.high << 1) | 1;
            self.code = (self.code << 1) | self.input.read();
        }
    }
}

pub fn encode_range(data: &[u8]) -> Vec<u8> {
    let mut encoder = Encoder::new();
    let mut model = Model::new();
    for &byte in data {
        let sym = usize::from(byte);
        let (cum, freq, total) = model.cumulative(sym);
        encoder.encode(cum, freq, total);
        model.update(sym);
    }
    let (cum, freq, total) = model.cumulative(CODER_EOF);
    encoder.encode(cum, freq, total);
    encoder.finish()
}

pub fn decode_range(data: &[u8]) -> Vec<u8> {
    let mut decoder = Decoder::new(data);
    let mut model = Model::new();
    let mut out = Vec::new();
    for _ in 0..(1usize << 22) {
        let target = decoder.target(u64::from(model.total));
        let (sym, cum, freq, total) = model.lookup(target);
        decoder.update(cum, freq, total);
        model.update(sym);
        if sym == CODER_EOF {
            break;
        }
        out.push(sym as u8);
    }
    out
}

pub fn stats(input: &[u8], output: &[u8]) -> CoderStats {
    CoderStats { input_bytes: input.len(), output_bytes: output.len() }
}
