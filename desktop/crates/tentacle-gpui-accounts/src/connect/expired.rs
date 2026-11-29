//! « Votre session a expiré » (`auth/sessionState.ts` du web) : le moteur le dit
//! (`session/expired`) ; l'écran de connexion le rappelle au-dessus du titre, jusqu'à la
//! connexion suivante.
use gpui::{App, AppContext, Entity, Global, Subscription};
use tentacle_client::{Event, SessionEvent};
use tentacle_gpui_kit::engine;

struct Watch {
    _events: Subscription,
}

#[derive(Default)]
struct Expired {
    expired: bool,
    watch: Option<Entity<Watch>>,
}

impl Global for Expired {}

/// Écoute le moteur (une fois, dès qu'il est posé).
pub fn watch(cx: &mut App) {
    if !engine::is_installed(cx) || cx.default_global::<Expired>().watch.is_some() {
        return;
    }
    let watch = cx.new(|cx| Watch {
        _events: engine::on_event(cx, |_, event, cx| {
            if matches!(event, Event::Session(SessionEvent::Expired)) {
                cx.default_global::<Expired>().expired = true;
            }
        }),
    });
    cx.default_global::<Expired>().watch = Some(watch);
}

pub fn is_expired(cx: &App) -> bool {
    cx.try_global::<Expired>().is_some_and(|state| state.expired)
}

/// Une connexion a abouti : l'avis s'en va.
pub fn clear(cx: &mut App) {
    cx.default_global::<Expired>().expired = false;
}
