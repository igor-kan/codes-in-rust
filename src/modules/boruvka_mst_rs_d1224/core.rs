pub fn boruvka_mst(n: usize, edges: &[(usize, usize, i64)]) -> i64 {
    let mut p: Vec<usize> = (0..n).collect();
    let mut r = vec![0usize; n];
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x { p[x] = p[p[x]]; x = p[x]; }
        x
    }
    let mut comps = n;
    let mut total = 0i64;
    while comps > 1 {
        let mut best: Vec<Option<usize>> = vec![None; n];
        for (i, &(u, v, w)) in edges.iter().enumerate() {
            let (ru, rv) = (find(&mut p, u), find(&mut p, v));
            if ru == rv { continue; }
            if best[ru].map_or(true, |b| w < edges[b].2 || (w == edges[b].2 && i < b)) { best[ru] = Some(i); }
            if best[rv].map_or(true, |b| w < edges[b].2 || (w == edges[b].2 && i < b)) { best[rv] = Some(i); }
        }
        let mut merged = false;
        for slot in best.into_iter().flatten() {
            let (u, v, w) = edges[slot];
            let (mut ru, mut rv) = (find(&mut p, u), find(&mut p, v));
            if ru == rv { continue; }
            if r[ru] < r[rv] { std::mem::swap(&mut ru, &mut rv); }
            p[rv] = ru;
            if r[ru] == r[rv] { r[ru] += 1; }
            total += w; comps -= 1; merged = true;
        }
        if !merged { break; }
    }
    total
}
