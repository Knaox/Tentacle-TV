//! Les playlists que le compte peut modifier, connues de la page (`remember`), la place d'un ajout
//! (`octave.addOnTop`), « Retirer de la playlist » et le signal « ses entrées ont changé ». Les ajouts
//! (doublon demandé, « En tête », plusieurs titres) : `playlist_pick`.

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_client::MusicCall;
use tentacle_gpui_kit::{components, engine, session, t};

use super::models::Playlist;
use super::music;

#[derive(Default)]
struct Known(Vec<Playlist>);

impl Global for Known {}

/// La page garde ici les playlists du compte (celles du rail).
pub fn remember(playlists: &[Playlist], cx: &mut App) {
    cx.set_global(Known(playlists.to_vec()));
}

/// Les playlists où l'on peut ajouter.
pub fn editable(cx: &App) -> Vec<Playlist> {
    cx.try_global::<Known>()
        .map(|known| known.0.iter().filter(|playlist| playlist.editable).cloned().collect())
        .unwrap_or_default()
}

pub(crate) fn adds_on_top(cx: &App) -> bool {
    session::features(cx).is_some_and(|view| {
        view.settled
            && view
                .features
                .iter()
                .any(|feature| feature.key == "octave.addOnTop" && feature.available)
    })
}

/// Le serveur sait-il où une playlist fait entrer ses nouveaux titres (`octave.newTracksPlace`) ?
pub(crate) fn knows_new_tracks_place(cx: &App) -> bool {
    session::features(cx).is_some_and(|view| {
        view.settled
            && view
                .features
                .iter()
                .any(|feature| feature.key == "octave.newTracksPlace" && feature.available)
    })
}

/// Ce que la vue d'une playlist observe : ses entrées ont changé.
pub struct EntriesChanged;

struct Tick(Entity<EntriesChanged>);

impl Global for Tick {}

fn tick(cx: &mut App) -> Entity<EntriesChanged> {
    if let Some(tick) = cx.try_global::<Tick>() {
        return tick.0.clone();
    }
    let tick = cx.new(|_| EntriesChanged);
    cx.set_global(Tick(tick.clone()));
    tick
}

/// Les entrées d'une playlist ont changé (ajout, retrait, nouvel ordre) : sa vue se relit.
pub fn notify_changed(cx: &mut App) {
    super::pending_totals::stale(cx);
    let tick = tick(cx);
    cx.notify(tick.entity_id());
}

/// La vue se recharge quand une entrée part (sa liste n'est plus juste).
pub fn observe<V: 'static>(cx: &mut Context<V>, reload: impl Fn(&mut V, &mut Context<V>) + 'static) -> Subscription {
    let tick = tick(cx);
    cx.observe(&tick, move |view, _, cx| reload(view, cx))
}

/// « Retirer de la playlist » (`removeEntry`) : l'entrée part, la vue se recharge, un avis le dit.
pub fn remove(playlist: &str, entry: &str, name: String, cx: &mut App) {
    let call = MusicCall::RemoveEntry {
        id: playlist.to_owned(),
        entry_id: entry.to_owned(),
    };
    let (client, id) = (engine::client(cx), playlist.to_owned());
    cx.spawn(async move |cx| {
        let done = music::music(&client, call).await.is_ok();
        cx.update(|cx| {
            if done {
                engine::invalidate(cx, &engine::QueryKey::new("octave.playlist", &id));
                engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
                super::offline_sync::playlist_changed(&id, cx);
                let tick = tick(cx);
                cx.notify(tick.entity_id());
                components::toast::show(cx, t!("music:playlist.removed", name = name));
            } else {
                components::toast::failed(cx, t!("music:common.error"));
            }
        });
    })
    .detach();
}
