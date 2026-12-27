//! La question de l'ouverture tranchée D'UN TRAIT (L-7, vague 4L) : le moteur répond sans attendre quand
//! l'appareil suffit à le dire (`whoOpening`, `wait` faux) — la réponse est là avant la première image, et
//! l'app s'ouvre sur sa page. Ni règle ni durée ici.
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use gpui::App;
use tentacle_client::WhoOpening;
use tentacle_gpui_kit::engine;

use super::ops;

/// Ce que le moteur sait sans attendre ; `None` : l'écran décide, le serveur interrogé.
pub(super) fn known_now(cx: &App) -> Option<WhoOpening> {
    if !engine::is_installed(cx) {
        return None;
    }
    let client = engine::client(cx);
    let asked = pin!(ops::opening(&client, false));
    match asked.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(Ok(opening)) if opening.known => Some(opening),
        _ => None,
    }
}
