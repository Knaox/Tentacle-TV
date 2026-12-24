//! LE MENU DES PISTES ET DE LA QUALITÉ dans la scène, branché sur la séance du moteur. Choisir une piste ou un palier
//! passe par `WatchSession` : c'est elle qui renégocie le flux quand il le faut. Son dessin : `chrome/choice`.

use std::collections::HashMap;
use std::time::Instant;

use gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Stateful, StatefulInteractiveElement, Window,
};
use tentacle_client::{PlaybackWatchTrack, QualityDrop, QualityDropText, QualityKey};
use tentacle_gpui_kit::motion::spring::{Clock, Spring, Sprung};
use tentacle_gpui_kit::{Icon, device, i18n, t};

use super::PlayerStage;
use super::settings_kept::{kept_label, kept_rows};
use super::settings_read::{Choice, Choices};
use crate::chrome::choice::{Tab, WIDTH, Words, body, choice, group, state, tab, tabs};
use crate::chrome::panel::panel;
use crate::chrome::quality::{hourly, preset_label, promise, source_marks};
use crate::chrome::{Panel, View};
use crate::session::WatchSession;

/// L'onglet choisi glisse jusqu'à sa place.
const GLIDE: Spring = Spring::new(0.3, 1.0);

/// Ce que le menu retient d'une ouverture à l'autre.
#[derive(Default)]
pub(super) struct Settings {
    /// L'onglet choisi ; un titre qui ne l'a pas montre son premier.
    tab: Choice,
    place: Option<(Sprung, Clock)>,
    /// Le nom et la précision de chaque piste, dits par le moteur, par libellé.
    pub tracks: HashMap<String, (SharedString, Option<SharedString>)>,
    /// Pourquoi la qualité a baissé.
    pub drop: Option<(QualityDrop, QualityDropText)>,
}

impl PlayerStage {
    /// Un choix remis à la séance du moteur (piste, sous-titre, palier).
    fn with_session(
        &mut self,
        cx: &mut Context<Self>,
        choose: impl FnOnce(&mut WatchSession, &mut Context<WatchSession>),
    ) {
        if let Some(playing) = &self.playing {
            playing.session.update(cx, choose);
        }
    }

    /// Le menu est-il ouvert sur la qualité ?
    pub(super) fn shows_quality(&self) -> bool {
        self.chrome.panel == Some(Panel::Settings) && self.settings.tab == Choice::Quality
    }

    /// Deux ronds, un seul menu : chacun l'ouvre à son onglet, y passe s'il est déjà ouvert, et le referme s'il y est.
    pub(super) fn toggle_settings(&mut self, quality: bool, window: &mut Window, cx: &mut Context<Self>) {
        let open = self.chrome.panel == Some(Panel::Settings);
        if !open || self.shows_quality() == quality {
            self.toggle_panel(Panel::Settings, window, cx);
        }
        if self.chrome.panel == Some(Panel::Settings) {
            if quality {
                self.settings.tab = Choice::Quality;
            } else if self.settings.tab == Choice::Quality {
                self.settings.tab = Choice::default();
            }
            self.read_settings(cx);
        }
        cx.notify();
    }

    /// Le nom d'une piste et ce qui le précise ; sans nom : « Piste N ».
    fn track_words(&self, track: &PlaybackWatchTrack) -> (SharedString, Option<SharedString>) {
        let told = track.label.as_ref().and_then(|label| self.settings.tracks.get(label));
        match (told, &track.line) {
            (Some(words), _) => words.clone(),
            (None, Some(line)) => (line.title.clone().into(), line.meta.clone().map(SharedString::from)),
            (None, None) => (t!("player:trackFallback", index = track.index).into(), None),
        }
    }

    /// Les pistes, les sous-titres et la qualité, chacun à son onglet.
    pub(super) fn settings_panel(
        &mut self,
        view: &View,
        level: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let frame = panel("player-settings", WIDTH, view.size.height, level);
        let Some(playing) = &self.playing else {
            return frame.into_any_element();
        };
        let choices = Choices::of(playing.session.read(cx), cx);
        let all = choices.tabs();
        let Some(open) = all
            .iter()
            .copied()
            .find(|tab| *tab == self.settings.tab)
            .or(all.first().copied())
        else {
            return frame.into_any_element();
        };
        let rank = all.iter().position(|tab| *tab == open).unwrap_or(0);
        let place = self.settings_place(rank as f32, window);
        let heads: Vec<_> = all
            .iter()
            .map(|which| {
                let which = *which;
                let words = self.tab_words(which, &choices);
                tab(words, all.len(), which == open, window, cx).on_click(cx.listener(move |stage, _, _, cx| {
                    stage.settings.tab = which;
                    cx.notify();
                }))
            })
            .collect();
        let rows = match open {
            Choice::Audio => body("player-settings-audio").children(self.audio_rows(&choices, window, cx)),
            Choice::Subtitles => body("player-settings-subtitles").children(self.subtitle_rows(&choices, window, cx)),
            Choice::Quality => body("player-settings-quality").children(self.quality_rows(&choices, window, cx)),
        };
        frame
            .child(tabs(all.len(), place, heads))
            .child(rows)
            .into_any_element()
    }

    /// Où en est le fond de l'onglet choisi, d'un rang à l'autre.
    fn settings_place(&mut self, rank: f32, window: &mut Window) -> f32 {
        let (place, clock) = self
            .settings
            .place
            .get_or_insert_with(|| (Sprung::at(rank), Clock::new()));
        place.target = rank;
        let dt = clock.tick(Instant::now());
        if device::reduced_motion() || place.rests(0.002) {
            place.land();
        } else {
            place.step(GLIDE, dt);
            window.request_animation_frame();
        }
        place.value
    }

    /// Le menu se ferme : l'onglet se posera tout de suite à sa prochaine ouverture.
    pub(super) fn rest_settings(&mut self) {
        self.settings.place = None;
    }

    fn tab_words(&self, which: Choice, choices: &Choices) -> Tab {
        let name = |tracks: &[PlaybackWatchTrack], index: Option<f64>| {
            let track = tracks.iter().find(|track| Some(track.index) == index)?;
            Some(self.track_words(track).0)
        };
        let none = || SharedString::from(t!("player:chrome.choices.off"));
        let watch = choices.watch.as_deref();
        match which {
            Choice::Audio => Tab {
                id: "audio",
                label: t!("player:panels.audio").into(),
                value: (watch.and_then(|watch| name(&watch.audio_tracks, choices.audio))).unwrap_or_else(none),
            },
            Choice::Subtitles => Tab {
                id: "subtitles",
                label: t!("player:panels.subtitles").into(),
                value: (watch.and_then(|watch| name(&watch.subtitle_tracks, choices.subtitle))).unwrap_or_else(none),
            },
            Choice::Quality => Tab {
                id: "quality",
                label: t!("player:panels.quality").into(),
                value: match choices.kept {
                    Some(kept) => kept_label(kept).into(),
                    None => choices
                        .preset()
                        .map_or_else(none, |preset| preset_label(preset.key).into()),
                },
            },
        }
    }

    fn track_row(
        &self,
        track: &PlaybackWatchTrack,
        id: (&'static str, usize),
        active: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        let (title, detail) = self.track_words(track);
        let words = Words {
            title,
            detail,
            ..Words::default()
        };
        choice(id, active, words, window, cx)
    }

    fn audio_rows(&self, choices: &Choices, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let tracks = choices.watch.iter().flat_map(|watch| &watch.audio_tracks);
        tracks
            .map(|track| {
                let index = track.index;
                let id = ("player-audio", index as usize);
                self.track_row(track, id, choices.audio == Some(index), window, cx)
                    .on_click(cx.listener(move |stage, _, _, cx| {
                        stage.with_session(cx, |session, cx| session.choose_audio(index, cx))
                    }))
                    .into_any_element()
            })
            .collect()
    }

    fn subtitle_rows(&self, choices: &Choices, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let none = Words {
            title: t!("player:chrome.choices.off").into(),
            ..Words::default()
        };
        let none = choice("player-subtitle-off", choices.subtitle.is_none(), none, window, cx).on_click(
            cx.listener(|stage, _, _, cx| stage.with_session(cx, |session, cx| session.show_subtitle(None, cx))),
        );
        let mut rows = vec![none.into_any_element()];
        for track in choices.watch.iter().flat_map(|watch| &watch.subtitle_tracks) {
            let index = track.index;
            let id = ("player-subtitle", index as usize);
            let row = self.track_row(track, id, choices.subtitle == Some(index), window, cx);
            let row = row.on_click(cx.listener(move |stage, _, _, cx| {
                stage.with_session(cx, |session, cx| session.show_subtitle(Some(index), cx));
            }));
            rows.push(row.into_any_element());
        }
        rows
    }

    /// Ce qu'il faut savoir du flux, s'il y a lieu ; le fichier d'origine ; puis ce que le serveur sait en faire de plus léger.
    fn quality_rows(&self, choices: &Choices, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if let Some(kept) = choices.kept {
            return kept_rows(kept, choices.definition, window, cx);
        }
        let mut rows: Vec<AnyElement> = self
            .quality_now(choices)
            .map(IntoElement::into_any_element)
            .into_iter()
            .collect();
        let mut lighter = false;
        for (rank, preset) in choices.ladder.iter().copied().enumerate() {
            let original = preset.key == QualityKey::Original;
            if !original && !lighter {
                lighter = true;
                let detail = t!("player:chrome.choices.lighterDetail");
                rows.push(group(t!("player:chrome.choices.lighter"), detail).into_any_element());
            }
            let active = preset.bitrate == choices.current;
            let bps = if original { choices.source_bps } else { preset.bitrate };
            let detail = if active && choices.auto && !original {
                t!("player:chrome.choices.auto")
            } else {
                promise(preset.key)
            };
            let words = Words {
                title: preset_label(preset.key).into(),
                detail: Some(detail.into()),
                marks: choices
                    .source
                    .filter(|_| original)
                    .map(source_marks)
                    .unwrap_or_default(),
                side: bps.filter(|bps| *bps > 0.0).map(|bps| hourly(bps).into()),
            };
            let row = choice(("player-quality", rank), active, words, window, cx).on_click(cx.listener(
                move |stage, _, _, cx| stage.with_session(cx, |session, cx| session.choose_quality(preset, cx)),
            ));
            rows.push(row.into_any_element());
        }
        rows
    }

    /// Le serveur convertit l'image SANS qu'on l'ait demandé : on le dit, et pourquoi quand le moteur le sait.
    fn quality_now(&self, choices: &Choices) -> Option<gpui::Div> {
        let why = self
            .settings
            .drop
            .as_ref()
            .filter(|(drop, _)| Some(*drop) == choices.drop);
        let why = why.map(|(_, text)| {
            let values: Vec<(&str, String)> = (text.values.iter())
                .map(|(key, value)| (key, value.to_owned()))
                .collect();
            i18n::tr_with(&text.key.replacen("qualityDrop.", "qualityDropMenu.", 1), &values)
        });
        let unasked = choices.current.is_none() || why.is_some();
        (choices.converted && unasked).then(|| {
            let detail = why.unwrap_or_else(|| t!("player:chrome.choices.nowConvertedDetail"));
            state(Icon::Gauge, t!("player:chrome.choices.nowConverted"), detail)
        })
    }
}
