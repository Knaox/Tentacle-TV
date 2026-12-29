//! LA DERNIÈRE ÉCOUTE, gardée sur l'appareil pour le widget : il la reprend même app fermée, même après « Quitter ». Elle se note
//! quand le titre change, app derrière comprise, jamais au fil de la position. Un compte à la fois : un autre l'efface.
//!
//! Le carnet est celui que l'app tenait en TypeScript (`tentacle_octave_widget`) : même clé, même forme, repris tel quel.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::widget::{WidgetNews, give_playlists_again, tell};
use crate::context::CoreContext;
use crate::octave::door::{LiveSaveAsk, live_restore, live_save};
use crate::octave::player::shell::act;
use crate::octave::player::transport::resume;
use crate::octave::resume::SavedPlayback;
use crate::octave::state::OctaveState;
use crate::session::Session;
use crate::session::launch_mirror::owner;

/// Clé de stockage : elle ne se renomme jamais.
pub const LAST_LISTENING_KEY: &str = "tentacle_octave_widget";
/// Autant de titres autour du titre en cours.
const KEPT_TRACKS: i64 = 100;
const RECENT_MAX: usize = 8;

/// Le carnet, tel qu'il s'écrit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LastListening {
    pub owner: String,
    #[serde(default)]
    pub playback: Option<SavedPlayback>,
    /// Les playlists écoutées, la dernière d'abord : l'ordre du widget.
    #[serde(default)]
    pub recent: Vec<String>,
}

impl LastListening {
    fn of(owner: &str) -> Self {
        Self {
            owner: owner.to_owned(),
            ..Self::default()
        }
    }

    /// Une écoute de plus. Vrai : une autre playlist passe devant. PUR.
    fn keep(&mut self, playback: SavedPlayback) -> bool {
        let playlist = playback
            .context_id
            .as_deref()
            .and_then(|context| context.strip_prefix("playlist:"))
            .filter(|id| !id.is_empty())
            .map(str::to_owned);
        self.playback = Some(playback);
        let Some(playlist) = playlist.filter(|id| self.recent.first() != Some(id)) else {
            return false;
        };
        self.recent.retain(|id| *id != playlist);
        self.recent.insert(0, playlist);
        self.recent.truncate(RECENT_MAX);
        true
    }
}

fn account(session: Option<&Session>) -> Option<String> {
    session.map(|session| {
        let view = session.view();
        owner(&view.server_url, &view.user_id)
    })
}

fn account_now(context: &CoreContext) -> Option<String> {
    account(context.session.current().as_deref())
}

async fn read(context: &CoreContext) -> Option<LastListening> {
    let kept = context.services.store.get(LAST_LISTENING_KEY).await.ok().flatten()?;
    serde_json::from_str(&kept).ok()
}

/// Le carnet de ce compte ; celui d'un autre ne se lit pas.
pub(super) async fn read_mine(context: &CoreContext) -> Option<LastListening> {
    let mine = account_now(context)?;
    read(context).await.filter(|kept| kept.owner == mine)
}

async fn write(context: &CoreContext, kept: &LastListening) {
    if let Ok(text) = serde_json::to_string(kept) {
        let _ = context.services.store.set(LAST_LISTENING_KEY, &text).await;
    }
}

/// Ce compte a quelque chose sur l'écran d'accueil (ses playlists), même sans écoute gardée : un autre l'effacera.
pub(super) async fn claim(context: &CoreContext) -> Option<LastListening> {
    let mine = account_now(context)?;
    if let Some(kept) = read(context).await.filter(|kept| kept.owner == mine) {
        return Some(kept);
    }
    let fresh = LastListening::of(&mine);
    write(context, &fresh).await;
    Some(fresh)
}

/// La séance change, ou s'en va : rien de l'ancien compte ne reste, ni ici, ni sur l'écran d'accueil.
pub(crate) fn session_changing(context: &CoreContext, next: Option<&Session>) {
    let (next, background) = (account(next), context.clone());
    context.tasks.spawn(async move {
        let kept = background.services.store.get(LAST_LISTENING_KEY).await.ok().flatten();
        let Some(kept) = kept else { return };
        let owner = serde_json::from_str::<LastListening>(&kept).ok().map(|kept| kept.owner);
        if owner.is_some() && owner == next {
            return;
        }
        let _ = background.services.store.remove(LAST_LISTENING_KEY).await;
        background.with_state(|octave: &mut OctaveState| octave.listening.widget = Default::default());
        tell(&background, WidgetNews::Clear);
    });
}

/// Le titre vient de changer : l'écoute se note. Une seule écriture à la fois ; ce qui change pendant se note ensuite.
pub(super) fn note(context: &CoreContext) {
    let busy = context.with_state(|octave: &mut OctaveState| {
        let book = &mut octave.listening.last;
        book.due = true;
        std::mem::replace(&mut book.writing, true)
    });
    if busy {
        return;
    }
    let background = context.clone();
    context.tasks.spawn(async move {
        while background.with_state(|octave: &mut OctaveState| std::mem::take(&mut octave.listening.last.due)) {
            note_now(&background).await;
        }
        background.with_state(|octave: &mut OctaveState| octave.listening.last.writing = false);
    });
}

async fn note_now(context: &CoreContext) {
    let Some(mut kept) = claim(context).await else { return };
    let (playing, position_ms) = context.read_state(|octave: &OctaveState| {
        let player = &octave.player;
        (player.snapshot.current.is_some(), player.position.position_ms)
    });
    let ask = LiveSaveAsk {
        has_current: playing,
        position_ms,
        max: Some(KEPT_TRACKS),
    };
    // Le compte a pu changer pendant la lecture du carnet : cette écoute n'est plus la sienne.
    let Some(playback) = live_save(context, &ask).filter(|_| account_now(context).as_ref() == Some(&kept.owner)) else {
        return;
    };
    let moved = kept.keep(playback);
    write(context, &kept).await;
    if moved {
        give_playlists_again(context, &kept.recent);
    }
}

/// « Reprendre » du widget : ce qui est en pause repart ; sinon la dernière écoute de ce compte revient, à son titre. Faux : plus
/// rien à reprendre.
pub(crate) async fn resume_last(context: &CoreContext) -> bool {
    let (held, playing) = context.read_state(|octave: &OctaveState| {
        let snapshot = &octave.player.snapshot;
        (snapshot.current.is_some(), snapshot.wants_play)
    });
    if !held {
        let Some(playback) = read_mine(context).await.and_then(|kept| kept.playback) else {
            return false;
        };
        let saved = serde_json::to_value(playback).unwrap_or(Value::Null);
        if !live_restore(context, &saved).restored {
            return false;
        }
    }
    if !playing {
        act(context, |octave, fx, now_ms, _| resume(octave, fx, now_ms));
    }
    true
}

/// Ce que le carnet garde en mémoire, le temps d'une écriture.
#[derive(Default)]
pub struct Writing {
    due: bool,
    writing: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{LastListening, SavedPlayback};

    fn playback(context: Option<&str>) -> SavedPlayback {
        serde_json::from_value(
            json!({ "v": 1, "tracks": [], "cursor": 0, "original": [], "shuffle": false, "repeat": "off",
            "contextId": context, "positionMs": 0 }),
        )
        .expect("une écoute gardée")
    }

    #[test]
    fn the_last_playlist_comes_first_and_eight_are_kept() {
        let mut kept = LastListening::of("s|a");
        for id in ["a", "b", "c", "a", "d", "e", "f", "g", "h", "i"] {
            assert!(kept.keep(playback(Some(&format!("playlist:{id}")))));
        }
        assert_eq!(kept.recent, ["i", "h", "g", "f", "e", "d", "a", "c"]);
        assert!(!kept.keep(playback(Some("playlist:i"))), "déjà devant");
        assert!(!kept.keep(playback(Some("album:x"))) && !kept.keep(playback(None)));
        assert_eq!(kept.recent.len(), 8);
    }

    /// Le carnet écrit par l'app 1.50.0 se relit tel quel.
    #[test]
    fn the_book_of_the_app_before_is_read_as_it_is() {
        let before = json!({ "owner": "http://s|u", "playback": { "v": 1, "tracks": [{ "key": "jf:a", "title": "A" }], "cursor": 0,
            "original": [0], "shuffle": false, "repeat": "off", "contextId": "playlist:p", "positionMs": 1200 }, "recent": ["p"] });
        let kept: LastListening = serde_json::from_value(before.clone()).expect("lisible");
        assert_eq!(serde_json::to_value(&kept).expect("réécrit"), before);
    }
}
