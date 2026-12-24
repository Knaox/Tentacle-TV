//! Ce que le menu des pistes et de la qualité LIT de la séance, relevé avant le dessin : les survols empruntent
//! l'application pendant qu'on dessine.

use std::rc::Rc;

use gpui::{Context, SharedString};
use tentacle_client::{PlaybackWatchItem, PlaybackWatchTrack, QualityDrop, QualityPreset, SourceQuality};
use tentacle_gpui_kit::i18n;

use super::PlayerStage;
use crate::session::WatchSession;
use crate::session::auto_quality::drop_text;
use crate::session::engine::describe_track;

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
}

impl Choices {
    pub fn of(session: &WatchSession) -> Self {
        let watch = session.watch.as_ref().and_then(|watch| watch.as_ref().ok()).cloned();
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
            watch,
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
            (Choice::Quality, !self.ladder.is_empty()),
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
