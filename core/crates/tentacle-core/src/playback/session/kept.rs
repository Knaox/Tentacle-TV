//! LA LECTURE D'UN TITRE GARDÉ sur l'appareil. AVANT toute requête au serveur, le moteur hors ligne dit s'il garde un
//! fichier lisible de ce titre (revérifié sur le disque) ; si oui, le lecteur le prend tel quel : aucun flux négocié.
//! Jellyfin en est tenu au courant comme d'un flux en lecture directe ; la progression se range AUSSI sur l'appareil,
//! toutes les dix secondes et à l'arrêt (la file durable, le filet). La purge épargne le titre tant qu'il joue. Un
//! moteur hors ligne absent, ou qui tarde : le titre s'ouvre chez Jellyfin, comme s'il n'était pas gardé.

use std::rc::Rc;

use super::choice::EngineSeat;
use super::opening::load_item;
use super::order::{PlayerEngine, PlayerLoad, PlayerStreamKind, PlayerSubtitle, PlayerSubtitleFile};
use super::reports::Dispatch;
use super::seat::Seat;
use super::view::{PlayerOpening, PlayerSessionNews};
use crate::context::CoreContext;
use crate::offline::engine::local_playback::OfflineLocalSource;
use crate::offline::intents::local::{OfflineLocalAnswer, OfflineLocalIntent};
use crate::offline::rules::local_playback::local_playback_state;
use crate::offline::{OfflineAnswer, OfflineIntent};
use crate::playback::tracking::{EpisodeCodeStyle, TrackingPlaybackProps, format_episode_code};
use crate::playback::watch::WatchItem;

const TICKS_PER_SECOND: f64 = 10_000_000.0;
/// Le temps laissé au moteur hors ligne pour dire s'il garde ce titre, puis pour en dire le reste.
const LOOKUP_MAX_MS: u64 = 1_500;
/// La progression locale se range à ce rythme.
const SAVE_EVERY_MS: u64 = 10_000;
/// Ce que la fin d'une lecture locale attend au plus l'arrêt en direct avant de solder la file : la position, elle, est
/// rangée AVANT cette attente.
const STOP_WAIT_MS: u64 = 2_000;

/// Une demande au moteur hors ligne ; un échec n'arrête pas la lecture.
pub(super) async fn tell(context: &CoreContext, intent: OfflineLocalIntent) -> Option<OfflineLocalAnswer> {
    match crate::offline::handle(context, OfflineIntent::Local(Box::new(intent))).await {
        Ok(OfflineAnswer::Local(answer)) => Some(*answer),
        _ => None,
    }
}

/// Le fichier gardé de ce titre, s'il y en a un lisible et que le moteur le dit à temps.
pub(super) async fn kept_source(context: &CoreContext, item_id: &str) -> Option<OfflineLocalSource> {
    let ask = tell(
        context,
        OfflineLocalIntent::LocalSource {
            item_id: item_id.to_owned(),
        },
    );
    match context.timers.timeout(LOOKUP_MAX_MS, ask).await {
        Ok(Some(OfflineLocalAnswer::LocalSource(source))) => source.map(|source| *source),
        _ => None,
    }
}

/// Le titre que le moteur sert, à temps : hors ligne, sa série, ses voisins GARDÉS, ses vignettes.
pub(super) async fn served_item(context: &CoreContext, item_id: &str) -> Option<WatchItem> {
    let ask = load_item(context, item_id);
    context.timers.timeout(LOOKUP_MAX_MS, ask).await.ok()?.ok()
}

/// Où reprendre : à la position gardée ; au début pour un titre déjà vu, comme Jellyfin.
fn resume_of(source: &OfflineLocalSource) -> f64 {
    if source.played {
        0.0
    } else {
        source.position_ticks as f64 / TICKS_PER_SECOND
    }
}

/// Ce que l'on sait du titre par son seul fichier — sans aucune réponse du serveur.
fn item_of(item_id: &str, source: &OfflineLocalSource) -> WatchItem {
    let name = source.title.clone().unwrap_or_default();
    let is_episode = source.series_name.is_some();
    let code = format_episode_code(
        source.parent_index_number.map(|n| n as f64),
        source.index_number.map(|n| n as f64),
        EpisodeCodeStyle::Padded,
    );
    WatchItem {
        item_id: item_id.to_owned(),
        item: serde_json::json!({ "Id": item_id, "Name": name }),
        title: source.series_name.clone().unwrap_or_else(|| name.clone()),
        episode_line: is_episode.then(|| format!("{code} — {name}")),
        is_episode,
        series_id: None,
        season_id: None,
        runtime_seconds: source.runtime_ticks.map(|ticks| ticks as f64 / TICKS_PER_SECOND),
        resume_seconds: Some(resume_of(source)),
        poster_url: None,
        logo_url: None,
        media_source_id: None,
        audio_tracks: Vec::new(),
        subtitle_tracks: Vec::new(),
        default_audio_index: None,
        default_subtitle_index: None,
        previous_episode: None,
        next_episode: None,
        trickplay: None,
    }
}

/// Le titre d'un fichier gardé : celui que le moteur a servi (Épisodes, Suivant, vignettes), PISTES et reprise restant
/// celles du fichier ; sinon ce que le fichier dit de lui-même.
pub(super) fn kept_item(item_id: &str, source: &OfflineLocalSource, served: Option<WatchItem>) -> WatchItem {
    let own = item_of(item_id, source);
    let Some(served) = served.filter(|served| served.item_id == item_id) else {
        return own;
    };
    WatchItem {
        audio_tracks: own.audio_tracks,
        subtitle_tracks: own.subtitle_tracks,
        default_audio_index: own.default_audio_index,
        default_subtitle_index: own.default_subtitle_index,
        resume_seconds: own.resume_seconds,
        media_source_id: None,
        runtime_seconds: served.runtime_seconds.or(own.runtime_seconds),
        ..served
    }
}

/// La clé d'un sous-titre gardé à côté : son rang parmi ceux du titre.
pub(super) fn file_key(rank: usize) -> String {
    format!("local-{rank}")
}

/// Le fichier remis au lecteur (son chemin), ses sous-titres gardés à côté.
fn load_of(load: u32, engine: PlayerEngine, watch: &WatchItem, source: &OfflineLocalSource, start: f64) -> PlayerLoad {
    let files = source.subtitle_files.iter().enumerate();
    PlayerLoad {
        load,
        engine,
        kind: PlayerStreamKind::Kept,
        url: source.absolute_path.clone(),
        reopening: false,
        start_seconds: start,
        offset_seconds: 0.0,
        start_paused: false,
        audio: None,
        subtitle: PlayerSubtitle::Off,
        files: files
            .map(|(rank, file)| PlayerSubtitleFile {
                key: file_key(rank),
                url: file.absolute_path.clone(),
                codec: file.file_name.rsplit('.').next().unwrap_or("srt").to_ascii_lowercase(),
                language: None,
                label: file.file_name.clone(),
                forced: false,
            })
            .collect(),
        duration_seconds: watch.runtime_seconds,
        title: watch.title.clone(),
        subtitle_line: watch.episode_line.clone(),
        poster_url: None,
        // Un fichier du disque : ni débit à ménager, ni réserve à attendre.
        bitrate: None,
        reserve_seconds: None,
        seek_backoff_seconds: 0.0,
    }
}

/// La lecture locale, dite à Jellyfin : un fichier lu tel quel, de la version principale du titre, sans séance négociée.
fn tracking(item_id: &str, source: &OfflineLocalSource) -> TrackingPlaybackProps {
    TrackingPlaybackProps {
        item_id: Some(item_id.to_owned()),
        media_source_id: Some(item_id.to_owned()),
        is_direct_play: true,
        is_direct_stream: Some(false),
        play_session_id: None,
        audio_stream_index: source.audio_stream_index.map_or(0.0, |index| index as f64),
        subtitle_stream_index: None,
        edges_only: None,
    }
}

/// La progression à ranger ; `None` : rien à dire (nulle, pas vue).
fn progress(item_id: &str, seconds: f64, duration: Option<f64>) -> Option<OfflineLocalIntent> {
    let state = local_playback_state(seconds, duration.unwrap_or(0.0), None);
    // Une position de lecteur, en ticks de Jellyfin : loin des bornes d'un entier de 64 bits.
    #[allow(clippy::cast_possible_truncation)]
    let position_ticks = state.ticks as i64;
    (state.ticks > 0.0 || state.played).then(|| OfflineLocalIntent::SavePlaybackState {
        item_id: item_id.to_owned(),
        position_ticks,
        played: state.played,
        queue_for_sync: true,
    })
}

impl Seat {
    /// Le fichier gardé remis au lecteur : la séance est prête sans réseau.
    pub(super) fn start_kept(&self, source: OfflineLocalSource, watch: Rc<WatchItem>, engine: Option<EngineSeat>) {
        let now = self.clock();
        let source = Rc::new(source);
        let opened = self.with(|session| {
            let item_id = session.target.item_id.clone();
            if let Some(engine) = engine {
                session.engine = engine;
            }
            let start = session
                .keep_start(watch.runtime_seconds)
                .unwrap_or_else(|| resume_of(&source));
            session.loads += 1;
            session.kept = Some(source.clone());
            session.kept_saved = now;
            session.item = Some(Ok(watch.clone()));
            session.opening = PlayerOpening::Ready;
            session.settled = false;
            session.list_kept_tracks();
            (
                item_id,
                load_of(session.loads, session.engine.chosen(), &watch, &source, start),
            )
        });
        let Some((item_id, load)) = opened else { return };
        // Le suivi se décrit avant la première image : elle portera le début.
        self.post(Dispatch::Describe(Box::new(tracking(&item_id, &source))));
        self.say(PlayerSessionNews::Item {
            item: Box::new(WatchItem::clone(&watch)),
        });
        self.hand_over(load);
        self.follow_origin();
        self.tell();
        let mut told = vec![OfflineLocalIntent::SetNowPlaying {
            item_id: item_id.clone(),
        }];
        // Un titre déjà vu repart du début et redevient « non vu » ici : sinon il repartirait de zéro à chaque
        // ouverture.
        if source.played {
            told.push(OfflineLocalIntent::RestartPlayback { item_id });
        }
        self.tell_offline(told);
    }

    /// Des demandes au moteur hors ligne, dans l'ordre, sans attendre.
    fn tell_offline(&self, intents: Vec<OfflineLocalIntent>) {
        let context = self.context.clone();
        self.spawn(async move {
            for intent in intents {
                tell(&context, intent).await;
            }
        });
    }

    /// Toutes les dix secondes de lecture locale : la progression rangée.
    pub(super) fn save_kept_due(&self) {
        let now = self.clock();
        let saved = self.with(|session| {
            let due = session.kept.is_some() && now.saturating_sub(session.kept_saved) >= SAVE_EVERY_MS;
            if !due {
                return None;
            }
            session.kept_saved = now;
            progress(&session.target.item_id, session.position()?, session.duration())
        });
        if let Some(saved) = saved.flatten() {
            self.tell_offline(vec![saved]);
        }
    }

    /// La fin d'une lecture locale (l'arrêt EN DIRECT est déjà dans la file des rapports) : la dernière progression
    /// rangée d'abord, la purge cesse de l'épargner, puis, l'arrêt en direct remis, la file de l'appareil est soldée
    /// s'il est passé (le rejouer compterait une lecture de plus) ou vidée en ligne.
    pub(super) async fn finish_kept(&self) {
        let ended = self.closing(|session| {
            session.kept.as_ref()?;
            let item_id = session.target.item_id.clone();
            let saved = session
                .position()
                .and_then(|seconds| progress(&item_id, seconds, session.duration()));
            Some((item_id, saved, session.setup.hold_reports))
        });
        let Some((item_id, saved, held)) = ended.flatten() else {
            return;
        };
        if let Some(saved) = saved {
            tell(&self.context, saved).await;
        }
        let clear = OfflineLocalIntent::ClearNowPlaying {
            item_id: item_id.clone(),
        };
        tell(&self.context, clear).await;
        if held {
            return;
        }
        let _ = self.context.timers.timeout(STOP_WAIT_MS, self.delivered()).await;
        let taken = self.closing(|session| (session.mailbox.start_taken, session.mailbox.stop_taken));
        let (live_started, live_stopped) = taken.unwrap_or_default();
        let settle = OfflineLocalIntent::SettleLocalPlayback {
            item_id,
            live_started,
            live_stopped,
        };
        tell(&self.context, settle).await;
    }
}

#[cfg(test)]
#[path = "kept_tests.rs"]
pub(super) mod tests;
