//! Les PANNEAUX de la scène, branchés sur la séance du moteur : pistes audio, sous-titres et qualité,
//! vitesse. Choisir une piste ou un palier passe par `WatchSession` — c'est elle qui renégocie le flux
//! quand il le faut.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, Context, Div, IntoElement, ParentElement, Pixels, SharedString, Stateful, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use tentacle_client::{PlaybackWatchItem, PlaybackWatchTrack, QualityKey, QualityPreset, SourceQuality};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::{motion, t, theme};

use super::PlayerStage;
use crate::chrome::panel::{mark, option, panel, scroll, section};
use crate::chrome::quality::{PLAYBACK_RATES, bitrate_chip, format_rate, preset_label, resolution_label};
use crate::chrome::tokens::{PANEL_WIDTH, fg_3};
use crate::chrome::{Panel, View};
use crate::session::WatchSession;

/// Les vitesses n'ont qu'un mot par ligne : un panneau plus étroit.
const SPEED_WIDTH: Pixels = px(220.0);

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

    /// Les panneaux à l'écran : celui qu'on ouvre paraît en fondu (180 ms) ; celui qu'on vient de quitter
    /// s'efface (120 ms), dessiné le temps de sortir.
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

    /// La largeur du panneau ouvert à droite, le nôtre ou la discussion du groupe : ce qui flotte au-dessus
    /// du pied se pose à côté.
    pub(super) fn side_width(&self, cx: &App) -> Option<Pixels> {
        match self.chrome.panel {
            Some(Panel::Settings) => Some(PANEL_WIDTH),
            Some(Panel::Speed) => Some(SPEED_WIDTH),
            Some(Panel::Episodes) => Some(crate::chrome::episodes::WIDTH),
            None => bar::is_open(BarAction::GroupChat, cx).then_some(PANEL_WIDTH),
        }
    }

    /// Les pistes, les sous-titres et la qualité : un panneau, trois sections.
    fn settings_panel(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = panel("player-settings", PANEL_WIDTH, view.size.height);
        let mut body = scroll("player-settings-scroll");
        let Some(playing) = &self.playing else {
            return frame;
        };
        // Ce que la séance sait, relevé d'abord : les survols des lignes (`motion::hover`)
        // empruntent l'application pendant qu'on les dessine.
        let session = Choices::of(playing.session.read(cx));
        let watch = session.watch.clone();
        if let Some(watch) = watch.as_ref().filter(|watch| !watch.audio_tracks.is_empty()) {
            let rows: Vec<_> = watch
                .audio_tracks
                .iter()
                .map(|track| {
                    let index = track.index;
                    let id = ("player-audio", index as usize);
                    self.track_row(track, id, session.audio == Some(index), window, cx)
                        .on_click(cx.listener(move |stage, _, _, cx| {
                            stage.with_session(cx, |session, cx| session.choose_audio(index, cx))
                        }))
                })
                .collect();
            body = body.child(section(t!("player:audio"), rows));
        }
        if let Some(watch) = watch.as_ref().filter(|watch| !watch.subtitle_tracks.is_empty()) {
            let off = div().truncate().child(t!("player:subtitlesDisabled"));
            let none = option(window, cx, "player-subtitle-off", session.subtitle.is_none(), off, None).on_click(
                cx.listener(|stage, _, _, cx| stage.with_session(cx, |session, cx| session.show_subtitle(None, cx))),
            );
            let mut rows = vec![none];
            for track in &watch.subtitle_tracks {
                let index = track.index;
                let id = ("player-subtitle", index as usize);
                let row = self.track_row(track, id, session.subtitle == Some(index), window, cx);
                rows.push(row.on_click(cx.listener(move |stage, _, _, cx| {
                    stage.with_session(cx, |session, cx| session.show_subtitle(Some(index), cx));
                })));
            }
            body = body.child(section(t!("player:subtitles"), rows));
        }
        if !session.ladder.is_empty() {
            let current = session.current;
            let rows: Vec<_> = session
                .ladder
                .iter()
                .copied()
                .enumerate()
                .map(|(rank, preset)| {
                    let active = preset.bitrate == current;
                    let line = quality_body(preset, active && session.auto, session.source);
                    option(window, cx, ("player-quality", rank), active, line, None).on_click(cx.listener(
                        move |stage, _, _, cx| stage.with_session(cx, |session, cx| session.choose_quality(preset, cx)),
                    ))
                })
                .collect();
            body = body.child(section(t!("player:quality"), rows));
        }
        frame.child(body)
    }

    /// Une piste : son nom, et ce qui la précise.
    fn track_row(
        &self,
        track: &PlaybackWatchTrack,
        id: (&'static str, usize),
        active: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (label, meta) = track_line(track);
        option(window, cx, id, active, div().truncate().child(label), meta)
    }

    /// Les onze vitesses, la courante cochée ; choisir referme le panneau.
    fn speed_panel(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: Vec<_> = PLAYBACK_RATES
            .into_iter()
            .enumerate()
            .map(|(rank, rate)| {
                let active = (rate - view.rate).abs() < 0.001;
                let label = div().child(format_rate(rate));
                option(window, cx, ("player-rate", rank), active, label, None).on_click(cx.listener(
                    move |stage, _, _, cx| {
                        if let Some(playing) = &stage.playing {
                            playing.player.update(cx, |player, _| player.set_rate(rate));
                        }
                        stage.close_panel(cx);
                    },
                ))
            })
            .collect();
        panel("player-speed", SPEED_WIDTH, view.size.height)
            .child(scroll("player-speed-scroll").child(section(t!("player:speed"), rows)))
    }
}

/// Le corps d'un palier : son nom, « Auto » s'il est retenu en automatique ; sur « Original »
/// la définition de la source et ses plages ; sinon son débit, à droite.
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
        body = body.child(mark(t!("player:qualityAutoBadge")));
    }
    if let Some(resolution) = source.and_then(|source| source.resolution) {
        body = body.child(mark(resolution_label(resolution)));
    }
    let ranges = [
        ("DV", source.is_some_and(|source| source.is_dolby_vision)),
        ("HDR", source.is_some_and(|source| source.is_hdr)),
        ("Atmos", source.is_some_and(|source| source.is_dolby_atmos)),
    ];
    body = body.children(ranges.into_iter().filter(|(_, has)| *has).map(|(name, _)| mark(name)));
    if let Some(bps) = preset.bitrate.filter(|bps| !original && *bps > 0.0) {
        body = body.child(div().flex_1()).child(
            div()
                .flex_none()
                .text_size(px(13.0))
                .text_color(fg_3())
                .child(bitrate_chip(bps)),
        );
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
