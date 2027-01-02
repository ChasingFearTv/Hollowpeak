//! Host-independent simulation clock. Integer phase avoids drift caused by
//! rounding a 1/60 second Duration down every tick. Rendering is independent.
use std::time::{Duration, Instant};

pub const TICK_SECONDS: f32 = 1.0 / 60.0;
const TICK_HZ: u64 = 60;
const PHASE: u64 = 1_000_000_000;
const MAX_WALL_NS: u128 = 50_000_000; // at most three catch-up ticks per redraw

#[derive(Default)]
pub struct SimulationClock {
    phase: u64,
    pub ticks: u64,
    pub discarded_ns: u128,
}
#[derive(Debug, PartialEq)]
pub struct StepBatch {
    pub steps: u32,
    pub alpha: f32,
}
impl SimulationClock {
    pub fn advance(&mut self, elapsed: Duration) -> StepBatch {
        let ns = elapsed.as_nanos();
        let admitted = ns.min(MAX_WALL_NS);
        self.discarded_ns = self.discarded_ns.saturating_add(ns - admitted);
        self.phase += admitted as u64 * TICK_HZ;
        let steps = (self.phase / PHASE) as u32;
        self.phase %= PHASE;
        self.ticks = self.ticks.saturating_add(u64::from(steps));
        StepBatch { steps, alpha: ((self.phase as f64 / PHASE as f64) as f32).min(1.0f32.next_down()) }
    }
    /// Pauses, focus changes and teleport boundaries discard fractional debt.
    pub fn reset(&mut self) { self.phase = 0; }
}

/// Optional cap is a host pacing policy, not part of simulation or graphics
/// quality. Space normal frame starts and never enqueue a burst of catch-up
/// renders. If a frame itself exceeds the interval, do not add extra idle time.
pub struct FramePacer {
    interval: Option<Duration>,
    next: Option<Instant>,
}
impl FramePacer {
    pub fn new(fps: Option<u32>) -> Self {
        Self { interval: fps.filter(|&n| n > 0).map(|n| Duration::from_nanos(1_000_000_000 / u64::from(n))), next: None }
    }
    pub fn due(&self, now: Instant) -> bool { self.next.is_none_or(|t| now >= t) }
    pub fn deadline(&self) -> Option<Instant> { self.next }
    pub fn rendered(&mut self, start: Instant, end: Instant) {
        self.next = self.interval.map(|d| {
            let previous = self.next.unwrap_or(start);
            // Redraws forced by the OS may occur early. Do not postpone the
            // next normally scheduled frame for each such repaint.
            if start < previous { return previous; }
            // Cap starts, not end-to-start idle time. If drawing already
            // consumed the interval, the next frame may start immediately.
            (start + d).max(end)
        });
    }
    pub fn reset(&mut self) { self.next = None; }
}

/// CLI cap is deliberately opt-in; the benchmark remains uncapped. `0` is
/// explicitly uncapped. Refuse absurd or ambiguous settings before startup.
pub fn parse_fps(value: &str) -> Result<Option<u32>, &'static str> {
    match value.parse::<u32>() {
        Ok(0) => Ok(None),
        Ok(n @ 30..=1000) => Ok(Some(n)),
        _ => Err("--fps must be 0 (uncapped) or 30..1000"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_wall_time_at_30_60_144_and_1000_fps() {
        for hz in [30u64, 60, 144, 1000] {
            let mut c = SimulationClock::default();
            let mut sum = 0;
            for i in 0..hz * 10 {
                let ns = (i + 1) * PHASE / hz - i * PHASE / hz;
                sum += c.advance(Duration::from_nanos(ns)).steps;
            }
            assert_eq!(sum, 600);
            assert_eq!(c.phase, 0);
            assert_eq!(c.discarded_ns, 0);
        }
    }
    #[test]
    fn hitches_bounded_and_pause_clears_fraction() {
        let mut c = SimulationClock::default();
        assert_eq!(c.advance(Duration::from_millis(8)).steps, 0);
        assert_eq!(c.advance(Duration::from_secs(20)).steps, 3);
        assert_eq!(c.discarded_ns, 19_950_000_000);
        c.reset();
        assert_eq!(c.advance(Duration::from_millis(9)).steps, 0);
        assert_eq!(c.advance(Duration::from_millis(8)).steps, 1);
        assert!(c.advance(Duration::ZERO).alpha < 1.0);
    }
    #[test]
    fn pacer_no_catchup_burst_and_early_redraw() {
        let t = Instant::now();
        let mut p = FramePacer::new(Some(100));
        assert!(p.due(t));
        p.rendered(t, t + Duration::from_millis(2));
        assert_eq!(p.deadline(), Some(t + Duration::from_millis(10)));
        p.rendered(t + Duration::from_millis(3), t + Duration::from_millis(4));
        assert_eq!(p.deadline(), Some(t + Duration::from_millis(10)));
        p.rendered(t + Duration::from_millis(60), t + Duration::from_millis(65));
        assert_eq!(p.deadline(), Some(t + Duration::from_millis(70)));
        p.rendered(t + Duration::from_millis(70), t + Duration::from_millis(90));
        assert_eq!(p.deadline(), Some(t + Duration::from_millis(90)));
        p.reset();
        assert!(p.due(t));
    }
    #[test]
    fn fps_contract() {
        assert_eq!(parse_fps("0"), Ok(None));
        assert_eq!(parse_fps("144"), Ok(Some(144)));
        for bad in ["", "-1", "29", "1001", "abc"] { assert!(parse_fps(bad).is_err()); }
    }
}
