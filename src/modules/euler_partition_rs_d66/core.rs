use crate::types::PartitionTable;

pub fn partition_table_up_to(n: usize) -> PartitionTable {
    let mut values = vec![0i64; n + 1];
    values[0] = 1;
    for i in 1..=n {
        let mut total = 0i64;
        let mut k = 1usize;
        loop {
            let generalized = k * (3 * k - 1) / 2;
            if generalized > i {
                break;
            }
            let sign = if k % 2 == 0 { -1i64 } else { 1i64 };
            total += sign * values[i - generalized];
            let second = k * (3 * k + 1) / 2;
            if second <= i {
                total += sign * values[i - second];
            }
            k += 1;
        }
        values[i] = total;
    }
    PartitionTable { values }
}

pub fn partition_count(n: usize) -> i64 {
    partition_table_up_to(n).values[n]
}

pub fn distinct_partition_table(n: usize) -> PartitionTable {
    let mut values = vec![0i64; n + 1];
    values[0] = 1;
    for part in 1..=n {
        for sum in (part..=n).rev() {
            values[sum] += values[sum - part];
        }
    }
    PartitionTable { values }
}

pub fn distinct_partition_count(n: usize) -> i64 {
    distinct_partition_table(n).values[n]
}
