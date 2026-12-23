use crate::types::BucketSortStats;

pub fn bucket_sort(values: &[i64], bucket_count: usize) -> BucketSortStats {
    if values.is_empty() {
        return BucketSortStats {
            sorted: Vec::new(),
            bucket_count: 0,
        };
    }
    let buckets_used = bucket_count.max(1);
    let mut min_value = values[0];
    let mut max_value = values[0];
    for &value in values {
        if value < min_value {
            min_value = value;
        }
        if value > max_value {
            max_value = value;
        }
    }
    let range = (max_value as i128) - (min_value as i128);
    if range == 0 {
        return BucketSortStats {
            sorted: values.to_vec(),
            bucket_count: buckets_used,
        };
    }
    let mut buckets: Vec<Vec<i64>> = vec![Vec::new(); buckets_used];
    for &value in values {
        let offset = (value as i128) - (min_value as i128);
        let index = (offset * (buckets_used as i128) / (range + 1)) as usize;
        let index = index.min(buckets_used - 1);
        buckets[index].push(value);
    }
    let mut sorted = Vec::with_capacity(values.len());
    for bucket in buckets.iter_mut() {
        for i in 1..bucket.len() {
            let key = bucket[i];
            let mut j = i;
            while j > 0 && bucket[j - 1] > key {
                bucket[j] = bucket[j - 1];
                j -= 1;
            }
            bucket[j] = key;
        }
        sorted.extend(bucket.iter().copied());
    }
    BucketSortStats {
        sorted,
        bucket_count: buckets_used,
    }
}
