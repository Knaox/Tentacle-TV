//! La lecture d'un titre GARDÉ sur cette machine (D-9) — `useLocalSource` et
//! `useLocalPlaybackReporting` de la référence. AVANT toute requête au serveur, le moteur hors
//! ligne dit s'il garde un fichier lisible de ce titre (`localSource`, revérifié sur le disque) ;
//! si oui, le lecteur le prend tel quel : aucun flux négocié, aucun rapport en direct à Jellyfin.
//! La progression va au moteur toutes les 10 s et à l'arrêt (`savePlaybackState`, sa file de
//! resynchronisation la rejoint à Jellyfin) ; la purge l'épargne tant qu'il joue
//! (`setNowPlaying` / `clearNowPlaying`). Un moteur hors ligne absent (bancs) ou qui tarde
//! (1,5 s) : le titre s'ouvre chez Jellyfin, comme s'il n'était pas gardé.

use std::pin::pin;
use std::rc::Rc;
use std::time::{Duration, Instant};

use futures_util::future::{Either, select};
use gpui::{App, AsyncApp, Context};
use tentacle_client::{
    Client, OfflineAnswer, OfflineIntent, OfflineLocalAnswer, OfflineLocalIntent, OfflineLocalSource, PlaybackWatchItem,
};
use tentacle_core::offline::rules::local_playback::local_playback_state;
use tentacle_core::playback::tracking::{EpisodeCodeStyle, format_episode_code};

use crate::contract::{ExternalSubtitle, LoadRequest, StreamKind};

use super::opening::{Opening, step};
use super::watch::WatchSession;

const TICKS_PER_SECOND: f64 = 10_000_000.0;

/// Le temps laissé au moteur hors ligne pour dire s'il garde ce titre.
const LOOKUP_MAX: Duration = Duration::from_millis(1_500);

/// `SAVE_INTERVAL_MS` : la progression locale se range toutes les 10 s.
pub(super) const SAVE_EVERY: Duration = Duration::from_secs(10);

/// Le fichier gardé de ce titre, s'il y en a un lisible et que le moteur le dit à temps.
pub(super) async fn local_source(client: &Client, item_id: &str, cx: &AsyncApp) -> Option<OfflineLocalSource> {
    let intent = OfflineIntent::Local(Box::new(OfflineLocalIntent::LocalSource {
        item_id: item_id.to_owned(),
    }));
    let ask = pin!(client.ask(intent));
    let late = pin!(cx.background_executor().timer(LOOKUP_MAX));
    match select(ask, late).await {
        Either::Left((Ok(OfflineAnswer::Local(answer)), _)) => match *answer {
            OfflineLocalAnswer::LocalSource(source) => source.map(|source| *source),
            _ => None,
        },
        _ => None,
    }
}

/// La séance que le MOTEUR sert (I-10 ; hors ligne : série, voisins GARDÉS, trickplay local), à temps.
pub(super) async fn served_watch(client: &Client, item_id: &str, cx: &AsyncApp) -> Option<PlaybackWatchItem> {
    let ask = pin!(super::engine::watch_item(client, item_id));
    let late = pin!(cx.background_executor().timer(LOOKUP_MAX));
    match select(ask, late).await {
        Either::Left((Ok(watch), _)) => Some(watch),
        _ => None,
    }
}

/// L'habillage d'un fichier gardé : la séance du moteur s'il l'a servie (Épisodes, Suivant, aperçu de la
/// barre), PISTES et reprise restant celles du fichier (le lecteur les lit sur lui) ; sinon sa méta.
pub(super) fn local_watch(
    item_id: &str,
    source: &OfflineLocalSource,
    served: Option<PlaybackWatchItem>,
) -> PlaybackWatchItem {
    let local = watch_of(item_id, source);
    let Some(served) = served.filter(|served| served.item_id == item_id) else {
        return local;
    };
    PlaybackWatchItem {
        audio_tracks: local.audio_tracks,
        subtitle_tracks: local.subtitle_tracks,
        default_audio_index: local.default_audio_index,
        default_subtitle_index: local.default_subtitle_index,
        resume_seconds: local.resume_seconds,
        media_source_id: None,
        runtime_seconds: served.runtime_seconds.or(local.runtime_seconds),
        ..served
    }
}

/// Une demande au moteur hors ligne dont la réponse ne change rien (un échec n'arrête pas la lecture).
async fn tell(client: &Client, intent: OfflineLocalIntent) {
    let _ = client.ask(OfflineIntent::Local(Box::new(intent))).await;
}

/// Où reprendre : à la position gardée, au début pour un titre déjà vu (comme Jellyfin).
pub(super) fn start_seconds(source: &OfflineLocalSource) -> f64 {
    if source.played {
        0.0
    } else {
        source.position_ticks as f64 / TICKS_PER_SECOND
    }
}

/// Ce que l'habillage sait du titre, tiré de la méta dénormalisée du fichier gardé — sans aucun
/// DTO du serveur (le lecteur reste présentable cent pour cent hors ligne).
pub(super) fn watch_of(item_id: &str, source: &OfflineLocalSource) -> PlaybackWatchItem {
    let name = source.title.clone().unwrap_or_default();
    let is_episode = source.series_name.is_some();
    let code = format_episode_code(
        source.parent_index_number.map(|n| n as f64),
        source.index_number.map(|n| n as f64),
        EpisodeCodeStyle::Padded,
    );
    PlaybackWatchItem {
        item_id: item_id.to_owned(),
        item: serde_json::json!({ "Id": item_id, "Name": name }),
        title: source.series_name.clone().unwrap_or_else(|| name.clone()),
        episode_line: is_episode.then(|| format!("{code} — {name}")),
        is_episode,
        series_id: None,
        season_id: None,
        runtime_seconds: source.runtime_ticks.map(|ticks| ticks as f64 / TICKS_PER_SECOND),
        resume_seconds: Some(start_seconds(source)),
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

/// Le fichier passé au lecteur (chemin absolu), ses sous-titres gardés à côté.
pub(super) fn load_local(watch: &PlaybackWatchItem, source: &OfflineLocalSource) -> LoadRequest {
    let external_subtitles = source
        .subtitle_files
        .iter()
        .enumerate()
        .map(|(index, file)| ExternalSubtitle {
            key: format!("local-{index}"),
            url: file.absolute_path.clone(),
            codec: file.file_name.rsplit('.').next().unwrap_or("srt").to_ascii_lowercase(),
            language: None,
            label: file.file_name.clone(),
            forced: false,
        })
        .collect();
    LoadRequest {
        url: source.absolute_path.clone(),
        kind: StreamKind::Local,
        start_seconds: start_seconds(source),
        start_paused: false,
        audio: None,
        subtitle: Default::default(),
        external_subtitles,
        headers: Vec::new(),
        known_duration_seconds: watch.runtime_seconds,
        title: watch.title.clone(),
        subtitle_line: watch.episode_line.clone(),
        poster_url: None,
        // Un fichier du disque : débit inconnu — la réserve arrière au plafond, reposée ici.
        engine_options: crate::video::open_options(None, false),
    }
}

/// La progression à ranger (`localPlaybackState` du moteur) : `None` sans rien à dire (nulle, pas vue).
pub(super) fn progress(item_id: &str, seconds: f64, duration: Option<f64>) -> Option<OfflineLocalIntent> {
    let state = local_playback_state(seconds, duration.unwrap_or(0.0), None);
    (state.ticks > 0.0 || state.played).then(|| OfflineLocalIntent::SavePlaybackState {
        item_id: item_id.to_owned(),
        position_ticks: state.ticks as i64,
        played: state.played,
        queue_for_sync: true,
    })
}

impl WatchSession {
    /// Le fichier gardé passé au lecteur : la séance est prête sans réseau.
    pub(super) fn start_local(
        &mut self,
        item_id: &str,
        (source, served): (OfflineLocalSource, Option<PlaybackWatchItem>),
        cx: &mut Context<Self>,
    ) {
        step("local");
        let watch = Rc::new(local_watch(item_id, &source, served));
        let load = load_local(&watch, &source);
        self.player.update(cx, |player, cx| player.load(load, cx));
        let mut told = vec![OfflineLocalIntent::SetNowPlaying {
            item_id: item_id.to_owned(),
        }];
        // Un titre déjà vu repart du début et redevient « non vu » ici : sans cela il repartirait
        // de zéro à chaque ouverture (la référence, `restartLocalPlayback`).
        if source.played {
            told.push(OfflineLocalIntent::RestartPlayback {
                item_id: item_id.to_owned(),
            });
        }
        send(&self.client, told, cx);
        self.local = Some(Rc::new(source));
        self.watch = Some(Ok(watch));
        self.opening = Opening::Ready;
        self.local_saved = Some(Instant::now());
        cx.notify();
    }

    /// Toutes les 10 s de lecture locale : la progression rangée par le moteur.
    /// `at` : la position et la durée du lecteur à cette image.
    pub(super) fn save_local_due(&mut self, at: (Option<f64>, Option<f64>), cx: &mut App) {
        if self.local.is_none() || self.local_saved.is_some_and(|at| at.elapsed() < SAVE_EVERY) {
            return;
        }
        self.local_saved = Some(Instant::now());
        let saved = self.local_progress(at);
        send(&self.client, saved.into_iter().collect(), cx);
    }

    /// L'arrêt d'une lecture locale : la dernière progression, puis la purge cesse de l'épargner.
    pub(super) fn finish_local(&mut self, at: (Option<f64>, Option<f64>), cx: &mut App) {
        let Some(item_id) = self.local_item() else { return };
        let mut told: Vec<_> = self.local_progress(at).into_iter().collect();
        told.push(OfflineLocalIntent::ClearNowPlaying { item_id });
        send(&self.client, told, cx);
    }

    fn local_item(&self) -> Option<String> {
        self.local.as_ref()?;
        self.watch.as_ref()?.as_ref().ok().map(|watch| watch.item_id.clone())
    }

    fn local_progress(&self, (position, duration): (Option<f64>, Option<f64>)) -> Option<OfflineLocalIntent> {
        let seconds = position.filter(|seconds| seconds.is_finite())?;
        progress(&self.local_item()?, seconds, duration)
    }
}

/// Les demandes au moteur hors ligne, dans l'ordre, sans attendre.
fn send(client: &Client, intents: Vec<OfflineLocalIntent>, cx: &mut App) {
    if intents.is_empty() {
        return;
    }
    let client = client.clone();
    super::pending::spawn(cx, async move {
        for intent in intents {
            tell(&client, intent).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> OfflineLocalSource {
        serde_json::from_value(serde_json::json!({
            "fileId": 1, "variant": "original", "absolutePath": "/x/e.mkv", "subtitleFiles": [],
            "positionTicks": 300_000_000i64, "played": false, "autoDeleteAfterWatch": false,
            "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null, "title": "Le Choix",
            "seriesName": "Breaking Bad", "runtimeTicks": 600_000_000i64, "indexNumber": 2,
            "parentIndexNumber": 1, "libraryId": null, "seriesId": "s", "audioStreamIndex": null
        }))
        .expect("une source")
    }

    #[test]
    fn la_seance_du_moteur_porte_serie_voisins_et_trickplay_mais_pas_les_pistes() {
        let local = local_watch("e", &source(), None);
        assert!(local.series_id.is_none() && local.next_episode.is_none());
        let mut served = local.clone();
        served.series_id = Some("s".into());
        let next = serde_json::json!({ "itemId": "e3", "title": "S01E03", "imageUrl": null, "description": null });
        served.next_episode = serde_json::from_value(next).ok();
        served.resume_seconds = Some(99.0);
        let merged = local_watch("e", &source(), Some(served.clone()));
        assert_eq!(merged.series_id.as_deref(), Some("s"));
        assert!(merged.next_episode.is_some() && merged.next_episode == served.next_episode);
        assert_eq!(merged.resume_seconds, Some(30.0)); // celle du fichier gardé
        // Une séance d'un autre titre ne s'applique pas.
        assert!(local_watch("autre", &source(), Some(served)).series_id.is_none());
    }

    #[test]
    fn nothing_is_saved_before_the_first_second_and_the_end_marks_watched() {
        assert!(progress("i", 0.0, Some(100.0)).is_none());
        let Some(OfflineLocalIntent::SavePlaybackState {
            position_ticks, played, ..
        }) = progress("i", 12.5, Some(100.0))
        else {
            panic!("une position à ranger");
        };
        assert_eq!((position_ticks, played), (125_000_000, false));
        assert!(matches!(
            progress("i", 95.0, Some(100.0)),
            Some(OfflineLocalIntent::SavePlaybackState { played: true, .. })
        ));
        // Durée inconnue : jamais « vu ».
        assert!(matches!(
            progress("i", 95.0, None),
            Some(OfflineLocalIntent::SavePlaybackState { played: false, .. })
        ));
    }
}
