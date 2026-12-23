pub fn tarjan_scc(n: usize, edges: &[(usize, usize)]) -> (usize, Vec<usize>) {
    let mut g = vec![Vec::new(); n];
    for &(u, v) in edges { g[u].push(v); }
    let mut tin = vec![usize::MAX; n];
    let mut low = vec![0usize; n];
    let mut comp = vec![usize::MAX; n];
    let mut on = vec![false; n];
    let mut st = Vec::new();
    let (mut timer, mut cid) = (0usize, 0usize);
    fn dfs(u: usize, g: &[Vec<usize>], tin: &mut [usize], low: &mut [usize],
           comp: &mut [usize], on: &mut [bool], st: &mut Vec<usize>,
           timer: &mut usize, cid: &mut usize) {
        tin[u] = *timer; low[u] = *timer; *timer += 1;
        st.push(u); on[u] = true;
        for &v in &g[u] {
            if tin[v] == usize::MAX { dfs(v, g, tin, low, comp, on, st, timer, cid); low[u] = low[u].min(low[v]); }
            else if on[v] { low[u] = low[u].min(tin[v]); }
        }
        if low[u] == tin[u] {
            while let Some(x) = st.pop() {
                on[x] = false; comp[x] = *cid;
                if x == u { break; }
            }
            *cid += 1;
        }
    }
    for i in 0..n { if tin[i] == usize::MAX { dfs(i, &g, &mut tin, &mut low, &mut comp, &mut on, &mut st, &mut timer, &mut cid); } }
    (cid, comp)
}
