use crate::types::GrundyTable;

pub fn subtraction_grundy(max_pile: usize, moves: &[usize]) -> GrundyTable {
    let legal: Vec<usize> = moves.iter().copied().filter(|&m| m > 0).collect();
    let mut values = vec![0usize; max_pile + 1];
    let mut wins = vec![false; max_pile + 1];
    let mut seen = vec![false; legal.len() + 2];
    for pile in 1..=max_pile {
        for slot in seen.iter_mut() {
            *slot = false;
        }
        for &m in &legal {
            if m <= pile {
                let g = values[pile - m];
                if g < seen.len() {
                    seen[g] = true;
                }
            }
        }
        let mut mex = 0usize;
        while mex < seen.len() && seen[mex] {
            mex += 1;
        }
        values[pile] = mex;
        wins[pile] = mex != 0;
    }
    GrundyTable { values, wins }
}
