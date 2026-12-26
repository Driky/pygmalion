//! Frame times: average, percentiles and the slowest frame.
#[derive(Default, Clone)]
pub struct Series(pub Vec<f32>);

impl Series {
    pub fn push(&mut self, ms: f64) {
        self.0.push(ms as f32);
    }
    pub fn mean(&self) -> f32 {
        self.0.iter().sum::<f32>() / self.0.len().max(1) as f32
    }
    pub fn pct(&self, p: f32) -> f32 {
        let mut v = self.0.clone();
        v.sort_by(f32::total_cmp);
        v.get(((v.len() as f32 - 1.0).max(0.0) * p).round() as usize).copied().unwrap_or(0.0)
    }
    pub fn over(&self, ms: f32) -> usize {
        self.0.iter().filter(|v| **v > ms).count()
    }
    pub fn row(&self) -> String {
        format!(
            "avg {:6.2}  p50 {:6.2}  p95 {:6.2}  p99 {:6.2}  max {:6.2} ms",
            self.mean(), self.pct(0.5), self.pct(0.95), self.pct(0.99), self.pct(1.0)
        )
    }
}
