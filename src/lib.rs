//! Distant terrain for players with the Distant Horizons client mod: its clients ask for the
//! terrain far beyond the view distance, section by section (4×4 chunks), and this plugin
//! answers from the chunks the world has, loaded or saved. The chunks a requested section
//! misses it has the world generate (`generate`), as players' chunks are, after them and
//! within its limits; it never changes a chunk.
//!
//! Work happens on the plugin's own threads ([`service`]), bounded per player and in total;
//! players without the mod cost nothing.

pub mod chunk;
mod load;
pub mod lod;
mod options;
mod pages;
mod panel;
mod service;
mod tools;
pub mod wire;

use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Concurrent, ConcurrentPlugin};

use crate::options::Options;
use crate::service::{Adaptive, Generation, Service, Settings};
use crate::wire::{CHANNEL, SessionConfig, plan};

/// Blocks below the ground sent without `underground`.
const GROUND_DEPTH: u16 = 16;

/// How long `disable` waits for the workers. One that waits for a world's owner on a server that
/// answers it only after `disable` ends by itself then: libraries are never unloaded.
const STOP_WAIT: Duration = Duration::from_secs(2);

/// The `config.toml` of the first start.
const DEFAULTS: &str = include_str!("../config.toml");

fn read_settings(o: &mut Options) -> Settings {
    // Within the limits of an `i32` and a `usize`.
    let int = |v: i64| i32::try_from(v).unwrap_or(1);
    let count = |v: i64| usize::try_from(v).unwrap_or(1);
    let radius = int(o.whole("radius", (16, 4096), 256));
    let session = SessionConfig {
        plan: plan::CHUNKS_ONLY,
        max_request_distance: radius,
        bounds_x: 0,
        bounds_z: 0,
        bounds_radius: 0,
        request_rate: int(o.whole("requests-per-player", (1, 100), 20)),
        updates: o.switch("updates", true),
        update_distance: int(o.whole("update-radius", (16, 4096), 128)),
        sync: o.switch("sync", true),
        sync_distance: radius,
        sync_rate: int(o.whole("sync-requests-per-player", (1, 100), 4)),
        bandwidth: int(o.whole("bandwidth", (0, 1_000_000), 500)),
    };
    let generation = Generation {
        rate: int(o.whole("generate-chunks-per-second", (1, 1000), 32)).unsigned_abs(),
        per_player: count(o.whole("generate-sections-per-player", (1, 100), 4)),
        queue: count(o.whole("generate-sections", (1, 1024), 16)),
    };
    let adaptive = Adaptive {
        threads: count(o.whole("max-threads", (1, 16), 4)),
        rate: int(o.whole("max-generate-chunks-per-second", (1, 1000), 320)).unsigned_abs(),
    };
    let seconds = o.whole("update-interval", (1, 600), 10).unsigned_abs();
    Settings {
        session,
        threads: count(o.whole("threads", (1, 16), 2)),
        queue: count(o.whole("queue", (16, 4096), 256)),
        update_interval: Duration::from_secs(seconds),
        debug: o.switch("debug", false),
        depth: (!o.switch("underground", false)).then_some(GROUND_DEPTH),
        generation: o.switch("generate", true).then_some(generation),
        adaptive: o.switch("adaptive", true).then_some(adaptive),
    }
}

struct DistantPlugin {
    service: Arc<Service>,
    /// Disconnected once every worker ended: each has a sender.
    workers: Mutex<Option<Receiver<()>>>,
}

impl ConcurrentPlugin for DistantPlugin {
    fn load(load: &mut Load<Self, Concurrent>) -> Result<Self> {
        let config = load.config(DEFAULTS)?;
        let mut options = Options::new(config, DEFAULTS);
        let service = Arc::new(Service::new(read_settings(&mut options)));
        load.channel(CHANNEL)?;
        load.on::<event::PlayerJoin>().handle(|_this, _ctx, e| {
            // Mod clients send on a channel only once the server announced it.
            let _ = Player::new(e.player()).announce_channels(&[CHANNEL]);
            Ok(())
        })?;
        load.on::<event::PlayerLeave>().handle(|this, _ctx, e| {
            this.service.leave(e.player().to_u128());
            Ok(())
        })?;
        load.on::<event::PlayerPluginMessage>()
            .handle(|this, _ctx, e| {
                if e.channel() == CHANNEL {
                    this.service.message(e.player().to_u128(), e.data());
                }
                Ok(())
            })?;
        load.on::<event::BlockPlace>().handle(|this, _ctx, e| {
            let pos = e.pos();
            this.service.touch(World(e.world()), pos.x >> 4, pos.z >> 4);
            Ok(())
        })?;
        load.on::<event::BlockBreak>().handle(|this, _ctx, e| {
            let pos = e.pos();
            this.service.touch(World(e.world()), pos.x >> 4, pos.z >> 4);
            Ok(())
        })?;
        load.on::<event::ChunksSaved>().handle(|this, _ctx, e| {
            let world = World(e.world());
            for &packed in e.chunks() {
                let x = i32::try_from(packed << 32 >> 32).unwrap_or(0);
                let z = i32::try_from(packed >> 32).unwrap_or(0);
                this.service.touch(world, x, z);
            }
            Ok(())
        })?;
        let options = Arc::new(options);
        // An older server cannot offer them; the plugin works without.
        if let Err(e) = panel::offer(load, &options, &pages::PAGE) {
            soulshale_plugin::warn!("No page for panels: {e}");
        }
        if let Err(e) = tools::offer(load, options) {
            soulshale_plugin::warn!("No functions for AI agents: {e}");
        }
        Ok(DistantPlugin {
            service,
            workers: Mutex::new(None),
        })
    }

    fn enable(&self, _ctx: &Ctx<'_>) -> Result<()> {
        let (running, workers) = channel();
        *self.workers.lock().unwrap_or_else(PoisonError::into_inner) = Some(workers);
        for i in 0..self.service.threads() {
            let (service, running) = (Arc::clone(&self.service), running.clone());
            #[allow(
                clippy::disallowed_methods,
                reason = "the plugin's own thread: it runs no plugin code of others, and its \
                          frames are small (the chunk reader's depth is bounded)"
            )]
            std::thread::Builder::new()
                .name(format!("distant-terrain-{i}"))
                .spawn(move || {
                    let _running = running;
                    service.work();
                })
                .map_err(|e| Error::new(soulshale_plugin::ErrorCode::Other, e.to_string()))?;
        }
        Ok(())
    }

    fn disable(&self, _ctx: &Ctx<'_>) -> Result<()> {
        self.service.stop();
        let workers = (self.workers.lock().unwrap_or_else(PoisonError::into_inner)).take();
        if workers.is_some_and(|workers| !ended_within(&workers, STOP_WAIT)) {
            soulshale_plugin::debug!("distant terrain: a worker still waits for a world");
        }
        Ok(())
    }
}

/// Whether every worker with a sender of `workers` ended within `limit`.
fn ended_within(workers: &Receiver<()>, limit: Duration) -> bool {
    workers.recv_timeout(limit) == Err(RecvTimeoutError::Disconnected)
}

soulshale_plugin::export_plugin!(concurrent DistantPlugin);

#[cfg(test)]
mod agent;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worker_that_does_not_end_is_not_waited_for_without_limit() {
        let (running, workers) = channel();
        assert!(!ended_within(&workers, Duration::from_millis(20)));
        drop(running);
        assert!(ended_within(&workers, Duration::from_secs(10)));
    }
}
