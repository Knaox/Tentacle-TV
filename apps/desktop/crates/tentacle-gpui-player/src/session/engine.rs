//! Ce que le lecteur DEMANDE au moteur — la séance d'un titre,
//! l'ouverture de son flux (profil d'appareil compris), la coquille de lecture,
//! le suivi rapporté à Jellyfin. Rien n'est décidé ici : on demande, on passe.

use tentacle_client::{
    Client, MediaImageRequest, PlaybackAddressAnswer, PlaybackAddressIntent, PlaybackAnswer, PlaybackEpisodesPanel,
    PlaybackIntent, PlaybackOpenAnswer, PlaybackOpenFailure, PlaybackOpenInput, PlaybackOpenIntent,
    PlaybackOpenOutcome, PlaybackOpening, PlaybackOverlayAnswer, PlaybackOverlayFacts, PlaybackOverlayGesture,
    PlaybackOverlayIntent, PlaybackOverlayView, PlaybackProfileRequest, PlaybackQualityAnswer, PlaybackQualityIntent,
    PlaybackReportsAnswer, PlaybackReportsIntent, PlaybackTracksAnswer, PlaybackTracksIntent, PlaybackTrickplayFrame,
    PlaybackWatchAnswer, PlaybackWatchIntent, PlaybackWatchItem, QualityMediaSource, QualityPreset,
    TrackingPlaybackProps, TrickplaySelection,
};
use tentacle_core::playback::tracks::TrackWords;
use tentacle_gpui_kit::t;

/// Un refus du moteur ou de Jellyfin, par son code (liste fermée).
pub type Failure = String;

const TICKS_PER_SECOND: f64 = 10_000_000.0;

async fn ask(client: &Client, intent: PlaybackIntent) -> Result<PlaybackAnswer, Failure> {
    client.ask(intent).await.map_err(|refused| refused.code)
}

/// La séance d'un titre : titres, pistes, affiche, reprise, voisins.
pub async fn watch_item(client: &Client, item_id: &str) -> Result<PlaybackWatchItem, Failure> {
    let intent = PlaybackIntent::Watch(Box::new(PlaybackWatchIntent::WatchItem {
        item_id: item_id.to_owned(),
    }));
    match ask(client, intent).await? {
        PlaybackAnswer::Watch(answer) => match *answer {
            PlaybackWatchAnswer::WatchItem(item) => Ok(*item),
            PlaybackWatchAnswer::WatchEpisodes(_) => Err("unexpected_answer".to_owned()),
        },
        _ => Err("unexpected_answer".to_owned()),
    }
}

/// Le panneau « Épisodes » : les saisons, les épisodes de la saison montrée (`None` : celle de
/// l'épisode en lecture), prêts à afficher.
pub async fn watch_episodes(
    client: &Client,
    series_id: &str,
    season_id: Option<String>,
    playing_item_id: &str,
    playing_season_id: Option<String>,
) -> Result<PlaybackEpisodesPanel, Failure> {
    let intent = PlaybackIntent::Watch(Box::new(PlaybackWatchIntent::WatchEpisodes {
        series_id: series_id.to_owned(),
        season_id,
        playing_item_id: playing_item_id.to_owned(),
        playing_season_id,
    }));
    match ask(client, intent).await? {
        PlaybackAnswer::Watch(answer) => match *answer {
            PlaybackWatchAnswer::WatchEpisodes(panel) => Ok(*panel),
            PlaybackWatchAnswer::WatchItem(_) => Err("unexpected_answer".to_owned()),
        },
        _ => Err("unexpected_answer".to_owned()),
    }
}

/// L'image d'un épisode, en grand : celle du panneau fait 240 de large. Hors ligne, celle que l'appareil garde.
pub async fn episode_picture(client: &Client, item_id: &str) -> Option<String> {
    let intent = PlaybackIntent::Address(Box::new(PlaybackAddressIntent::MediaImageUrl {
        item_id: item_id.to_owned(),
        image_type: "Primary".to_owned(),
        request: Some(MediaImageRequest {
            width: Some(640.0),
            quality: Some(85.0),
            ..MediaImageRequest::default()
        }),
    }));
    match ask(client, intent).await.ok()? {
        PlaybackAnswer::Address(answer) => match *answer {
            PlaybackAddressAnswer::MediaImageUrl(url) => url,
            _ => None,
        },
        _ => None,
    }
}

/// Une piste en deux temps : sa langue, puis ce qui la précise (« Dolby Digital+ · 5.1 »).
pub async fn describe_track(client: &Client, label: &str) -> Option<(String, Option<String>)> {
    let intent = PlaybackIntent::Tracks(Box::new(PlaybackTracksIntent::DescribeTrack {
        label: label.to_owned(),
        words: TrackWords {
            default: t!("player:panels.trackDefault"),
            forced: t!("player:panels.trackForced"),
            external: t!("player:panels.trackExternal"),
        },
    }));
    match ask(client, intent).await.ok()? {
        PlaybackAnswer::Tracks(answer) => match *answer {
            PlaybackTracksAnswer::DescribeTrack(words) => Some((words.title, words.detail)),
            _ => None,
        },
        _ => None,
    }
}

/// La case d'une planche de vignettes pour un instant du titre (survol de la barre), choisie et
/// adressée par le moteur.
pub async fn trickplay_frame(
    client: &Client,
    item_id: &str,
    selection: TrickplaySelection,
    position_ms: f64,
) -> Option<PlaybackTrickplayFrame> {
    let intent = PlaybackIntent::Address(Box::new(PlaybackAddressIntent::TrickplayFrame {
        item_id: item_id.to_owned(),
        selection,
        position_ms,
    }));
    match ask(client, intent).await.ok()? {
        PlaybackAnswer::Address(answer) => match *answer {
            PlaybackAddressAnswer::TrickplayFrame(frame) => Some(frame),
            _ => None,
        },
        _ => None,
    }
}

/// Ce que l'écran demande à l'ouverture (ou à une renégociation).
#[derive(Clone, Debug, PartialEq)]
pub struct OpenRequest {
    pub item_id: String,
    pub media_source_id: Option<String>,
    pub audio_index: Option<f64>,
    pub subtitle_index: Option<f64>,
    pub start_seconds: f64,
    /// Un palier de qualité : débit total et définition ; `None` : « Originale ».
    pub tier: Option<(f64, Option<f64>)>,
}

/// Ouvre (ou renégocie) la lecture.
pub async fn open(
    client: &Client,
    profile: PlaybackProfileRequest,
    request: &OpenRequest,
) -> Result<Result<PlaybackOpening, PlaybackOpenFailure>, Failure> {
    let input = PlaybackOpenInput {
        item_id: request.item_id.clone(),
        profile,
        media_source_id: request.media_source_id.clone(),
        audio_stream_index: request.audio_index,
        subtitle_stream_index: request.subtitle_index,
        start_time_ticks: (request.start_seconds > 0.0).then(|| (request.start_seconds * TICKS_PER_SECOND).round()),
        max_streaming_bitrate: request.tier.map(|(bitrate, _)| bitrate),
        max_width: None,
        max_height: request.tier.and_then(|(_, height)| height),
        force_transcode: false,
        restart: None,
        rights: None,
        native: None,
    };
    let intent = PlaybackIntent::Open(Box::new(PlaybackOpenIntent::OpenPlayback(Box::new(input))));
    match ask(client, intent).await? {
        PlaybackAnswer::Open(answer) => match *answer {
            PlaybackOpenAnswer::OpenPlayback(PlaybackOpenOutcome::Opened(opening)) => Ok(Ok(*opening)),
            PlaybackOpenAnswer::OpenPlayback(PlaybackOpenOutcome::Failed(failure)) => Ok(Err(failure)),
            _ => Err("unexpected_answer".to_owned()),
        },
        _ => Err("unexpected_answer".to_owned()),
    }
}

/// Les paliers de qualité de la source ouverte, « Original » en tête (vide : aucun choix).
pub async fn quality_ladder(client: &Client, media_source: &serde_json::Value) -> Vec<QualityPreset> {
    let source = serde_json::from_value::<QualityMediaSource>(media_source.clone())
        .ok()
        .map(Box::new);
    let intent = PlaybackIntent::Quality(Box::new(PlaybackQualityIntent::QualityLadder { source }));
    match ask(client, intent).await {
        Ok(PlaybackAnswer::Quality(answer)) => match *answer {
            PlaybackQualityAnswer::QualityLadder(ladder) => ladder,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// Un pas de la coquille de lecture (bouton de saut, carte de la suite…).
pub async fn overlay_frame(
    client: &Client,
    session: &str,
    facts: PlaybackOverlayFacts,
    gesture: Option<PlaybackOverlayGesture>,
) -> Option<PlaybackOverlayView> {
    let intent = PlaybackIntent::Overlay(Box::new(PlaybackOverlayIntent::OverlayFrame {
        session: session.to_owned(),
        facts: Box::new(facts),
        gesture,
    }));
    match ask(client, intent).await.ok()? {
        PlaybackAnswer::Overlay(answer) => match *answer {
            PlaybackOverlayAnswer::OverlayFrame(view) => Some(*view),
            _ => None,
        },
        _ => None,
    }
}

pub async fn overlay_close(client: &Client, session: &str) {
    let intent = PlaybackIntent::Overlay(Box::new(PlaybackOverlayIntent::OverlayClose {
        session: session.to_owned(),
    }));
    let _ = ask(client, intent).await;
}

/// Les rapports de lecture sont-ils RETENUS ? Banc dans les conditions de Damien (profil COPIÉ du
/// sien, ses données) : aucun rapport ne part — un début de lecture remet « vu » à faux et compte une
/// lecture chez Jellyfin. Jamais hors de la fonction `bench`.
pub fn reports_held() -> bool {
    cfg!(feature = "bench") && std::env::var_os("TENTACLE_BENCH_NO_REPORTS").is_some()
}

/// Un rapport à Jellyfin (début, position, saut, arrêt) — un envoi raté n'est
/// jamais une erreur de l'écran. Rend ce que le moteur en dit (`None` : retenu, ou refusé).
pub async fn report(client: &Client, intent: PlaybackReportsIntent) -> Option<PlaybackReportsAnswer> {
    if reports_held() {
        eprintln!("[lecteur] banc : rapport de lecture retenu (TENTACLE_BENCH_NO_REPORTS)");
        return None;
    }
    match ask(client, PlaybackIntent::Reports(Box::new(intent))).await.ok()? {
        PlaybackAnswer::Reports(answer) => Some(*answer),
        _ => None,
    }
}

/// La description de la lecture en cours, pour le suivi.
pub fn tracking_props(opening: &PlaybackOpening, item_id: &str, audio: Option<f64>) -> TrackingPlaybackProps {
    TrackingPlaybackProps {
        item_id: Some(item_id.to_owned()),
        media_source_id: opening.media_source_id.clone(),
        is_direct_play: opening.is_direct_play,
        is_direct_stream: Some(opening.is_direct_stream),
        play_session_id: opening.play_session_id.clone(),
        audio_stream_index: audio.unwrap_or(0.0),
        subtitle_stream_index: None,
        edges_only: None,
    }
}

/// Les passages du titre (intro, générique…) ; `None` : aucun contrat rendu.
pub async fn segments(client: &Client, item_id: &str) -> Option<tentacle_client::PlaybackSegmentsResponse> {
    let intent = PlaybackIntent::SegmentsLoad(Box::new(tentacle_client::PlaybackSegmentsLoadIntent::LoadSegments {
        item_id: item_id.to_owned(),
    }));
    match ask(client, intent).await.ok()? {
        PlaybackAnswer::SegmentsLoad(answer) => match *answer {
            tentacle_client::PlaybackSegmentsLoadAnswer::LoadSegments(response) => response,
        },
        _ => None,
    }
}
