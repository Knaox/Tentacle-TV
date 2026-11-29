//! La TENUE À JOUR des playlists gardées — `offline-core/music/autoSync.ts` : un passage du moteur
//! (`octave.offlineSyncRun` : relire ce que l'appareil garde et le contenu d'aujourd'hui des playlists gardées,
//! puis garder d'abord, réécrire ce qui retient, retirer en dernier). Quand : un relevé COMPLET à la première
//! lecture de la musique gardée ; la playlist concernée après un geste qui la change (en rafale, un seul passage
//! 2 s après le dernier) ; la règle rejouée, sans rien relire, à chaque fin de transfert. Jamais un relevé en
//! boucle. Seulement le réglage de l'appareil allumé (`tentacle_octave_offline_autosync`, allumé sans choix) et
//! un compte qui peut garder la bibliothèque (`surface.library` : jamais une session de profil).

use std::time::Duration;

use gpui::{App, Global};
use serde_json::json;
use tentacle_gpui_kit::{device, engine};

use super::{door, offline};

/// ⚠️ Traverse le stockage : jamais renommée (`OCTAVE_AUTOSYNC_KEY` du moteur).
pub const KEY: &str = "tentacle_octave_offline_autosync";
const SIGNAL_DELAY: Duration = Duration::from_millis(2_000);
/// L'espace libre quand l'hôte ne le dit pas (comme « Garder ») : le disque dira.
const UNKNOWN_FREE: i64 = i64::MAX / 4;

#[derive(Default)]
struct AutoSync {
    running: bool,
    /// Un passage demandé pendant un autre : relevé complet, playlists à relire.
    again: Option<(bool, Vec<String>)>,
    /// Le relevé complet de l'ouverture est parti.
    opened: bool,
    /// Le nombre de titres complets au dernier relevé (une fin de transfert le change).
    complete: Option<usize>,
    /// Les playlists signalées, en attente du délai de rafale.
    signaled: Vec<String>,
    signal_serial: u64,
}

impl Global for AutoSync {}

/// Le réglage de l'appareil (« 0 » : coupé).
pub fn on(cx: &App) -> bool {
    device::get(KEY, cx).as_deref() != Some("0")
}

pub fn set(on: bool, cx: &mut App) {
    device::set(KEY, if on { "1" } else { "0" }, cx);
    if on {
        run(true, Vec::new(), cx);
    }
    crate::components::fade::poke(cx);
}

/// La musique gardée relue (`kept_sources::sync`) : le relevé complet de l'ouverture, puis la règle rejouée à
/// chaque fin de transfert.
pub fn after_reload(complete: usize, cx: &mut App) {
    let state = cx.default_global::<AutoSync>();
    let changed = state.complete.replace(complete) != Some(complete);
    if !state.opened {
        run(true, Vec::new(), cx);
    } else if changed {
        run(false, Vec::new(), cx);
    }
}

/// Une playlist a changé (un ajout, un retrait, un nouvel ordre) : elle se relit après la rafale.
pub fn playlist_changed(id: &str, cx: &mut App) {
    let state = cx.default_global::<AutoSync>();
    if !state.signaled.iter().any(|known| known == id) {
        state.signaled.push(id.to_owned());
    }
    state.signal_serial += 1;
    let serial = state.signal_serial;
    cx.spawn(async move |cx| {
        cx.background_executor().timer(SIGNAL_DELAY).await;
        cx.update(|cx| {
            let state = cx.default_global::<AutoSync>();
            if state.signal_serial == serial {
                let playlists = std::mem::take(&mut state.signaled);
                run(false, playlists, cx);
            }
        });
    })
    .detach();
}

fn run(full: bool, playlists: Vec<String>, cx: &mut App) {
    if !on(cx) {
        return;
    }
    let Some(kept) = offline::kept(cx) else { return };
    if !kept.visible || !kept.surface["library"].as_bool().unwrap_or(false) {
        return;
    }
    // Un signal ne relit que les playlists GARDÉES (`playlist:jf:<id>`) : une autre ne coûte rien.
    let signaled = !playlists.is_empty();
    let playlists: Vec<String> = playlists
        .into_iter()
        .filter(|id| {
            let key = format!("playlist:jf:{id}");
            kept.collections
                .as_array()
                .into_iter()
                .flatten()
                .any(|collection| collection["key"] == key)
        })
        .collect();
    if signaled && playlists.is_empty() && !full {
        return;
    }
    let state = cx.default_global::<AutoSync>();
    // Le relevé de l'ouverture n'est fait qu'une fois parti (réglage coupé, ou musique gardée pas encore lue : il
    // attend).
    state.opened |= full;
    if state.running {
        let (was_full, mut known) = state.again.take().unwrap_or_default();
        known.extend(playlists);
        state.again = Some((was_full || full, known));
        return;
    }
    state.running = true;
    // ⚠️ `free_bytes` : la demande du moteur (`OfflineSyncRunAsk`) n'est PAS en camelCase — `freeBytes` la
    // faisait refuser en silence.
    crate::audio::bench_trace(|| format!("tenue demande full={full} playlists={}", playlists.len()));
    let ask = json!({ "type": "offlineSyncRun", "surface": kept.surface, "full": full,
        "playlists": playlists, "free_bytes": UNKNOWN_FREE });
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let told = door::ask(&client, ask).await;
        crate::audio::bench_trace(|| match &told {
            Ok(told) => format!("tenue réponse {told}"),
            Err(_) => "tenue refus".to_owned(),
        });
        cx.update(|cx| {
            let state = cx.default_global::<AutoSync>();
            state.running = false;
            let again = state.again.take();
            offline::reload(cx);
            if let Some((full, playlists)) = again {
                run(full, playlists, cx);
            }
        });
    })
    .detach();
}
