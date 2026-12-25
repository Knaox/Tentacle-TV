//! « Mode performances pendant que Tentacle est ouvert » (Damien, 25/12) — Linux seulement, coupé d'office : il
//! accélère tout le PC, pas l'app seule.
//!
//! power-profiles-daemon (ou `tuned-ppd`, Bazzite et Fedora) sait TENIR un profil pour une app : le choix de
//! l'utilisateur ne change pas, il revient dès qu'elle le rend. Tentacle le tient tant que sa fenêtre est active, le
//! rend quelques secondes après qu'on est passé à autre chose, et le service le reprend de lui-même si l'app
//! disparaît (sa connexion au bus se ferme). Un profil choisi à la main pendant ce temps l'emporte.
//!
//! La ligne n'existe dans les Réglages que là où le service offre un profil « performance ».
use std::cell::Cell;
use std::time::Duration;

use gpui::{App, IntoElement as _, ParentElement as _, Styled as _, div};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::{device, settings_slot};

#[cfg(target_os = "linux")]
mod linux;

/// La clé du réglage, gardée sur l'appareil : `true`, ou absente. Jamais renommée.
const KEY: &str = "tentacle_performance_mode";
/// L'identifiant de la ligne (`accounts/src/settings/extras.rs`).
const ROW: &str = "performanceMode";
/// Le profil se rend après ce temps : un menu, une autre fenêtre de l'app, un coup d'œil ailleurs ne le font pas battre.
const LINGERS: Duration = Duration::from_secs(4);

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    /// Le tour de l'activation : un rendu programmé qui n'est plus du tour ne fait rien.
    static TURN: Cell<u32> = const { Cell::new(0) };
}

/// PUR : le profil est-il demandé ?
fn wants(chosen: bool, active: bool) -> bool {
    chosen && active
}

fn chosen(cx: &App) -> bool {
    device::get(KEY, cx).as_deref() == Some("true")
}

/// La ligne des Réglages. Ailleurs que sous Linux, rien n'est fourni : elle n'existe pas.
pub(crate) fn install(cx: &mut App) {
    if !cfg!(target_os = "linux") {
        return;
    }
    settings_slot::provide(cx, "performanceMode.trailing", |_, cx| {
        offered(cx).then(|| {
            div()
                .relative()
                .children(tentacle_gpui_kit::bench::probe(ROW))
                .child(Switch::new(ROW, chosen(cx)).on_change(|on, _, cx| choose(on, cx)))
                .into_any_element()
        })
    });
}

fn choose(on: bool, cx: &mut App) {
    device::set(KEY, if on { "true" } else { "false" }, cx);
    settle(cx);
    cx.refresh_windows();
}

/// La fenêtre de l'app prend ou perd la main.
pub(crate) fn activated(active: bool, cx: &mut App) {
    ACTIVE.set(active);
    let turn = TURN.get().wrapping_add(1);
    TURN.set(turn);
    if active {
        return settle(cx);
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(LINGERS).await;
        cx.update(|cx| {
            if TURN.get() == turn {
                settle(cx);
            }
        });
    })
    .detach();
}

/// Dit au service ce que l'app veut à cet instant.
fn settle(cx: &App) {
    let wants = wants(chosen(cx), ACTIVE.get());
    #[cfg(target_os = "linux")]
    linux::ask(wants);
    #[cfg(not(target_os = "linux"))]
    let _ = wants;
}

/// Le service offre-t-il ce profil ? Demandé la première fois que la ligne se dessine ; elle paraît à la réponse.
fn offered(cx: &mut App) -> bool {
    #[cfg(target_os = "linux")]
    {
        linux::offered(cx)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cx;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::wants;

    #[test]
    fn the_profile_is_held_only_if_chosen_and_in_front() {
        assert!(wants(true, true));
        assert!(!wants(true, false), "passé à autre chose : rendu");
        assert!(!wants(false, true), "coupé d'office");
        assert!(!wants(false, false));
    }
}
