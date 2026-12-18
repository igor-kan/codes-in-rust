#![allow(dead_code)]
mod types;
mod errors;
mod interface;
mod core;
mod validation;
mod fast_path;
mod concurrent;
mod invariants;

#[test]
fn test_prop_job_sequencing_deadline_d71() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::schedule_jobs;
    use crate::types::JobSpec;
    let brute = |jobs: &[JobSpec]| -> i64 {
        let n = jobs.len();
        let mut best = 0i64;
        for mask in 0..(1usize << n) {
            let mut feasible = true;
            let mut total = 0i64;
            let mut max_deadline = 0i32;
            for i in 0..n {
                if (mask >> i) & 1 == 1 {
                    if jobs[i].deadline <= 0 {
                        feasible = false;
                        break;
                    }
                    total += jobs[i].profit;
                    if jobs[i].deadline > max_deadline {
                        max_deadline = jobs[i].deadline;
                    }
                }
            }
            if feasible {
                for limit in 1..=max_deadline {
                    let mut count = 0i32;
                    for i in 0..n {
                        if (mask >> i) & 1 == 1 && jobs[i].deadline <= limit {
                            count += 1;
                        }
                    }
                    if count > limit {
                        feasible = false;
                        break;
                    }
                }
            }
            if feasible && total > best {
                best = total;
            }
        }
        best
    };
    let mut seed: u64 = 710200;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 9) as usize;
        let mut jobs = Vec::with_capacity(n);
        for _ in 0..n {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let deadline = (seed % 7) as i32;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let profit = 1 + (seed % 50) as i64;
            jobs.push(JobSpec { deadline, profit });
        }
        let got = schedule_jobs(&jobs);
        let want = brute(&jobs);
        assert_eq!(got.total_profit, want, "trial {trial} profit");
        assert!(got.total_profit >= 0, "trial {trial} negative profit");
        let mut used = vec![false; n];
        let mut sum = 0i64;
        let mut seen_count = 0usize;
        for (slot_index, &job_value) in got.slots.iter().enumerate() {
            if job_value == -1 {
                continue;
            }
            assert!(job_value >= 0, "trial {trial} negative job index");
            let job_index = job_value as usize;
            assert!(job_index < n, "trial {trial} bad job index");
            assert!(jobs[job_index].deadline >= (slot_index + 1) as i32, "trial {trial} deadline");
            assert!(!used[job_index], "trial {trial} duplicate job");
            used[job_index] = true;
            sum += jobs[job_index].profit;
            seen_count += 1;
        }
        assert_eq!(seen_count, got.count, "trial {trial} count");
        assert_eq!(sum, got.total_profit, "trial {trial} accounting");
    }
}
