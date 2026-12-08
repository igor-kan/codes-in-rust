use crate::types::SortStats;

pub fn cycle_sort(values: &mut [i64]) -> SortStats {
    let mut stats = SortStats { writes: 0, cycles: 0 };
    let n = values.len();
    if n < 2 {
        return stats;
    }
    for start in 0..n - 1 {
        let mut item = values[start];
        let mut pos = start;
        for k in start + 1..n {
            if values[k] < item {
                pos += 1;
            }
        }
        if pos == start {
            continue;
        }
        while item == values[pos] {
            pos += 1;
        }
        if pos != start {
            let displaced = values[pos];
            values[pos] = item;
            item = displaced;
            stats.writes += 1;
        }
        while pos != start {
            pos = start;
            for k in start + 1..n {
                if values[k] < item {
                    pos += 1;
                }
            }
            while item == values[pos] {
                pos += 1;
            }
            let displaced = values[pos];
            values[pos] = item;
            item = displaced;
            stats.writes += 1;
        }
        stats.cycles += 1;
    }
    stats
}
