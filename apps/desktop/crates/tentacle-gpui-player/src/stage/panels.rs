//! Les MENUS de la scène, branchés sur la séance du moteur : pistes audio, sous-titres et qualité
//! (`TrackSelector`), vitesse (`PlaybackRateControl`). Choisir une piste ou un palier passe par
//! `WatchSession` — c'est elle qui renégocie le flux quand il le faut.

use std::rc::Rc;
use std::time::Instant;

use gpui::{Context, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div, px};
use tentacle_client::{PlaybackWatchItem, PlaybackWatchTrack, QualityKey, QualityPreset, SourceQuality};
use tentacle_gpui_kit::{motion, t, theme};

use super::PlayerStage;
use crate::chrome::panel::{ChipTone, chip, close_button, faint, group, head, option, panel, scroll, section_label};
use crate::chrome::quality::{PLAYBACK_RATES, bitrate_chip, format_rate, preset_label, resolution_label};
use crate::chrome::{Panel, View};
use crate::session::WatchSession;

/// Le nom d'une piste et ce qui le précise (`trackLabel.ts`, par le moteur) ; sans nom : « Piste N ».
fn track_line(track: &PlaybackWatchTrack) -> (SharedString, Option<SharedString>) {
    match &track.line {
        Some(line) => (line.title.clone().into(), line.meta.clone().map(SharedString::from)),
        None => (t!("player:trackFallback", index = track.index).into(), None),
    }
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

    fn close_panel(&mut self, cx: &mut Context<Self>) {
        self.chrome.panel = None;
        cx.notify();
    }

    /// Les menus à l'écran : celui qui est ouvert sort de sa capsule en fondu (`PANEL_MOTION` :
    /// `duration.menuIn`, 180 ms) à chaque ouverture ; celui qu'on vient de quitter y retourne en
    /// `duration.menuOut` (120 ms), dessiné le temps de s'effacer.
    pub(super) fn panel_layers(
        &self,
        view: &View,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let now = Instant::now();
        let current = self.chrome.panel;
        let last = self.chrome.panel_shown.replace(current);
        if let Some(left) = last.filter(|left| Some(*left) != current) {
            self.chrome.panel_leaving.set(Some((left, now)));
        }
        let mut layers = Vec::new();
        if let Some((left, since)) = self
            .chrome
            .panel_leaving
            .get()
            .filter(|(left, _)| Some(*left) != current)
        {
            let t = now.saturating_duration_since(since).as_secs_f32() / theme::DURATION_MENU_OUT.as_secs_f32();
            if t < 1.0 {
                let fade = 1.0 - theme::ease_out_css()(t);
                layers.push(
                    div()
                        .absolute()
                        .inset_0()
                        .opacity(fade)
                        .child(self.panel_body(left, view, window, cx)),
                );
            } else {
                self.chrome.panel_leaving.set(None);
            }
        }
        if let Some(which) = current {
            let key = SharedString::from(format!("player-panel-in-{which:?}"));
            let body = div()
                .absolute()
                .inset_0()
                .child(self.panel_body(which, view, window, cx));
            layers.push(
                div()
                    .absolute()
                    .inset_0()
                    .child(motion::fade_in(key, body, theme::DURATION_MENU_IN)),
            );
        }
        layers.into_iter().map(IntoElement::into_any_element).collect()
    }

    fn panel_body(&self, which: Panel, view: &View, window: &mut Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        match which {
            Panel::Settings => self.settings_panel(view, window, cx).into_any_element(),
            Panel::Speed => self.speed_panel(view, window, cx).into_any_element(),
            Panel::Episodes => self.episodes_panel(view, window, cx).into_any_element(),
        }
    }

    /// « Audio, sous-titres et qualité » (320 px).
    fn settings_panel(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = close_button("settings-close").on_click(cx.listener(|stage, _, _, cx| stage.close_panel(cx)));
        let mut body = scroll("player-settings-scroll");
        let Some(playing) = &self.playing else {
            return panel(px(320.0), view.size.height);
        };
        // Ce que la séance sait, relevé d'abord : les survols des lignes (`motion::hover`)
        // empruntent l'application pendant qu'on les dessine.
        let session = Choices::of(playing.session.read(cx));
        let watch = session.watch.clone();
        if let Some(watch) = watch.as_ref().filter(|watch| !watch.audio_tracks.is_empty()) {
            let mut rows = group();
            for track in &watch.audio_tracks {
                let (label, meta) = track_line(track);
                let index = track.index;
                let active = session.audio == Some(index);
                rows = rows.child(
                    option(
                        window,
                        cx,
                        ("player-audio", index as usize),
                        active,
                        div().truncate().child(label),
                        meta,
                    )
                    .on_click(cx.listener(move |stage, _, _, cx| {
                        stage.with_session(cx, |session, cx| session.choose_audio(index, cx))
                    })),
                );
            }
            body = body.child(section_label(t!("player:audio"))).child(rows);
        }
        if let Some(watch) = watch.as_ref().filter(|watch| !watch.subtitle_tracks.is_empty()) {
            let off = div().truncate().child(t!("player:subtitlesDisabled"));
            let mut rows = group().child(
                option(window, cx, "player-subtitle-off", session.subtitle.is_none(), off, None).on_click(
                    cx.listener(|stage, _, _, cx| {
                        stage.with_session(cx, |session, cx| session.show_subtitle(None, cx))
                    }),
                ),
            );
            for track in &watch.subtitle_tracks {
                let (label, meta) = track_line(track);
                let index = track.index;
                let active = session.subtitle == Some(index);
                rows = rows.child(
                    option(
                        window,
                        cx,
                        ("player-subtitle", index as usize),
                        active,
                        div().truncate().child(label),
                        meta,
                    )
                    .on_click(cx.listener(move |stage, _, _, cx| {
                        stage.with_session(cx, |session, cx| session.show_subtitle(Some(index), cx));
                    })),
                );
            }
            body = body.child(section_label(t!("player:subtitles"))).child(rows);
        }
        if !session.ladder.is_empty() {
            let current = session.current;
            let mut rows = group();
            for (rank, preset) in session.ladder.iter().copied().enumerate() {
                let active = preset.bitrate == current;
                let line = quality_body(preset, active && session.auto, session.source);
                rows = rows.child(
                    option(window, cx, ("player-quality", rank), active, line, None).on_click(cx.listener(
                        move |stage, _, _, cx| stage.with_session(cx, |session, cx| session.choose_quality(preset, cx)),
                    )),
                );
            }
            body = body.child(section_label(t!("player:quality"))).child(rows);
        }
        panel(px(320.0), view.size.height)
            .child(head(t!("player:chrome.tracksTitle"), close))
            .child(body)
    }

    /// « Vitesse de lecture » (220 px) : onze paliers, le courant coché ; choisir referme le menu.
    fn speed_panel(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = close_button("speed-close").on_click(cx.listener(|stage, _, _, cx| stage.close_panel(cx)));
        let mut body = scroll("player-speed-scroll");
        for (rank, rate) in PLAYBACK_RATES.into_iter().enumerate() {
            let active = (rate - view.rate).abs() < 0.001;
            body = body.child(
                option(
                    window,
                    cx,
                    ("player-rate", rank),
                    active,
                    div().child(format_rate(rate)),
                    None,
                )
                .on_click(cx.listener(move |stage, _, _, cx| {
                    if let Some(playing) = &stage.playing {
                        playing.player.update(cx, |player, _| player.set_rate(rate));
                    }
                    stage.close_panel(cx);
                })),
            );
        }
        panel(px(220.0), view.size.height)
            .child(head(t!("player:speed"), close))
            .child(body)
    }
}

/// Le corps d'un palier : son nom, « Auto » s'il est retenu en automatique ; sur « Original »
/// la définition de la source et ses plages ; sinon son débit, en pastille à droite.
fn quality_body(preset: QualityPreset, auto: bool, source: Option<SourceQuality>) -> impl IntoElement {
    let original = preset.key == QualityKey::Original;
    let source = source.filter(|_| original);
    let mut body = div()
        .flex_1()
        .flex()
        .items_center()
        .gap(px(6.0))
        .overflow_hidden()
        .child(div().truncate().child(preset_label(preset.key)));
    if auto {
        body = body.child(chip(t!("player:qualityAutoBadge"), ChipTone::Accent));
    }
    if let Some(resolution) = source.and_then(|source| source.resolution) {
        body = body.child(faint(format!("— {}", resolution_label(resolution))));
    }
    if source.is_some_and(|source| source.is_dolby_vision) {
        body = body.child(chip("DV", ChipTone::Accent));
    }
    if source.is_some_and(|source| source.is_hdr) {
        body = body.child(chip("HDR", ChipTone::Warning));
    }
    if source.is_some_and(|source| source.is_dolby_atmos) {
        body = body.child(chip("Atmos", ChipTone::Warning));
    }
    if let Some(bps) = preset.bitrate.filter(|bps| !original && *bps > 0.0) {
        body = body
            .child(div().flex_1())
            .child(chip(bitrate_chip(bps), ChipTone::Plain));
    }
    body
}

/// Ce que le menu des pistes lit de la séance, relevé avant le dessin.
struct Choices {
    watch: Option<Rc<PlaybackWatchItem>>,
    audio: Option<f64>,
    subtitle: Option<f64>,
    ladder: Vec<QualityPreset>,
    current: Option<f64>,
    auto: bool,
    source: Option<SourceQuality>,
}

impl Choices {
    fn of(session: &WatchSession) -> Self {
        Self {
            watch: session.watch.as_ref().and_then(|watch| watch.as_ref().ok()).cloned(),
            audio: session.audio,
            subtitle: session.subtitle,
            ladder: session.ladder.clone(),
            current: session.shown_bitrate(),
            auto: session.auto,
            source: session.source,
        }
    }
}
