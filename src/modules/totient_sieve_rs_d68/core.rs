use crate::types::TotientTable;

pub fn totient_sieve(limit: usize) -> TotientTable {
    let mut phi: Vec<u64> = (0..=limit as u64).collect();
    for candidate in 2..=limit {
        if phi[candidate] == candidate as u64 {
            let prime = candidate as u64;
            let mut multiple = candidate;
            while multiple <= limit {
                phi[multiple] -= phi[multiple] / prime;
                multiple += candidate;
            }
        }
    }
    TotientTable { phi }
}
