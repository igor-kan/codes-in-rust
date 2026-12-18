use crate::types::ColorResult;

pub fn dsatur_color(n: usize, edges: &[(usize, usize)]) -> ColorResult {
    if n == 0 {
        return ColorResult { colors: Vec::new(), color_count: 0 };
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(u, v) in edges {
        if u < n && v < n && u != v {
            adj[u].push(v);
            adj[v].push(u);
        }
    }
    let mut colors = vec![-1i64; n];
    let mut mark = vec![0usize; n + 1];
    let mut stamp = 0usize;
    for _ in 0..n {
        let mut best = 0usize;
        let mut best_sat = -1i64;
        let mut best_deg = -1i64;
        let mut found = false;
        for v in 0..n {
            if colors[v] != -1 {
                continue;
            }
            stamp += 1;
            let mut sat = 0i64;
            for &nb in &adj[v] {
                let c = colors[nb];
                if c >= 0 {
                    let ci = c as usize;
                    if mark[ci] != stamp {
                        mark[ci] = stamp;
                        sat += 1;
                    }
                }
            }
            let degree = adj[v].len() as i64;
            if !found || sat > best_sat || (sat == best_sat && degree > best_deg) {
                found = true;
                best = v;
                best_sat = sat;
                best_deg = degree;
            }
        }
        stamp += 1;
        for &nb in &adj[best] {
            let c = colors[nb];
            if c >= 0 {
                mark[c as usize] = stamp;
            }
        }
        let mut color = 0usize;
        while color <= n && mark[color] == stamp {
            color += 1;
        }
        colors[best] = color as i64;
    }
    let mut out = vec![0usize; n];
    let mut color_count = 0usize;
    for (i, &c) in colors.iter().enumerate() {
        let cu = c as usize;
        out[i] = cu;
        if cu + 1 > color_count {
            color_count = cu + 1;
        }
    }
    ColorResult { colors: out, color_count }
}
