//! LA MUSIQUE ET LE RESTE DE L'APP — ce qui la met en pause, ce qui l'arrête. Écrit une fois, ici.
//!
//! La règle dépend de l'APPAREIL (`MusicScope`, dit par l'hôte en s'attachant) :
//! - le bureau : la musique vit avec Octave ; quitter Octave l'arrête et vide la file ;
//! - le téléphone, la tablette (25/12) : elle est de toute l'app ; passer d'Octave aux films n'y touche pas.
//!   Un film, un épisode ou une bande-annonce la met en PAUSE, et elle ne reprend pas seule ; un autre compte,
//!   une déconnexion ou un code l'ARRÊTE : c'est la musique du compte.
//!
//! Personne n'a à prévenir pour un film que le moteur ouvre lui-même (`playback.openSession`) ni pour un compte qui
//! change (`session::install`) : le moteur le sait. Le reste se dit par `octave.musicMoment`.

pub mod account;
pub(crate) mod follow;
mod kept;
pub mod last;
mod names;
pub(crate) mod settings;
mod source;
#[cfg(test)]
mod tests;
mod view;
pub mod widget;
#[cfg(test)]
mod widget_tests;

pub use source::PlayingFrom;
pub use view::{ListeningView, QueueRow, QueueRows, listening_view, queue_rows};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::player::shell::act;
use crate::octave::player::transport::{clear, pause};
use crate::octave::player::{Effect, EngineCommand};
use crate::octave::state::OctaveState;
use crate::playback::PlaybackEvent;
use crate::playback::session::{PlayerOrder, PlayerSessionNews};
use crate::session::route::app_is_behind;

/// À quoi tient la musique sur cet appareil.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveMusicScope")]
pub enum MusicScope {
    /// Au mode Octave (le bureau).
    #[default]
    Mode,
    /// À toute l'app (le téléphone, la tablette).
    App,
}

/// Ce qui arrive dans l'app pendant qu'une musique est là.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveMusicMoment")]
pub enum MusicMoment {
    /// Un film, un épisode ou une bande-annonce part, avec son son.
    Video,
    /// On quitte Octave pour les films.
    ModeLeft,
    /// Un code vient d'être passé (« Qui regarde ? »), même pour revenir sur le même compte.
    CodePassed,
    /// Un autre compte, un autre serveur, ou plus de compte. Le moteur le voit seul.
    AccountLeft,
}

/// Ce que la musique en fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicVerdict {
    Keep,
    Pause,
    /// La lecture s'arrête et la file se vide.
    Stop,
}

/// LA RÈGLE. PURE.
pub fn verdict(scope: MusicScope, moment: MusicMoment) -> MusicVerdict {
    match (scope, moment) {
        (MusicScope::Mode, MusicMoment::ModeLeft) => MusicVerdict::Stop,
        // Au bureau, un film, un code, un autre compte s'ouvrent hors d'Octave : la musique y est déjà arrêtée.
        (MusicScope::Mode, _) => MusicVerdict::Keep,
        (MusicScope::App, MusicMoment::ModeLeft) => MusicVerdict::Keep,
        (MusicScope::App, MusicMoment::Video) => MusicVerdict::Pause,
        (MusicScope::App, MusicMoment::CodePassed | MusicMoment::AccountLeft) => MusicVerdict::Stop,
    }
}

/// Ce que l'écoute garde, à côté du lecteur.
#[derive(Default)]
pub struct Listening {
    pub scope: MusicScope,
    /// Les guets sont posés (une fois par cœur).
    watching: bool,
    /// La dernière phase vue du lecteur (`follow.rs`).
    phase: &'static str,
    /// Les écoutes quittées avec leur compte (`account.rs`).
    left: Vec<account::LeftListening>,
    /// Les copies gardées que le lecteur a reçues (`kept.rs`).
    kept: kept::KeptWatch,
    /// Ce que les widgets montrent (`widget.rs`), et la dernière écoute gardée pour eux (`last.rs`).
    pub(crate) widget: widget::WidgetState,
    pub(super) last: last::Writing,
    /// Le nom des playlists du compte (`names.rs`).
    pub(super) names: names::PlaylistNames,
}

/// L'hôte s'attache et dit à quoi tient la musique.
pub fn attach(context: &CoreContext, scope: MusicScope) {
    let first = context.with_state(|octave: &mut OctaveState| {
        octave.listening.scope = scope;
        scope == MusicScope::App && !std::mem::replace(&mut octave.listening.watching, true)
    });
    if !first {
        return;
    }
    follow::listen(context);
    kept::follow(context);
    // Un titre d'extension se résout et se lit de CET appareil, JavaScript endormi ou non.
    #[cfg(not(target_arch = "wasm32"))]
    crate::octave::client_fetch::agent::configure(context, true, true);
    let task = context.clone();
    context.tasks.spawn(async move { settings::restore(&task).await });
    let listener = context.clone();
    context.events.watch(move |event| {
        if opens_a_film(event) {
            happens(&listener, MusicMoment::Video);
        }
    });
}

/// L'app est derrière, et sa musique le sait (jamais au bureau) : ses rapports s'espacent.
pub(crate) fn notes_app_behind(context: &CoreContext) {
    let behind = app_is_behind(context);
    context.with_state(|octave: &mut OctaveState| {
        octave.player.reporter.behind = behind && octave.listening.scope == MusicScope::App;
    });
}

/// Un film ou un épisode part : la séance de lecture remet son flux au lecteur. PUR.
fn opens_a_film(event: &Event) -> bool {
    let Event::Playback(PlaybackEvent::Session { news, .. }) = event else {
        return false;
    };
    matches!(
        &**news,
        PlayerSessionNews::Order {
            order: PlayerOrder::Load { .. }
        }
    )
}

/// Quelque chose arrive dans l'app : la musique fait ce que dit la règle.
pub fn happens(context: &CoreContext, moment: MusicMoment) {
    let (scope, listening) =
        context.read_state(|octave: &OctaveState| (octave.listening.scope, octave.player.snapshot.current.is_some()));
    if !listening {
        return;
    }
    match verdict(scope, moment) {
        MusicVerdict::Keep => {}
        MusicVerdict::Pause => act(context, |octave, fx, _, _| hand_over(octave, fx)),
        MusicVerdict::Stop => act(context, |octave, fx, _, _| clear(octave, fx)),
    }
}

/// La musique se met en pause et rend à la vidéo ce qu'elle tenait du SYSTÈME (écran verrouillé, touches média, casque),
/// même déjà en pause : le premier « Lecture » de la musique les reprend.
fn hand_over(octave: &mut OctaveState, fx: &mut Vec<Effect>) {
    if octave.player.snapshot.wants_play {
        pause(octave, fx);
    }
    fx.push(Effect::Engine(EngineCommand::HandOver));
}
