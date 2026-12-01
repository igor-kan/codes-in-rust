use crate::errors::ModError;
use crate::types::CrtSolution;

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn extended_gcd(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 {
        return (a, 1, 0);
    }
    let (g, x, y) = extended_gcd(b, a % b);
    (g, y, x - (a / b) * y)
}

fn mod_inverse(value: i128, modulus: i128) -> Result<i128, ModError> {
    let reduced = value.rem_euclid(modulus);
    let (g, x, _) = extended_gcd(reduced, modulus);
    if g != 1 {
        return Err(ModError::InvalidInput("moduli are not coprime"));
    }
    Ok(x.rem_euclid(modulus))
}

pub fn combine(residues: &[i128], moduli: &[i128]) -> Result<CrtSolution, ModError> {
    if residues.len() != moduli.len() || residues.is_empty() {
        return Err(ModError::InvalidInput("residue and modulus lengths must match and be non-empty"));
    }
    if moduli[0] <= 0 {
        return Err(ModError::InvalidInput("moduli must be positive"));
    }
    let mut residue = residues[0].rem_euclid(moduli[0]);
    let mut modulus = moduli[0];
    for index in 1..residues.len() {
        let next_modulus = moduli[index];
        if next_modulus <= 0 {
            return Err(ModError::InvalidInput("moduli must be positive"));
        }
        if gcd(modulus, next_modulus) != 1 {
            return Err(ModError::InvalidInput("moduli are not pairwise coprime"));
        }
        let next_residue = residues[index].rem_euclid(next_modulus);
        let difference = (next_residue - residue).rem_euclid(next_modulus);
        let inverse = mod_inverse(modulus.rem_euclid(next_modulus), next_modulus)?;
        let step = (difference * inverse).rem_euclid(next_modulus);
        residue += modulus * step;
        modulus *= next_modulus;
        residue = residue.rem_euclid(modulus);
    }
    Ok(CrtSolution { residue, modulus })
}
