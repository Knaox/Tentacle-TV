//! Ce que le menu des pistes et de la qualité LIT de la séance, relevé avant le dessin : les survols empruntent
//! l'application pendant qu'on dessine.

use std::rc::Rc;

use gpui::{App, Context, SharedString};
use tentacle_client::{
    PlaybackWatchItem, PlaybackWatchTrack, QualityDrop, QualityPreset, SourceQuality, SourceResolution,
};
use tentacle_core::playback::quality::source_resolution_from_width;
use tentacle_gpui_kit::i18n;

use super::PlayerStage;
use crate::chrome::quality::{preset_label, resolution_label};
use crate::contract::PlayerState;
use crate::session::auto_quality::drop_text;
use crate::session::engine::describe_track;
use crate::session::{LocalTracks, WatchSession};

/// Les onglets du menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Choice {
    #[default]
    Audio,
    Subtitles,
    Quality,
}

/// La séance, vue du menu.
pub(super) struct Choices {
    pub watch: Option<Rc<PlaybackWatchItem>>,
    pub audio: Option<f64>,
    pub subtitle: Option<f64>,
    pub ladder: Vec<QualityPreset>,
    pub current: Option<f64>,
    pub auto: bool,
    pub source: Option<SourceQuality>,
    /// Le débit du fichier d'origine.
    pub source_bps: Option<f64>,
    pub converted: bool,
    pub drop: Option<QualityDrop>,
    /// Un titre gardé — sa version allégée, ou non : sa qualité se dit, elle ne se choisit pas.
    pub kept: Option<bool>,
    pub definition: Option<SourceResolution>,
}

/// La définition d'une image de cette largeur.
fn resolution_of(width: Option<u32>) -> Option<SourceResolution> {
    source_resolution_from_width(width.map(f64::from))
}

/// Ce que dit le rond de la qualité : le palier servi, sinon la définition du fichier.
pub(super) fn definition_of(session: &WatchSession, state: &PlayerState) -> Option<SharedString> {
    if session.local.is_none()
        && let Some(served) = session.shown_bitrate()
    {
        let preset = session.ladder.iter().find(|preset| preset.bitrate == Some(served))?;
        return Some(preset_label(preset.key).into());
    }
    let source = session.source.filter(|_| session.local.is_none());
    let resolution = source
        .and_then(|source| source.resolution)
        .or_else(|| resolution_of(state.video.as_ref().map(|video| video.width)));
    resolution.map(|resolution| resolution_label(resolution).into())
}

impl Choices {
    pub fn of(session: &WatchSession, cx: &App) -> Self {
        let watch = session.watch.as_ref().and_then(|watch| watch.as_ref().ok()).cloned();
        if let Some(tracks) = session.local_tracks(cx) {
            return Self::kept(watch, tracks);
        }
        let source_bps = watch.as_ref().and_then(|watch| {
            let sources = watch.item.get("MediaSources")?.as_array()?;
            let ours = |source: &&serde_json::Value| {
                source.get("Id").and_then(|id| id.as_str())
                    == session.version.as_deref().or(watch.media_source_id.as_deref())
            };
            sources.iter().find(ours).or(sources.first())?.get("Bitrate")?.as_f64()
        });
        Self {
            audio: session.audio,
            subtitle: session.subtitle,
            ladder: session.ladder.clone(),
            current: session.shown_bitrate(),
            auto: session.auto,
            source: session.source,
            source_bps: source_bps.filter(|bps| *bps > 0.0),
            converted: session.transcoded(),
            drop: session.drop,
            kept: None,
            definition: None,
            watch,
        }
    }

    /// Un titre gardé : les pistes de son fichier, et ce que l'appareil a gardé.
    fn kept(watch: Option<Rc<PlaybackWatchItem>>, tracks: LocalTracks) -> Self {
        let watch = watch.map(|watch| {
            Rc::new(PlaybackWatchItem {
                audio_tracks: tracks.audio,
                subtitle_tracks: tracks.subtitles,
                ..(*watch).clone()
            })
        });
        Self {
            watch,
            audio: tracks.audio_on,
            subtitle: tracks.subtitle_on,
            ladder: Vec::new(),
            current: None,
            auto: false,
            source: None,
            source_bps: None,
            converted: false,
            drop: None,
            kept: Some(tracks.light),
            definition: resolution_of(tracks.width),
        }
    }

    /// Les onglets que ce titre a.
    pub fn tabs(&self) -> Vec<Choice> {
        let tracks = |pick: fn(&PlaybackWatchItem) -> &Vec<PlaybackWatchTrack>| {
            self.watch.as_ref().is_some_and(|watch| !pick(watch).is_empty())
        };
        [
            (Choice::Audio, tracks(|watch| &watch.audio_tracks)),
            (Choice::Subtitles, tracks(|watch| &watch.subtitle_tracks)),
            (Choice::Quality, self.kept.is_some() || !self.ladder.is_empty()),
        ]
        .into_iter()
        .filter_map(|(tab, there)| there.then_some(tab))
        .collect()
    }

    pub fn preset(&self) -> Option<QualityPreset> {
        self.ladder
            .iter()
            .copied()
            .find(|preset| preset.bitrate == self.current)
    }
}

impl PlayerStage {
    /// Ce que le moteur sait dire de chaque piste, et de la baisse de qualité : demandé à l'ouverture du menu.
    pub(super) fn read_settings(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let session = playing.session.read(cx);
        let (client, drop) = (session.client(), session.drop);
        let watch = session.watch.as_ref().and_then(|watch| watch.as_ref().ok()).cloned();
        let labels: Vec<String> = watch
            .iter()
            .flat_map(|watch| watch.audio_tracks.iter().chain(&watch.subtitle_tracks))
            .filter_map(|track| track.label.clone())
            .filter(|label| !self.settings.tracks.contains_key(label))
            .collect();
        let locale = i18n::current_lang().code();
        cx.spawn(async move |stage, cx| {
            let mut told = Vec::new();
            for label in labels {
                if let Some(words) = describe_track(&client, &label).await {
                    told.push((label, (words.0.into(), words.1.map(SharedString::from))));
                }
            }
            let why = match drop {
                Some(drop) => drop_text(&client, drop, locale).await.map(|text| (drop, text)),
                None => None,
            };
            let _ = stage.update(cx, |stage, cx| {
                stage.settings.tracks.extend(told);
                stage.settings.drop = why;
                cx.notify();
            });
        })
        .detach();
    }
}
