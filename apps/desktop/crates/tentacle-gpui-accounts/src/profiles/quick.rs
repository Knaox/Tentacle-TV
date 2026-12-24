//! La question de l'ouverture tranchée D'UN TRAIT (L-7, vague 4L) : ce que l'écran « Qui regarde ? » lit
//! d'abord (`entry.rs`), lu ici sans attendre — avec un serveur, la liste GARDÉE (le miroir du moteur) ; en
//! direct, les comptes de l'appareil (le moteur, sans réseau). Le moteur répond d'un trait (comme la séance
//! au démarrage, `engine_boot.rs`) : la réponse est là avant la première image. Ni règle ni durée ici.
use std::future::Future;
use std::task::{Context, Poll, Waker};

use gpui::App;
use tentacle_gpui_kit::engine;

use super::ops::{self, Mode};

/// `Some(true)` : la question se pose (l'écran s'ouvre) ; `Some(false)` : elle ne se pose pas ; `None` :
/// pas de réponse sans attendre (pas de miroir, un refus) — l'écran décide, comme avant.
pub(super) fn asked_now(mode: Mode, cx: &App) -> Option<bool> {
    if !engine::is_installed(cx) {
        return None;
    }
    let client = engine::client(cx);
    let mut asked: std::pin::Pin<Box<dyn Future<Output = Option<bool>>>> = match mode {
        Mode::Server => {
            Box::pin(async move { ops::kept_listing(&client, mode).await.map(|kept| kept.wanted_at_launch) })
        }
        Mode::Direct => Box::pin(async move {
            ops::listing(client, mode)
                .await
                .ok()
                .map(|listing| listing.at_launch().wanted_at_launch)
        }),
    };
    let answer = match asked.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(answer) => answer,
        Poll::Pending => None,
    };
    // Sans miroir : un serveur qui a refusé pour de bon ne pose pas la question (`refusal.rs`).
    answer.or_else(|| (mode == Mode::Server && super::refusal::known(cx)).then_some(false))
}
