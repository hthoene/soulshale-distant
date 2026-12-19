//! How much of the server distant terrain uses (`adaptive`): the limits under load
//! (`threads`, `generate-chunks-per-second`) while the server is busy, up to the `max-` limits
//! while it has room, judged by the server's tick times and whether the world's chunk pipeline
//! keeps up with the chunks requested for generation (it serves the chunks players need first,
//! so it falls behind ours while they need many).
//!
//! It steps up slowly and drops at once: to the limits under load as soon as the ticks take
//! more than [`BUSY`] of their time or one falls behind.

use std::time::{Duration, Instant};

/// How often the load is looked at while there is work.
pub const INTERVAL: Duration = Duration::from_millis(250);
/// The share of a tick's time its mean (over the last 100 ticks) may take before distant
/// terrain falls back to the limits under load.
const BUSY: f64 = 0.4;
/// The share below which it uses more.
const IDLE: f64 = 0.3;
/// Steps between the limits under load and the `max-` ones; one per [`INTERVAL`] while the
/// server has room (all of them in 2.5 s).
const STEPS: usize = 10;
/// Ticks a look may find missing (against the tick rate) before the server counts as behind.
const MISSED_TICKS: f64 = 2.0;
/// A look longer after the last one does not judge the ticks in between (the workers slept).
const STALE: Duration = Duration::from_secs(2);

/// The server's tick times, as `server::stats` tells them.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// The server's tick count.
    pub tick: u64,
    /// Mean milliseconds per tick over the last 100 ticks.
    pub mspt: f64,
    /// Ticks per second it aims at.
    pub tick_rate: f64,
}

/// The share of the room between both limits in use.
#[derive(Debug)]
pub struct Load {
    /// 0 = the limits under load, [`STEPS`] = the `max-` limits.
    step: usize,
    last: Option<(u64, Instant)>,
    next: Instant,
}

impl Load {
    pub fn new(now: Instant) -> Load {
        Load {
            step: 0,
            last: None,
            next: now,
        }
    }

    /// A limit as it is now: `low` under load, up to `high` with room (never below `low`).
    pub fn scale(&self, low: usize, high: usize) -> usize {
        low + high.saturating_sub(low) * self.step / STEPS
    }

    /// Whether it is time to look again.
    pub fn due(&self, now: Instant) -> bool {
        now >= self.next
    }

    /// Looks at the server: `sample` as it is now (`None` when unknown), `saturated` when the
    /// chunk pipeline does not keep up with the chunks requested for generation.
    pub fn update(&mut self, now: Instant, sample: Option<Sample>, saturated: bool) {
        self.next = now + INTERVAL;
        let Some(s) = sample.filter(|s| s.tick_rate > 0.0 && s.mspt.is_finite()) else {
            self.step = 0;
            self.last = None;
            return;
        };
        let behind = self.last.is_some_and(|(tick, at)| {
            let elapsed = now.saturating_duration_since(at);
            let ticks = u32::try_from(s.tick.saturating_sub(tick)).map_or(f64::MAX, f64::from);
            elapsed <= STALE && ticks + MISSED_TICKS < elapsed.as_secs_f64() * s.tick_rate
        });
        self.last = Some((s.tick, now));
        let budget = 1000.0 / s.tick_rate;
        if behind || s.mspt > budget * BUSY {
            self.step = 0;
        } else if s.mspt < budget * IDLE && !saturated {
            self.step = (self.step + 1).min(STEPS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(tick: u64, mspt: f64) -> Sample {
        Sample {
            tick,
            mspt,
            tick_rate: 20.0,
        }
    }

    #[test]
    fn steps_up_while_idle_and_drops_at_once() {
        let start = Instant::now();
        let mut load = Load::new(start);
        let mut tick = 0;
        for i in 1..=10 {
            tick += 5;
            load.update(start + INTERVAL * i, Some(sample(tick, 5.0)), false);
        }
        assert_eq!(load.scale(32, 320), 320, "full after 2.5 s");
        // Between idle and busy: it stays.
        tick += 5;
        load.update(start + INTERVAL * 11, Some(sample(tick, 17.0)), false);
        assert_eq!(load.scale(32, 320), 320);
        tick += 5;
        load.update(start + INTERVAL * 12, Some(sample(tick, 21.0)), false);
        assert_eq!(load.scale(32, 320), 32, "busy ticks: back at once");
        assert_eq!(load.scale(32, 8), 32, "never below the limit under load");
    }

    #[test]
    fn a_late_tick_or_a_full_pipeline_holds_it() {
        let start = Instant::now();
        let mut load = Load::new(start);
        load.update(start, Some(sample(0, 5.0)), false);
        load.update(start + INTERVAL, Some(sample(5, 5.0)), false);
        assert_eq!(load.scale(0, 10), 2);
        // Two ticks in 250 ms: the server is behind although the mean looks fine.
        load.update(start + INTERVAL * 2, Some(sample(7, 5.0)), false);
        assert_eq!(load.scale(0, 10), 0);
        load.update(start + INTERVAL * 3, Some(sample(12, 5.0)), true);
        assert_eq!(load.scale(0, 10), 0, "no more while the pipeline lags");
        // After a long sleep the ticks in between are not judged.
        load.update(
            start + Duration::from_secs(60),
            Some(sample(13, 5.0)),
            false,
        );
        assert_eq!(load.scale(0, 10), 1);
        load.update(start + Duration::from_secs(61), None, false);
        assert_eq!(load.scale(0, 10), 0, "unknown: the limits under load");
    }
}
