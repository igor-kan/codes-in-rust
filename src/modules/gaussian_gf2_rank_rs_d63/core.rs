use crate::errors::ModError;
use crate::types::Gf2Matrix;

const MAX_COLS: usize = 64;

fn row_mask(cols: usize) -> u64 {
    if cols >= MAX_COLS {
        u64::MAX
    } else {
        (1u64 << cols) - 1
    }
}

fn reduce(rows: &mut [u64], cols: usize) -> Vec<usize> {
    let mut pivots = Vec::new();
    let mut row = 0usize;
    for col in 0..cols {
        let bit = 1u64 << col;
        let mut pick = row;
        while pick < rows.len() && rows[pick] & bit == 0 {
            pick += 1;
        }
        if pick == rows.len() {
            continue;
        }
        rows.swap(row, pick);
        for i in 0..rows.len() {
            if i != row && rows[i] & bit != 0 {
                rows[i] ^= rows[row];
            }
        }
        pivots.push(col);
        row += 1;
    }
    pivots
}

impl Gf2Matrix {
    pub fn new(rows: Vec<u64>, cols: usize) -> Result<Self, ModError> {
        if cols == 0 || cols > MAX_COLS {
            return Err(ModError::InvalidInput("column count must be in 1..=64"));
        }
        let mask = row_mask(cols);
        if rows.iter().any(|value| value & !mask != 0) {
            return Err(ModError::InvalidInput("row has bits outside the column range"));
        }
        Ok(Self { rows, cols })
    }

    pub fn rank(&self) -> usize {
        let mut rows = self.rows.clone();
        reduce(&mut rows, self.cols).len()
    }

    pub fn pivot_columns(&self) -> Vec<usize> {
        let mut rows = self.rows.clone();
        reduce(&mut rows, self.cols)
    }

    pub fn contains_row(&self, value: u64) -> bool {
        if value & !row_mask(self.cols) != 0 {
            return false;
        }
        let mut rows = self.rows.clone();
        let pivots = reduce(&mut rows, self.cols);
        let mut work = value;
        for (i, &col) in pivots.iter().enumerate() {
            if work & (1u64 << col) != 0 {
                work ^= rows[i];
            }
        }
        work == 0
    }
}
