//! L'horloge de la page (ou de Node) et le temps qui passe, prêtés au cœur.

use async_trait::async_trait;
use tentacle_core::host::{Clock, LocalTask, Sleeper, Spawner};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

use crate::js::{clear_timeout, performance_now, set_timeout};

pub struct JsClock;

impl Clock for JsClock {
    fn now_ms(&self) -> i64 {
        js_sys::Date::now() as i64
    }

    fn monotonic_ms(&self) -> u64 {
        performance_now() as u64
    }
}

/// Le plus long `setTimeout` qu'un moteur JavaScript accepte : au-delà de
/// 2^31 − 1 ms, il déclenche TOUT DE SUITE. Une attente plus longue se
/// découpe.
const MAX_TIMEOUT_MS: u64 = 2_000_000_000;

/// Un `setTimeout` qui se retire s'il est lâché avant d'avoir sonné.
struct Timeout {
    handle: JsValue,
    done: JsFuture,
}

impl Timeout {
    fn new(delay_ms: u32) -> Self {
        let mut handle = JsValue::UNDEFINED;
        let promise = js_sys::Promise::new(&mut |resolve, _reject| {
            handle = set_timeout(&resolve, delay_ms);
        });
        Self {
            handle,
            done: JsFuture::from(promise),
        }
    }
}

impl Drop for Timeout {
    fn drop(&mut self) {
        clear_timeout(&self.handle);
    }
}

/// La minuterie de l'hôte web : `setTimeout`, celui de la page, d'un Worker
/// ou de Node.
pub struct JsSleeper;

#[async_trait(?Send)]
impl Sleeper for JsSleeper {
    async fn sleep(&self, delay_ms: u64) {
        let mut remaining = delay_ms;
        loop {
            let step = remaining.min(MAX_TIMEOUT_MS);
            let mut timeout = Timeout::new(step as u32);
            let _ = (&mut timeout.done).await;
            remaining -= step;
            if remaining == 0 {
                return;
            }
        }
    }
}

/// Les tâches de fond de l'hôte web : des promesses du fil courant.
pub struct JsSpawner;

impl Spawner for JsSpawner {
    fn spawn(&self, task: LocalTask) {
        wasm_bindgen_futures::spawn_local(task);
    }
}
