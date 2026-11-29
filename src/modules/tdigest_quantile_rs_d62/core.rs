use crate::types::{Centroid, DigestSummary};

pub struct TDigest {
    compression: f64,
    centroids: Vec<Centroid>,
    count: i64,
    min: f64,
    max: f64,
}

impl TDigest {
    pub fn new(compression: f64) -> Self {
        Self {
            compression: compression.max(10.0),
            centroids: Vec::new(),
            count: 0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
        }
    }

    pub fn add(&mut self, x: f64) {
        if x.is_nan() || x.is_infinite() {
            return;
        }
        if self.count == 0 {
            self.min = x;
            self.max = x;
        } else {
            if x < self.min {
                self.min = x;
            }
            if x > self.max {
                self.max = x;
            }
        }
        self.centroids.push(Centroid { mean: x, weight: 1.0 });
        self.count += 1;
        if self.centroids.len() > (4.0 * self.compression) as usize + 16 {
            self.compress();
        }
    }

    fn scale(&self, q: f64) -> f64 {
        if q <= 0.0 {
            return 0.0;
        }
        if q >= 1.0 {
            return self.compression;
        }
        self.compression * ((2.0 * q - 1.0).asin() / std::f64::consts::PI + 0.5)
    }

    pub fn compress(&mut self) {
        if self.centroids.len() < 2 {
            return;
        }
        self.centroids.sort_by(|a, b| {
            a.mean.partial_cmp(&b.mean).unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut out: Vec<Centroid> = Vec::with_capacity(self.centroids.len());
        let total = self.count as f64;
        let mut accum = 0.0;
        let mut i = 0usize;
        while i < self.centroids.len() {
            let mut cur = self.centroids[i];
            let k_start = self.scale(accum / total);
            accum += cur.weight;
            i += 1;
            while i < self.centroids.len() {
                let next = self.centroids[i];
                if self.scale((accum + next.weight) / total) - k_start > 1.0 {
                    break;
                }
                let weight = cur.weight + next.weight;
                cur.mean = (cur.mean * cur.weight + next.mean * next.weight) / weight;
                cur.weight = weight;
                accum += next.weight;
                i += 1;
            }
            out.push(cur);
        }
        self.centroids = out;
    }

    pub fn merge(&mut self, other: &TDigest) {
        if other.count == 0 {
            return;
        }
        if self.count == 0 {
            self.min = other.min;
            self.max = other.max;
        } else {
            if other.min < self.min {
                self.min = other.min;
            }
            if other.max > self.max {
                self.max = other.max;
            }
        }
        self.centroids.extend_from_slice(&other.centroids);
        self.count += other.count;
        self.compress();
    }

    pub fn quantile(&self, q: f64) -> f64 {
        if self.count == 0 {
            return f64::NAN;
        }
        if q <= 0.0 {
            return self.min;
        }
        if q >= 1.0 {
            return self.max;
        }
        if self.centroids.len() == 1 {
            return self.centroids[0].mean;
        }
        let total = self.count as f64;
        let mut centers = Vec::with_capacity(self.centroids.len());
        let mut cum = 0.0;
        for c in &self.centroids {
            centers.push((cum + c.weight / 2.0) / total);
            cum += c.weight;
        }
        if q <= centers[0] {
            let t = q / centers[0];
            return self.min + (self.centroids[0].mean - self.min) * t;
        }
        let last = centers.len() - 1;
        if q >= centers[last] {
            let t = (q - centers[last]) / (1.0 - centers[last]);
            return self.centroids[last].mean + (self.max - self.centroids[last].mean) * t;
        }
        for i in 0..last {
            if q >= centers[i] && q <= centers[i + 1] {
                let span = centers[i + 1] - centers[i];
                if span <= 0.0 {
                    return (self.centroids[i].mean + self.centroids[i + 1].mean) / 2.0;
                }
                let t = (q - centers[i]) / span;
                return self.centroids[i].mean
                    + (self.centroids[i + 1].mean - self.centroids[i].mean) * t;
            }
        }
        self.max
    }

    pub fn count(&self) -> i64 {
        self.count
    }

    pub fn min(&self) -> f64 {
        self.min
    }

    pub fn max(&self) -> f64 {
        self.max
    }

    pub fn summary(&self) -> DigestSummary {
        DigestSummary { count: self.count, bins: self.centroids.len() }
    }
}
