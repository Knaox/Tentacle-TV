//! L'horloge du système et le temps qui passe, prêtés au cœur.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use tentacle_core::host::{Clock, LocalTask, Sleeper, Spawner};

pub struct SystemClock {
    started: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> i64 {
        // Une horloge réglée avant 1970 vaut 0 : jamais une panique.
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as i64)
    }

    fn monotonic_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }
}

/// La minuterie de l'hôte natif : celle de tokio, sur le fil du cœur.
pub struct TokioSleeper;

#[async_trait(?Send)]
impl Sleeper for TokioSleeper {
    async fn sleep(&self, delay_ms: u64) {
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    }
}

/// Les tâches de fond de l'hôte natif : des tâches LOCALES de tokio — elles
/// ne quittent jamais le fil du cœur (`runtime::run` les porte).
pub struct LocalSpawner;

impl Spawner for LocalSpawner {
    fn spawn(&self, task: LocalTask) {
        tokio::task::spawn_local(task);
    }
}
