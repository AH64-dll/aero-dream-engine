//! Fixed simulation ticks from elapsed time. Keep fractional ticks exactly, discard
//! excess *wall time* after suspension. No authority step is skipped or synthesized.
use std::time::Duration;

#[derive(Default)]
pub struct StepClock {
    phase: u64,
    pub discarded_ns: u128,
}

impl StepClock {
    pub const HZ: u64 = 60;
    pub const MAX_STEPS: u64 = 8;
    const SECOND: u64 = 1_000_000_000;

    pub fn advance(&mut self, elapsed: Duration) -> u64 {
        let max_ns = Self::SECOND * Self::MAX_STEPS / Self::HZ + 1;
        let ns = elapsed.as_nanos().min(max_ns as u128) as u64;
        self.discarded_ns += elapsed.as_nanos() - ns as u128;
        self.phase += ns * Self::HZ;
        let count = (self.phase / Self::SECOND).min(Self::MAX_STEPS);
        self.phase %= Self::SECOND;
        count
    }
    pub fn remaining(&self) -> Duration {
        Duration::from_nanos((Self::SECOND - self.phase).div_ceil(Self::HZ))
    }
}

#[test]
fn presentation_rate_does_not_change_simulation() {
    for fps in [15, 30, 60, 90, 144, 240] {
        let mut clock = StepClock::default();
        let mut total = 0;
        for i in 1..=fps {
            total += clock.advance(Duration::from_nanos(
                i * 1_000_000_000 / fps - (i - 1) * 1_000_000_000 / fps,
            ));
        }
        assert_eq!(total, 60);
        assert_eq!(clock.advance(Duration::from_secs(90)), 8);
        assert_eq!(clock.advance(Duration::ZERO), 0);
        assert!(clock.discarded_ns > 89_000_000_000);
    }
}
