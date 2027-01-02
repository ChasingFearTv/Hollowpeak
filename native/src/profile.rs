//! Opt-in bounded CPU instrumentation. Frame interval includes pacing and
//! presentation; draw measures CPU submission/wait, NOT a GPU timestamp.
use std::time::Duration;
const WINDOW: usize = 4096;

#[derive(Default)]
pub struct Samples {
    recent: Vec<u64>,
    cursor: usize,
    count: u64,
    total_ns: u128,
    maximum: u64,
}
impl Samples {
    pub fn add(&mut self, duration: Duration) {
        let ns = duration.as_nanos().min(u128::from(u64::MAX)) as u64;
        self.count = self.count.saturating_add(1);
        self.total_ns = self.total_ns.saturating_add(u128::from(ns));
        self.maximum = self.maximum.max(ns);
        if self.recent.len() < WINDOW { self.recent.push(ns); }
        else { self.recent[self.cursor] = ns; self.cursor = (self.cursor + 1) % WINDOW; }
    }
    pub fn report(&self, name: &str) -> String {
        if self.count == 0 { return format!("{name}: no samples\n"); }
        let mut values = self.recent.clone();
        values.sort_unstable();
        let q = |p: usize| values[(values.len() * p).div_ceil(1000).saturating_sub(1)] as f64 / 1e6;
        format!("{name}: {} samples, mean {:.3} ms, max {:.3} ms, recent {} p50 {:.3} p95 {:.3} p99 {:.3} p99.9 {:.3} ms\n", self.count, self.total_ns as f64 / self.count as f64 / 1e6, self.maximum as f64 / 1e6, values.len(), q(500), q(950), q(990), q(999))
    }
}
#[derive(Default)]
pub struct RuntimeProfile {
    pub frame: Samples,
    pub stream: Samples,
    pub simulation: Samples,
    pub draw: Samples,
}
impl RuntimeProfile {
    pub fn report(&self) -> String {
        let mut out = String::from("Hollowpeak runtime CPU profile (not GPU timings or equivalent-quality benchmark)\n");
        for (name, samples) in [("Frame interval", &self.frame), ("Streaming CPU", &self.stream), ("Simulation CPU", &self.simulation), ("Draw CPU/present", &self.draw)] {
            out.push_str(&samples.report(name));
        }
        out
    }
}
#[test]
fn ring_is_bounded_and_lifetime_maximum_retained() {
    let mut s = Samples::default();
    s.add(Duration::from_secs(2));
    for _ in 0..WINDOW + 10 { s.add(Duration::from_millis(1)); }
    assert_eq!(s.recent.len(), WINDOW);
    assert_eq!(s.count, WINDOW as u64 + 11);
    let report = s.report("test");
    assert!(report.contains("max 2000.000"));
    assert!(report.contains("p99 1.000"));
}

/// Throughput over the slowest ceil(N/100) frames, with the same samples as
/// the percentile report. A single percentile does not capture the tail mean.
pub fn low_one_percent(sorted_ms: &[f64]) -> f64 {
    let n = sorted_ms.len().div_ceil(100);
    let tail = &sorted_ms[sorted_ms.len() - n..];
    let elapsed = tail.iter().sum::<f64>();
    if elapsed > 0.0 { n as f64 * 1000.0 / elapsed } else { 0.0 }
}
#[test]
fn low_fps_includes_stalls() {
    let mut frames = vec![1.; 199];
    frames.extend([4., 5., 21.]);
    assert_eq!(low_one_percent(&frames), 100.);
    assert_eq!(low_one_percent(&[]), 0.);
}
