//! Ce que l'habillage DEMANDE au moteur, hors de la séance : le panneau des épisodes, les vignettes, les mots d'une
//! piste ou d'une baisse de qualité, le flux d'une bande-annonce gardée chez Jellyfin. Rien n'est décidé ici.

use tentacle_client::{
    Client, MediaImageRequest, PlaybackAddressAnswer, PlaybackAddressIntent, PlaybackAnswer, PlaybackEpisodesPanel,
    PlaybackIntent, PlaybackOpenAnswer, PlaybackOpenInput, PlaybackOpenIntent, PlaybackOpenOutcome, PlaybackOpening,
    PlaybackProfileRequest, PlaybackQualityAnswer, PlaybackQualityIntent, PlaybackTracksAnswer, PlaybackTracksIntent,
    PlaybackTrickplayFrame, PlaybackWatchAnswer, PlaybackWatchIntent, PlaybackWatchItem, QualityDrop, QualityDropText,
    TrickplaySelection,
};
use tentacle_core::playback::tracks::TrackWords;
use tentacle_gpui_kit::t;

/// Un refus du moteur ou de Jellyfin, par son code (liste fermée).
pub type Failure = String;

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
        overviews: false,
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

/// Les mots d'une baisse de qualité (la ligne du menu).
pub async fn drop_text(client: &Client, drop: QualityDrop, locale: &str) -> Option<QualityDropText> {
    let intent = PlaybackIntent::Quality(Box::new(PlaybackQualityIntent::QualityDropText {
        drop,
        locale: Some(locale.to_owned()),
    }));
    match ask(client, intent).await.ok()? {
        PlaybackAnswer::Quality(answer) => match *answer {
            PlaybackQualityAnswer::QualityDropText(text) => Some(text),
            _ => None,
        },
        _ => None,
    }
}

/// Le flux d'une vidéo annexe de Jellyfin (une bande-annonce), du début, dans sa qualité d'origine.
pub async fn open_extra(client: &Client, item_id: String) -> Option<PlaybackOpening> {
    let input = PlaybackOpenInput {
        item_id,
        profile: PlaybackProfileRequest::Mpv,
        media_source_id: None,
        audio_stream_index: None,
        subtitle_stream_index: None,
        start_time_ticks: None,
        max_streaming_bitrate: None,
        max_width: None,
        max_height: None,
        force_transcode: false,
        restart: None,
        rights: None,
        native: None,
    };
    let intent = PlaybackIntent::Open(Box::new(PlaybackOpenIntent::OpenPlayback(Box::new(input))));
    match ask(client, intent).await.ok()? {
        PlaybackAnswer::Open(answer) => match *answer {
            PlaybackOpenAnswer::OpenPlayback(PlaybackOpenOutcome::Opened(opening)) => Some(*opening),
            _ => None,
        },
        _ => None,
    }
}
