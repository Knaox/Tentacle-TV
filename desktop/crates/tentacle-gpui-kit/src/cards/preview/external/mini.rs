//! La VUE de la session d'une case, posée sur son image : l'ancre (la place de l'image dans la
//! fenêtre, et la préparation du titre à l'écran), l'image fixe qui se charge pendant que la vidéo
//! se prépare, et la MINI-CARTE — celle de la bibliothèque (`mini::mini_card`), à sa place de
//! l'instant (de la case à sa place finale), peinte après le reste de la page.
use gpui::{
    AnyElement, App, ClickEvent, Context, HoverListenerMode, IntoElement, MouseMoveEvent, Render, ScrollEvent,
    SharedString, Window, canvas, deferred, div, prelude::*, px, size,
};
use tentacle_client::PreviewPhase;

use super::super::drive::Msg;
use super::super::lines::{state_line, title_facts};
use super::super::metrics::MiniMetrics;
use super::super::mini::{MiniParts, mini_card};
use super::super::motion::{MiniPhase, VIDEO_FADE};
use super::super::view::MiniState;
use super::super::{gates, port, sound};
use super::session::PreviewSession;
use crate::images::{self, ImageBox, Placeholder};
use crate::theme;

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

impl PreviewSession {
    /// La case est cachée sous la mini-carte opaque (sa légende comprise), rendue à sa sortie.
    pub(super) fn concealed(&self) -> bool {
        self.mini_state().is_some_and(|state| state.concealed)
    }

    /// La transition de la mini-carte ; `None` : elle n'existe pas (ni montrée, ni en sortie).
    pub(super) fn mini_state(&self) -> Option<MiniState> {
        self.preview.as_ref()?.placement.as_ref()?;
        self.placed_anchor?;
        let entering = self.mini.target() >= 1.0;
        let progress = self.mini.value(|t| t);
        if !entering && progress <= 0.0 {
            return None;
        }
        let phase = MiniPhase::of(progress, entering, theme::ease_out());
        Some(MiniState {
            phase,
            concealed: entering && phase.fade >= 1.0,
        })
    }

    /// L'image fixe et sa taille de décodage (la scène vidéo à sa place).
    fn still_spec(&self) -> Option<(String, gpui::Size<gpui::Pixels>)> {
        let placement = self.preview.as_ref()?.placement.as_ref()?;
        let url = self.content.as_ref()?.still.clone()?;
        Some((url, size(px(placement.width as f32), px(placement.video_height as f32))))
    }

    /// Pendant que la vidéo se prépare : l'image fixe se charge (invisible) et, décodée, se dit à
    /// la machine (`StillReady`, une fois par cycle).
    fn still_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.preview.as_ref().is_some_and(|drive| drive.state.phase.video()) {
            return None;
        }
        let (url, display) = self.still_spec()?;
        let drive = self.preview.as_mut()?;
        let cycle = drive.state.cycle;
        if drive.state.phase == PreviewPhase::Buffering && drive.still_sent != Some(cycle) {
            if images::decoded(&url, display, false, window, cx) == Some(true) {
                drive.still_sent = Some(cycle);
                drive.send(Msg::Still);
            } else {
                window.request_animation_frame();
            }
        }
        if self.mini_state().is_some() {
            return None;
        }
        // `0.001` et non 0 : une opacité nulle ne peint rien, l'image ne serait pas demandée.
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(display.width)
                .h(display.height)
                .opacity(0.001)
                .child(
                    ImageBox::new(SharedString::from(format!("mini-backdrop-{}", self.key)), Some(url))
                        .display_size(display)
                        .placeholder(Placeholder::None)
                        .eager(),
                )
                .into_any_element(),
        )
    }

    fn mini_parts(&mut self, m: &MiniMetrics, window: &mut Window, cx: &mut Context<Self>) -> MiniParts {
        let entity = cx.entity();
        let id = format!("card.{}", self.key);
        let (name, still, lines, tray, stars) = match self.content.as_ref() {
            Some(content) => {
                let mut lines = vec![title_facts(
                    m,
                    content.year.as_deref(),
                    content.with_kind.then(|| self.title.is_series()),
                    content.vote,
                )];
                lines.extend(content.detail.as_deref().map(|detail| state_line(m, detail)));
                let tray = super::tray::tray(&id, m, &content.buttons, content.on_open.clone(), window, cx);
                let stars = content.stars.clone();
                (content.name.clone(), content.still.clone(), lines, tray, stars)
            }
            None => (String::new(), None, Vec::new(), div(), None),
        };
        let stars = stars.map(|stars| stars(window, cx));
        let drive = self.preview.as_ref();
        // La vidéo : montrée à sa première image, en fondu sur l'image fixe.
        let (video, video_fade) = match drive.and_then(|drive| drive.ticket.zip(drive.video_since)) {
            Some((ticket, since)) => {
                let t = (since.elapsed().as_secs_f32() / VIDEO_FADE.as_secs_f32()).clamp(0.0, 1.0);
                let element = port::port(cx).and_then(|port| port.element(ticket, cx));
                (element, (theme::ease_out())(t))
            }
            None => (None, 0.0),
        };
        let muted = drive.is_none_or(|drive| drive.muted);
        let volume = super::super::volume::VolumeParts {
            shown: if muted { 0.0 } else { sound::volume(cx) },
            open: self.sound_open.value(theme::ease_out()),
            on_volume: {
                let entity = entity.clone();
                std::rc::Rc::new(move |volume: f64, _: &mut Window, cx: &mut App| {
                    entity.update(cx, |session, cx| session.set_preview_volume(volume, cx));
                })
            },
            on_hover: {
                let entity = entity.clone();
                Box::new(move |hovered: &bool, _: &mut Window, cx: &mut App| {
                    let hovered = *hovered;
                    entity.update(cx, |session, cx| session.sound_hovered(hovered, cx));
                })
            },
        };
        MiniParts {
            backdrop_url: still,
            backdrop_size: self.still_spec().map(|(_, size)| size),
            video,
            video_fade,
            muted,
            on_mute: Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |session, cx| session.toggle_preview_sound(cx));
            }),
            volume,
            tray,
            stars,
            logo_url: None,
            name,
            lines,
        }
    }

    /// La mini-carte, peinte APRÈS le reste de la page (elle recouvre ses voisines et déborde).
    fn mini_layer(&mut self, state: MiniState, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let placement = self.preview.as_ref()?.placement.clone()?;
        let anchor = self.placed_anchor?;
        let grow = state.phase.grow;
        let to_x = placement.left as f32 - f32::from(anchor.origin.x);
        let to_y = placement.top as f32 - f32::from(anchor.origin.y);
        let width = lerp(f32::from(self.frame.width), placement.width as f32, grow);
        let height = lerp(f32::from(self.frame.height), placement.height as f32, grow);
        let stage = width * (placement.video_height / placement.width) as f32;
        let m = MiniMetrics::of(width);
        let parts = self.mini_parts(&m, window, cx);
        let fading = self
            .preview
            .as_ref()
            .and_then(|drive| drive.video_since)
            .is_some_and(|since| since.elapsed() < VIDEO_FADE);
        if self.mini.is_running() || fading || self.sound_open.is_running() {
            window.request_animation_frame();
        }
        let key = self.key.clone();
        let video_probe = parts
            .video
            .is_some()
            .then(|| crate::bench::probe(format!("card.{key}.mini.video")))
            .flatten();
        self.watch_window(window, cx);
        let card = mini_card(&key, width, height, stage, state.phase, parts);
        let open = self.content.as_ref().and_then(|content| content.on_open.clone());
        let surface = div()
            .id(SharedString::from(format!("card-mini-{key}")))
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|session, hovered: &bool, window, cx| {
                session.hover_changed(true, *hovered, window, cx);
            }))
            .on_mouse_move(cx.listener(|_, event: &MouseMoveEvent, _, cx| {
                let position = event.position;
                gates::gates(cx).update(cx, |gates, cx| gates.pointer_moved(position, cx));
            }))
            .on_scroll(cx.listener(|session, event: &ScrollEvent, _, cx| session.wheel_turned(event.position, cx)))
            .absolute()
            .left(px(lerp(0.0, to_x, grow)))
            .top(px(lerp(0.0, to_y, grow)))
            .children(crate::bench::probe(format!("card.{key}.mini")))
            .children(video_probe)
            .cursor_pointer()
            // Elle prend le pointeur, SAUF la molette : elle traverse jusqu'à la page, qui défile.
            .block_mouse_except_scroll()
            .on_click(move |_: &ClickEvent, window, cx| {
                if let Some(open) = &open {
                    open(window, cx);
                }
            })
            // Un appui ailleurs : elle se ferme en douceur.
            .on_mouse_down_out(cx.listener(|session, _: &gpui::MouseDownEvent, _, cx| {
                session.dismiss_preview(true, cx);
            }))
            .child(card);
        Some(deferred(surface).with_priority(1).into_any_element())
    }
}

impl Render for PreviewSession {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.viewport = size(crate::rail::page_width(window), window.viewport_size().height);
        if let Some(drive) = self.preview.as_mut() {
            drive.window = Some(window.window_handle());
        }
        let mini = self.mini_state();
        // Ouverte, la case le dit à sa rangée (ses voisines s'écartent : `rail.rs`).
        let me = cx.entity();
        self.tell_rail(mini.is_some(), &me, cx);
        let mini_layer = mini.and_then(|state| self.mini_layer(state, window, cx));
        if mini_layer.is_none() {
            self.mini_gone(window, cx);
        }
        self.watch_hidden(cx);
        // La page a pu défiler sous le pointeur : sa place se relit (après ce rendu).
        if self.hovered {
            let position = window.mouse_position();
            let session = cx.entity();
            cx.defer(move |cx| session.update(cx, |session, cx| session.relocate(position, cx)));
        }
        let still = self.still_layer(window, cx);
        // L'ancre : la place de l'image ; un titre peint à l'écran se fait préparer (`warm`).
        let anchor = self.anchor.clone();
        let subject = self.title.key();
        let probe = canvas(
            move |bounds, window, cx| {
                anchor.set(Some(bounds));
                super::super::warm::seen(&subject, bounds, window.viewport_size(), cx);
            },
            |_, _, _, _| {},
        )
        .size_full();
        div()
            .relative()
            .size_full()
            .child(probe)
            .children(still)
            .children(mini_layer)
    }
}
