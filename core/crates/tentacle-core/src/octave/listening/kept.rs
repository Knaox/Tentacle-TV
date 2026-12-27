//! LES TITRES GARDÉS sur l'appareil, pris au moteur hors ligne quand la musique est de toute l'app : la lecture les prend au
//! disque, en ligne comme sans réseau, et y passe en pleine écoute quand une copie s'achève. Relus quand la base dit avoir
//! changé ou quand le compte change ; remis au lecteur quand l'ENSEMBLE des copies complètes a changé, jamais à chaque octet.
//!
//! Le bureau remet les siens par sa vue (`player › kept`) : il ne passe pas ici.

use std::collections::HashMap;

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::extension::{gestures, music_extension};
use crate::octave::offline::kept_renames::renames_of;
use crate::octave::offline::kept_track::kept_source;
use crate::octave::player::actions::set_kept;
use crate::octave::player::shell::act;
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;
use crate::offline::engine::music::library::OfflineMusicTrack;
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use crate::offline::local_server::file_url;
use crate::offline::{self, OfflineAnswer, OfflineEvent, OfflineIntent};
use crate::session::SessionEvent;

/// Ce que le lecteur a reçu, et si une lecture de la base est en route.
#[derive(Default)]
pub struct KeptWatch {
    /// Les copies complètes déjà remises : leur clé et leur fichier.
    given: Option<Vec<(String, i64)>>,
    reading: bool,
    late: bool,
}

impl KeptWatch {
    /// Un autre compte : ce qui était remis ne vaut plus.
    pub(super) fn forget(&mut self) {
        self.given = None;
    }
}

pub(super) fn follow(context: &CoreContext) {
    let listener = context.clone();
    context.events.watch(move |event| {
        if matches!(
            event,
            Event::Offline(OfflineEvent::Changed) | Event::Session(SessionEvent::Changed { .. })
        ) {
            refresh(&listener);
        }
    });
    refresh(context);
}

/// Relit la base ; plusieurs changements d'un coup n'en font qu'une lecture.
fn refresh(context: &CoreContext) {
    let start = context.with_state(|octave: &mut OctaveState| {
        let kept = &mut octave.listening.kept;
        kept.late = true;
        !std::mem::replace(&mut kept.reading, true)
    });
    if !start {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        while task.with_state(|octave: &mut OctaveState| {
            let kept = &mut octave.listening.kept;
            kept.reading = std::mem::take(&mut kept.late);
            kept.reading
        }) {
            read(&task).await;
        }
    });
}

async fn ask(context: &CoreContext, intent: OfflineMusicIntent) -> Option<OfflineMusicAnswer> {
    match offline::handle(context, OfflineIntent::Music(Box::new(intent))).await {
        Ok(OfflineAnswer::Music(answer)) => Some(*answer),
        _ => None,
    }
}

async fn read(context: &CoreContext) {
    // Base fermée : rien n'est su, ce qui était remis reste.
    let Some(OfflineMusicAnswer::MusicList(kept)) = ask(context, OfflineMusicIntent::MusicList).await else {
        return;
    };
    let complete: Vec<OfflineMusicTrack> = kept
        .tracks
        .into_iter()
        .filter(|kept| kept.track.status == "complete")
        .collect();
    let named: Vec<(String, i64)> = complete
        .iter()
        .map(|kept| (kept.track.track_key.clone(), kept.track.file_id))
        .collect();
    if context.read_state(|octave: &OctaveState| octave.listening.kept.given.as_ref() == Some(&named)) {
        return;
    }
    let renames = renames(context, &complete).await;
    let mut sources = HashMap::new();
    for kept in complete {
        let track_key = kept.track.track_key.clone();
        let asked = OfflineMusicIntent::MusicSource {
            track_key: track_key.clone(),
        };
        // Un fichier parti ou tronqué : le serveur, comme si rien n'était gardé.
        if let Some(OfflineMusicAnswer::MusicSource(Some(path))) = ask(context, asked).await {
            sources.insert(track_key, source_of(&kept, &path));
        }
    }
    under_today_keys(&mut sources, &renames);
    act(context, |octave, fx, _, _| {
        octave.listening.kept.given = Some(named);
        set_kept(octave, fx, sources);
    });
}

/// Les titres d'une extension qui ont changé de clé depuis qu'ils sont gardés ; rien à demander sans copie venue d'elle.
async fn renames(context: &CoreContext, complete: &[OfflineMusicTrack]) -> Vec<(String, TrackRef)> {
    if !complete.iter().any(|kept| kept.track.origin == "external") {
        return Vec::new();
    }
    let Some(provider) = music_extension(context).await else {
        return Vec::new();
    };
    let pending = gestures::pending(context, &provider).await.unwrap_or_default();
    renames_of(pending["items"].as_array().map_or(&[], Vec::as_slice))
}

/// La copie gardée sous la clé d'hier répond aussi sous celle d'aujourd'hui ; un titre gardé sous les deux lit la sienne. PUR.
fn under_today_keys(sources: &mut HashMap<String, Value>, renames: &[(String, TrackRef)]) {
    for (former, today) in renames {
        if !sources.contains_key(today.key())
            && let Some(source) = sources.get(former).cloned()
        {
            sources.insert(today.key().to_owned(), source);
        }
    }
}

/// Un fichier de l'appareil, en adresse. Sur un téléphone la racine EST déjà une adresse `file://`, échappée : seul ce
/// qu'on colle derrière s'échappe ; un chemin nu s'échappe en entier. PUR.
fn under(root: &str, rel: &str) -> String {
    if !root.starts_with("file://") {
        return file_url(&format!("{root}{rel}"));
    }
    let escaped = file_url(&format!("/{rel}"));
    format!("{root}{}", escaped.strip_prefix("file:///").unwrap_or(&escaped))
}

/// La source d'une copie : son fichier, et sa pochette gardée à côté (l'écran verrouillé, sans réseau). PUR.
fn source_of(kept: &OfflineMusicTrack, path: &str) -> Value {
    let Some(root) = path.strip_suffix(kept.rel_path.as_str()) else {
        return kept_source(&kept.track, "", Some(&file_url(path)));
    };
    let mut source = kept_source(&kept.track, "", Some(&under(root, &kept.rel_path)));
    if let Some(cover) = kept.track.cover_rel.as_deref().filter(|rel| !rel.is_empty()) {
        source["kept"]["coverUri"] = Value::from(under(root, cover));
    }
    source
}

#[cfg(test)]
mod tests;
