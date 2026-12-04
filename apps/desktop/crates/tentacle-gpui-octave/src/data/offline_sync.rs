//! La TENUE À JOUR des playlists gardées, côté bureau : le moteur la TIENT (`octave.offlineSyncAuto`,
//! `core/…/octave/door/offline_sync_auto.rs` — relevé complet au démarrage et au retour du réseau, évènements
//! `music:*` du serveur, fins de transfert ; vague 4K, relevé de l'audit `coeur`). Ici, seulement : le réglage de
//! l'appareil (`tentacle_octave_offline_autosync`, allumé sans choix), la portée de la musique gardée relue, et les
//! gestes de l'appareil sur une playlist (`octave.offlineSyncSignal`), que le serveur ne redit pas en direct.

use gpui::{App, Global};
use serde_json::json;
use tentacle_gpui_kit::{device, engine, session};

use super::{door, offline};

/// ⚠️ Traverse le stockage : jamais renommée (`OCTAVE_AUTOSYNC_KEY` du moteur).
pub const KEY: &str = "tentacle_octave_offline_autosync";

/// Ce que le moteur a reçu en dernier (le réglage, la portée) : il n'est redit que s'il change. Et la séance
/// (serveur, compte) pour laquelle la musique gardée a été lue au lancement.
#[derive(Default)]
struct Told(Option<String>, Option<String>);

impl Global for Told {}

/// Le réglage de l'appareil (« 0 » : coupé).
pub fn on(cx: &App) -> bool {
    device::get(KEY, cx).as_deref() != Some("0")
}

pub fn set(on: bool, cx: &mut App) {
    device::set(KEY, if on { "1" } else { "0" }, cx);
    tell(cx);
    crate::components::fade::poke(cx);
}

/// Au LANCEMENT de l'app, sans attendre qu'Octave s'ouvre (K-5 : « au prochain démarrage ») : à chaque séance
/// (un autre compte, un autre serveur), la musique gardée est lue, et le moteur apprend réglage et portée — c'est
/// lui qui fait alors le relevé complet. Relue encore quand le serveur a dit ce qu'il sait faire : la portée lue
/// avant (le lancement) pouvait dire « rien à garder », et rien ne la redisait (vague 4L, L-10).
pub fn install(cx: &mut App) {
    session::observe_app(cx, |cx| {
        let settled = session::features(cx).is_some_and(|features| features.settled);
        let now = session::view(cx).map(|view| format!("{}|{}|{settled}", view.server_url, view.user_id));
        let told = cx.default_global::<Told>();
        if now.is_none() || told.1 == now {
            return;
        }
        told.1 = now;
        told.0 = None;
        offline::reload(cx);
    });
}

/// La musique gardée relue (`kept_sources::sync`) : le moteur apprend le réglage et la portée.
pub fn after_reload(_complete: usize, cx: &mut App) {
    tell(cx);
}

fn tell(cx: &mut App) {
    let Some(kept) = offline::kept(cx) else { return };
    let ask = json!({ "type": "offlineSyncAuto", "on": on(cx) && kept.visible, "surface": kept.surface });
    let print = ask.to_string();
    let told = cx.default_global::<Told>();
    if told.0.as_deref() == Some(print.as_str()) {
        return;
    }
    told.0 = Some(print);
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = door::ask(&client, ask).await;
    })
    .detach();
}

/// Une playlist a changé par un geste de l'appareil (un ajout, un retrait, un nouvel ordre) : le moteur la relit
/// après la rafale.
pub fn playlist_changed(id: &str, cx: &mut App) {
    let ask = json!({ "type": "offlineSyncSignal", "playlistId": id });
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = door::ask(&client, ask).await;
    })
    .detach();
}
