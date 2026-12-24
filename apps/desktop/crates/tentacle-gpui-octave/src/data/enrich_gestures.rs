//! Les GESTES d'Enrichir (M-18) et l'état de chaque playlist ouverte, gardé pour la séance : la page le lit, un
//! geste le remplace par la réponse du serveur (l'état APRÈS le geste), `music:enrich` le fait relire
//! (`player/runtime.rs` › `enrichChanged`). Rien n'est décidé ici : le serveur rend l'état, le moteur place.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{App, Global};
use tentacle_client::EnrichState;
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, t};

use super::enrich;
use super::models::Track;

/// L'état d'Enrichir des playlists vues dans la séance.
#[derive(Default)]
pub struct EnrichStates {
    pub by_playlist: HashMap<String, Rc<EnrichState>>,
}

impl Global for EnrichStates {}

/// L'état connu de cette playlist (rien : pas encore lu, ou serveur sans `music.enrich`) ; le même tant qu'aucune
/// réponse ne le remplace.
pub fn state(playlist: &str, cx: &App) -> Option<Rc<EnrichState>> {
    cx.try_global::<EnrichStates>()?.by_playlist.get(playlist).cloned()
}

/// Un geste vers le serveur ; sa réponse devient l'état de la playlist. `done` : le geste a réussi.
fn run(
    playlist: &str,
    op: &'static str,
    enabled: Option<bool>,
    suggestion: Option<String>,
    done: Option<String>,
    cx: &mut App,
) {
    if !engine::is_installed(cx) || !enrich::offered(cx) {
        return;
    }
    let (client, playlist) = (engine::client(cx), playlist.to_owned());
    cx.spawn(async move |cx| {
        let told = enrich::call(&client, &playlist, op, enabled, suggestion.as_deref()).await;
        cx.update(|cx| match told {
            Ok(state) => {
                cx.default_global::<EnrichStates>()
                    .by_playlist
                    .insert(playlist, state.into());
                if let Some(said) = done {
                    toast::show(cx, said);
                }
                cx.refresh_windows();
            }
            // La lecture seule échoue en silence (la page reste telle quelle) ; un geste le dit.
            Err(_) if op != "get" => toast::failed(cx, t!("music:suggestions.enrich.failed")),
            Err(_) => {}
        });
    })
    .detach();
}

/// `music:enrich` (évènement `enrichChanged` du moteur) : relue si la séance a montré cette playlist.
pub fn on_changed(event: &serde_json::Value, cx: &mut App) {
    let playlist = event
        .get("playlistId")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if state(playlist, cx).is_some() {
        load(playlist, cx);
    }
}

/// Lire l'état (ouverture de la page, `music:enrich`).
pub fn load(playlist: &str, cx: &mut App) {
    run(playlist, "get", None, None, None, cx);
}

/// La bascule.
pub fn set(playlist: &str, on: bool, cx: &mut App) {
    run(playlist, "set", Some(on), None, None, cx);
}

/// « Autres suggestions ».
pub fn refresh(playlist: &str, cx: &mut App) {
    run(playlist, "refresh", None, None, None, cx);
}

/// « Ajouter à la playlist » : le geste d'ajout qui existe, vers CETTE playlist ; la suggestion ne quitte la liste
/// qu'une fois l'ajout ACCEPTÉ (contrat § 2.3) — un échec, un doublon refusé la laissent à sa place.
/// Le compte ne peut pas écrire dans la playlist : le geste ne part pas (le menu ne l'offre qu'aux siennes).
pub fn add(track: &Track, playlist: &str, suggestion: &str, cx: &mut App) {
    let Some(target) = super::playlist_add::editable(cx)
        .into_iter()
        .find(|known| known.jellyfin_id == playlist)
    else {
        toast::failed(cx, t!("music:suggestions.enrich.failed"));
        return;
    };
    let (id, suggestion) = (playlist.to_owned(), suggestion.to_owned());
    let leave: super::playlist_pick::OnChange =
        std::rc::Rc::new(move |cx: &mut App| run(&id, "remove", None, Some(suggestion.clone()), None, cx));
    super::playlist_pick::add_then(track, &target, leave, cx);
}

/// « Ne plus proposer ».
pub fn block(playlist: &str, suggestion: &str, cx: &mut App) {
    let said = t!("music:suggestions.enrich.blocked");
    run(playlist, "block", None, Some(suggestion.to_owned()), Some(said), cx);
}
