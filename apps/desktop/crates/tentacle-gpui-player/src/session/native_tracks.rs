//! LES PISTES DU LECTEUR NATIF (mpv) vues par l'écran : il DEMANDE au moteur comment un choix
//! s'applique (`playback/tracks/native`), puis commande le lecteur — une piste du fichier se
//! change dans mpv, sans renégocier le flux ; un sous-titre texte se charge à part, au format
//! que mpv rend (ASS, SRT) ; une image s'incruste côté serveur quand le flux est transcodé.

use crate::contract::{ExternalSubtitle, PlayerState, PlayerTrack, PlayerTrackId, SubtitleChoice};
use tentacle_client::{
    AudioSwitch, Client, NativeOpenTracks, NativeTrack, PlaybackAnswer, PlaybackIntent, PlaybackTracksAnswer,
    PlaybackTracksIntent, PlaybackWatchItem, PlaybackWatchTrack as WatchTrack, SourceTrack, SubtitleSwitch,
};

fn source(tracks: &[WatchTrack]) -> Vec<SourceTrack> {
    tracks
        .iter()
        .map(|track| SourceTrack {
            index: track.index,
            lang: track.language.clone(),
            external: track.external,
            codec: track.codec.clone(),
        })
        .collect()
}

/// Les pistes INTERNES que le lecteur liste (un fichier chargé à part n'en est pas).
fn listed(tracks: &[PlayerTrack]) -> Vec<NativeTrack> {
    tracks
        .iter()
        .filter(|track| track.external_key.is_none())
        .map(|track| NativeTrack {
            id: track.id.0.clone(),
            lang: track.language.clone(),
        })
        .collect()
}

async fn ask(client: &Client, intent: PlaybackTracksIntent) -> Option<PlaybackTracksAnswer> {
    match client.ask(PlaybackIntent::Tracks(Box::new(intent))).await.ok()? {
        PlaybackAnswer::Tracks(answer) => Some(*answer),
        _ => None,
    }
}

/// Les sous-titres TEXTE du titre, comme fichiers à part au format natif. Le lecteur ne
/// charge que celui qu'on choisit (une image n'a pas d'adresse : elle se lit dans le fichier).
pub fn native_files(watch: &PlaybackWatchItem) -> Vec<ExternalSubtitle> {
    watch
        .subtitle_tracks
        .iter()
        .filter_map(|track| {
            Some(ExternalSubtitle {
                key: track.index.to_string(),
                url: track.native_url.clone()?,
                codec: track.codec.clone().unwrap_or_default(),
                language: track.language.clone(),
                label: track.label.clone().unwrap_or_default(),
                forced: track.forced,
            })
        })
        .collect()
}

/// Le sous-titre est une IMAGE (PGS, VOBSUB…) : il entre dans la négociation — Jellyfin le
/// laisse au lecteur en lecture directe, l'incruste s'il transcode.
pub fn image_subtitle(watch: &PlaybackWatchItem, index: Option<f64>) -> Option<f64> {
    let track = watch.subtitle_tracks.iter().find(|track| Some(track.index) == index)?;
    track.native_url.is_none().then_some(track.index)
}

/// Ce que le lecteur doit montrer pour une décision du moteur.
pub fn choice_of(switch: &SubtitleSwitch) -> Option<SubtitleChoice> {
    match switch {
        SubtitleSwitch::Off | SubtitleSwitch::BurnIn { .. } => Some(SubtitleChoice::Off),
        SubtitleSwitch::Native { id } => Some(SubtitleChoice::Embedded(PlayerTrackId(id.clone()))),
        SubtitleSwitch::External { index, .. } => Some(SubtitleChoice::External(index.to_string())),
        SubtitleSwitch::Wait => None,
    }
}

/// Les pistes posées à l'ouverture du fichier (par le rang : la liste du lecteur vient après).
pub async fn open_tracks(
    client: &Client,
    watch: &PlaybackWatchItem,
    direct_play: bool,
    audio_index: Option<f64>,
    subtitle_index: Option<f64>,
) -> Option<NativeOpenTracks> {
    let intent = PlaybackTracksIntent::NativeOpenTracks {
        direct_play,
        audio_index,
        subtitle_index,
        audio: source(&watch.audio_tracks),
        subtitles: source(&watch.subtitle_tracks),
    };
    match ask(client, intent).await? {
        PlaybackTracksAnswer::NativeOpenTracks(tracks) => Some(tracks),
        _ => None,
    }
}

/// Comment une piste audio choisie s'applique, d'après ce que le lecteur liste.
pub async fn audio_switch(
    client: &Client,
    watch: &PlaybackWatchItem,
    direct_play: bool,
    index: f64,
    state: &PlayerState,
) -> Option<AudioSwitch> {
    let intent = PlaybackTracksIntent::NativeAudioSwitch {
        direct_play,
        index,
        source: source(&watch.audio_tracks),
        native: listed(&state.audio_tracks),
    };
    match ask(client, intent).await? {
        PlaybackTracksAnswer::NativeAudioSwitch(switch) => Some(switch),
        _ => None,
    }
}

/// Comment un sous-titre choisi s'applique, d'après ce que le lecteur liste.
pub async fn subtitle_switch(
    client: &Client,
    watch: &PlaybackWatchItem,
    direct_play: bool,
    index: Option<f64>,
    state: &PlayerState,
) -> Option<SubtitleSwitch> {
    let intent = PlaybackTracksIntent::NativeSubtitleSwitch {
        direct_play,
        index,
        source: source(&watch.subtitle_tracks),
        native: listed(&state.subtitle_tracks),
        // mpv donne sa liste au chargement du fichier : une piste vidéo au moins, toujours.
        listed: state.started || !state.audio_tracks.is_empty() || !state.subtitle_tracks.is_empty(),
    };
    match ask(client, intent).await? {
        PlaybackTracksAnswer::NativeSubtitleSwitch(switch) => Some(switch),
        _ => None,
    }
}
