use crate::types::{JobSpec, ScheduleResult};

fn find_slot(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

pub fn schedule_jobs(jobs: &[JobSpec]) -> ScheduleResult {
    let n = jobs.len();
    if n == 0 {
        return ScheduleResult { total_profit: 0, count: 0, slots: Vec::new() };
    }
    let max_deadline = jobs.iter().map(|job| job.deadline).max().unwrap_or(0);
    let limit_slots = if max_deadline > n as i32 {
        n
    } else if max_deadline > 0 {
        max_deadline as usize
    } else {
        0
    };
    if limit_slots == 0 {
        return ScheduleResult { total_profit: 0, count: 0, slots: Vec::new() };
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        jobs[b]
            .profit
            .cmp(&jobs[a].profit)
            .then(jobs[a].deadline.cmp(&jobs[b].deadline))
            .then(a.cmp(&b))
    });
    let mut parent: Vec<usize> = (0..=limit_slots).collect();
    let mut slots = vec![-1i64; limit_slots];
    let mut total_profit = 0i64;
    let mut count = 0usize;
    for &idx in &order {
        let raw_deadline = jobs[idx].deadline;
        if raw_deadline <= 0 {
            continue;
        }
        let deadline = if raw_deadline as usize > limit_slots {
            limit_slots
        } else {
            raw_deadline as usize
        };
        let slot = find_slot(&mut parent, deadline);
        if slot == 0 {
            continue;
        }
        slots[slot - 1] = idx as i64;
        parent[slot] = find_slot(&mut parent, slot - 1);
        total_profit += jobs[idx].profit;
        count += 1;
    }
    ScheduleResult { total_profit, count, slots }
}
