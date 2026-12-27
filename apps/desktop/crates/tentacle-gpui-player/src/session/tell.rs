//! CE QUE FAIT LE LECTEUR, raconté au moteur : son état quand il change, ses pistes, ses faits ponctuels. Des faits,
//! dans ses mots ; le moteur en tire le suivi de Jellyfin, la qualité, la panne, les échecs, les passages.

use gpui::{App, Context, Entity};
use tentacle_client::{
    PlaybackSessionIntent, PlayerFacts, PlayerFault, PlayerListedTrack, PlayerNotice as Notice, PlayerPhase as Phase,
    PlayerReport, PlayerSample, PlayerSubtitle, PlayerTracks,
};

use super::step;
use super::watch::WatchSession;
use crate::contract::{
    PlayerError, PlayerErrorCode, PlayerNotice, PlayerPhase, PlayerState, PlayerTrack, SubtitleChoice,
};
use crate::video::Player;

/// Ce qui a déjà été dit de l'ouverture en cours : une redite ne part pas.
#[derive(Default)]
pub(super) struct Told {
    facts: Option<PlayerFacts>,
    tracks: Option<PlayerTracks>,
}

/// L'échec du lecteur, dans la liste fermée du moteur.
fn fault_of(error: PlayerError) -> PlayerFault {
    match (error.code, error.engine_code) {
        (PlayerErrorCode::Aborted, _) => PlayerFault::Replaced,
        (PlayerErrorCode::MediaMissing, _) => PlayerFault::MissingFile,
        // Le cœur ou sa surface n'ont pas pu naître : le lecteur, par nature.
        (PlayerErrorCode::EngineFailed, _) => PlayerFault::EngineFailed,
        (PlayerErrorCode::Network, None) => PlayerFault::StreamLost,
        (_, code) => PlayerFault::Mpv { code, message: None },
    }
}

fn facts_of(state: &PlayerState) -> PlayerFacts {
    PlayerFacts {
        phase: match state.phase {
            PlayerPhase::Idle => Phase::Idle,
            PlayerPhase::Loading => Phase::Loading,
            PlayerPhase::Ready => Phase::Ready,
            PlayerPhase::Ended => Phase::Ended,
            PlayerPhase::Failed => Phase::Failed,
        },
        started: state.started,
        paused: state.paused,
        buffering: state.buffering,
        seeking: state.seeking,
        position_seconds: state.position_seconds.filter(|seconds| seconds.is_finite()),
        duration_seconds: state.duration_seconds,
        aimed_seconds: state.aimed_seconds,
        sample: None,
        input_bps: state.input_bps,
        fault: state.error.map(fault_of),
    }
}

fn track_of(track: &PlayerTrack) -> PlayerListedTrack {
    PlayerListedTrack {
        id: track.id.0.clone(),
        language: track.language.clone(),
        title: track.title.clone(),
        codec: track.codec.clone(),
        forced: track.forced,
        default: track.default,
        file: track.external_key.clone(),
    }
}

fn tracks_of(state: &PlayerState) -> PlayerTracks {
    PlayerTracks {
        audio: state.audio_tracks.iter().map(track_of).collect(),
        subtitles: state.subtitle_tracks.iter().map(track_of).collect(),
        audio_on: state.current_audio.as_ref().map(|track| track.0.clone()),
        subtitle_on: match &state.current_subtitle {
            SubtitleChoice::Off => PlayerSubtitle::Off,
            SubtitleChoice::Embedded(track) => PlayerSubtitle::Track { id: track.0.clone() },
            SubtitleChoice::External(key) => PlayerSubtitle::File { key: key.clone() },
        },
        width: state.video.as_ref().map(|video| f64::from(video.width)),
    }
}

/// Où il en est à l'instant, avec l'heure de la mesure sur le fil de mpv : ce qu'une salle « Regarder ensemble » compare.
fn sample_of(player: &Player) -> Option<PlayerSample> {
    let dated = player.dated_position().filter(|sample| sample.position.is_finite())?;
    Some(PlayerSample {
        position_seconds: dated.position,
        at_ms: dated.at_ms,
    })
}

/// Un fait ponctuel que le moteur attend ; `None` : il se lit dans l'état, ou ne regarde que l'écran.
fn notice_of(notice: &PlayerNotice) -> Option<Notice> {
    match notice {
        PlayerNotice::FirstFrame { .. } => Some(Notice::FirstFrame),
        PlayerNotice::SeekCompleted { position_seconds, .. } => Some(Notice::SeekLanded {
            seconds: *position_seconds,
        }),
        PlayerNotice::PlayStateChanged { .. } => Some(Notice::PauseChanged),
        PlayerNotice::Ended { .. } => Some(Notice::Ended),
        _ => None,
    }
}

impl WatchSession {
    /// L'ouverture du moteur que le lecteur joue en ce moment ; `None` : un autre flux y est encore.
    fn playing_load(&self, state: &PlayerState) -> Option<u32> {
        self.load
            .filter(|(_, player_load)| *player_load == state.load_id)
            .map(|(load, _)| load)
    }

    fn report(&self, report: PlayerReport, cx: &App) {
        self.tell_engine(|session| PlaybackSessionIntent::SessionReport { session, report }, cx);
    }

    /// L'état du lecteur, s'il a changé depuis la dernière fois.
    pub(super) fn tell_facts(&mut self, cx: &App) {
        let state = self.player.read(cx).state();
        let Some(load) = self.playing_load(state) else { return };
        let (facts, tracks) = (facts_of(state), tracks_of(state));
        let facts = (self.told.facts.as_ref() != Some(&facts)).then_some(facts);
        let tracks = (self.told.tracks.as_ref() != Some(&tracks)).then_some(tracks);
        if facts.is_none() && tracks.is_none() {
            return;
        }
        if facts.is_some() {
            self.told.facts.clone_from(&facts);
        }
        // Datée, elle change à chaque lecture : elle accompagne un fait, elle n'en fait pas un.
        let facts = facts.map(|facts| PlayerFacts {
            sample: sample_of(self.player.read(cx)),
            ..facts
        });
        if tracks.is_some() {
            self.told.tracks.clone_from(&tracks);
        }
        let report = PlayerReport {
            load,
            facts,
            tracks,
            notices: Vec::new(),
        };
        self.report(report, cx);
    }

    /// Le lecteur a changé.
    pub(super) fn watched(&mut self, _: Entity<Player>, cx: &mut Context<Self>) {
        self.tell_facts(cx);
    }

    /// Un fait ponctuel du lecteur.
    pub(super) fn heard(&mut self, _: Entity<Player>, notice: &PlayerNotice, cx: &mut Context<Self>) {
        if matches!(notice, PlayerNotice::FirstFrame { .. }) {
            step("first-frame");
        }
        // L'état d'abord : un fait se lit avec la position où il est arrivé.
        self.tell_facts(cx);
        let load = self.playing_load(self.player.read(cx).state());
        if let (Some(load), Some(notice)) = (load, notice_of(notice)) {
            let report = PlayerReport {
                load,
                notices: vec![notice],
                ..PlayerReport::default()
            };
            self.report(report, cx);
        }
    }

    /// Le lecteur a-t-il perdu son flux sans rien en dire ? Ce que mpv a en réserve le dit.
    pub(super) fn tell_stream(&self, cx: &App) {
        let player = self.player.read(cx);
        let Some(load) = self.playing_load(player.state()) else {
            return;
        };
        let cache = player
            .mpv_property("demuxer-cache-state")
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
        let read = |key: &str| cache.as_ref().and_then(|cache| cache.get(key));
        let checked = Notice::StreamChecked {
            ended: read("eof").and_then(serde_json::Value::as_bool),
            until_seconds: read("cache-end").and_then(serde_json::Value::as_f64),
        };
        let report = PlayerReport {
            load,
            notices: vec![checked],
            ..PlayerReport::default()
        };
        self.report(report, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(code: PlayerErrorCode, engine_code: Option<i64>) -> PlayerFault {
        fault_of(PlayerError {
            code,
            engine_code,
            fatal: true,
        })
    }

    #[test]
    fn a_failure_is_told_in_the_words_of_the_engine() {
        assert_eq!(error(PlayerErrorCode::Network, None), PlayerFault::StreamLost);
        let loading = PlayerFault::Mpv {
            code: Some(-13),
            message: None,
        };
        assert_eq!(error(PlayerErrorCode::Network, Some(-13)), loading);
        assert_eq!(
            error(PlayerErrorCode::MediaMissing, Some(-13)),
            PlayerFault::MissingFile
        );
        assert_eq!(error(PlayerErrorCode::EngineFailed, None), PlayerFault::EngineFailed);
        assert_eq!(error(PlayerErrorCode::Aborted, None), PlayerFault::Replaced);
    }

    #[test]
    fn the_place_a_jump_aimed_at_is_told_with_the_place_mpv_says() {
        let state = PlayerState {
            phase: PlayerPhase::Ended,
            position_seconds: Some(734.0),
            aimed_seconds: Some(300.0),
            ..PlayerState::default()
        };
        let facts = facts_of(&state);
        // Le bureau ne corrige rien : c'est le moteur qui voit que ce n'est pas la fin (`playback::session::aim`).
        assert_eq!((facts.phase, facts.position_seconds), (Phase::Ended, Some(734.0)));
        assert_eq!(facts.aimed_seconds, Some(300.0));
    }

    #[test]
    fn an_unknown_position_is_told_as_unknown() {
        let state = PlayerState {
            position_seconds: Some(f64::NAN),
            ..PlayerState::default()
        };
        assert_eq!(facts_of(&state).position_seconds, None);
    }
}
