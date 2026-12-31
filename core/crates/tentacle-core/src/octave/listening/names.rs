//! LE NOM DE LA PLAYLIST d'où joue la file (« Lu depuis Route de nuit »). Le titre en cours ne le dit pas : il vient de la liste
//! des playlists du compte, demandée une fois si personne ne l'a lue.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::PlayingFrom;
use crate::context::CoreContext;
use crate::octave::net::{self, MusicCall};
use crate::octave::player::shell::act;
use crate::octave::state::OctaveState;

#[derive(Default)]
pub struct PlaylistNames {
    known: HashMap<String, String>,
    /// Les playlists cherchées et absentes de la liste : elles ne se redemandent pas.
    asked: HashSet<String>,
}

/// La source, avec le nom de sa playlist s'il est connu.
pub(super) fn named(octave: &OctaveState, mut from: PlayingFrom) -> PlayingFrom {
    if from.kind == "playlist" && from.name.is_none() {
        from.name = from
            .id
            .as_ref()
            .and_then(|id| octave.listening.names.known.get(id))
            .cloned();
    }
    from
}

/// La liste des playlists vient d'être lue.
pub(super) fn learn(context: &CoreContext, playlists: &[Value]) {
    let known: HashMap<String, String> = playlists
        .iter()
        .filter_map(|one| Some((one["jellyfinId"].as_str()?.to_owned(), one["name"].as_str()?.to_owned())))
        .collect();
    act(context, |octave, _, _, _| {
        if octave.listening.names.known != known {
            octave.listening.names.known = known;
            octave.player.touch();
        }
    });
}

/// L'écran montre cette source : si son nom manque, il se cherche, une fois.
pub(super) fn look_for(context: &CoreContext, from: Option<&PlayingFrom>) {
    let Some(id) = from
        .filter(|from| from.kind == "playlist" && from.name.is_none())
        .and_then(|from| from.id.clone())
    else {
        return;
    };
    if !context.with_state(|octave: &mut OctaveState| octave.listening.names.asked.insert(id)) {
        return;
    }
    let background = context.clone();
    context.tasks.spawn(async move {
        if let Ok(Value::Array(playlists)) = net::run(&background, MusicCall::Playlists).await {
            learn(&background, &playlists);
        }
    });
}
