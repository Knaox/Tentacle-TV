//! La bande-annonce sur sa carte. Dans une rangée, elle couvre la carte (ouverte, ou une vignette) sans
//! rien déplacer ; au-dessus d'une grille, elle part de sa carte et va à sa place.
use gpui::{AnyElement, App, ClickEvent, Context, IntoElement, Pixels, Size, Window, deferred, div, prelude::*, px};
use tentacle_client::PreviewPlacement;

use super::lines::info_line;
use super::metrics::MiniMetrics;
use super::mini::{MiniParts, mini_card};
use super::motion::{MiniPhase, VIDEO_FADE};
use super::port;
use crate::cards::open::geometry;
use crate::cards::open::gestures::{About, Dress, row};
use crate::cards::shared::{self, OverlaySurface, rating_identity};
use crate::cards::stars::hover_stars;
use crate::cards::tray::{Click, TrayAction};
use crate::cards::{TitleCard, card_title};
use crate::theme;

/// Où en est la mini-carte d'une carte, à cet instant.
#[derive(Clone, Copy, Debug)]
pub struct MiniState {
    pub phase: MiniPhase,
    /// La carte s'efface dessous (une fois la mini-carte opaque).
    pub concealed: bool,
}

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

impl TitleCard {
    /// La transition de la mini-carte ; `None` : elle n'existe pas (ni montrée, ni en sortie).
    pub(crate) fn mini_state(&self) -> Option<MiniState> {
        let drive = self.preview.as_ref()?;
        drive.placement.as_ref()?;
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

    /// La bande-annonce se joue-t-elle DANS la carte ? Dans une rangée : une affiche qui s'ouvre, une vignette.
    pub(crate) fn plays_in_place(&self, cx: &App) -> bool {
        self.in_rail && (self.landscape() || self.opens(cx))
    }

    /// La taille où la vidéo se joue : la carte ouverte, la vignette, ou l'aperçu posé sur une grille.
    pub(crate) fn scene_size(&self, cx: &App) -> (f32, f32) {
        let width = f32::from(self.width);
        if self.landscape() && self.in_rail {
            return (width, width * 9.0 / 16.0);
        }
        if self.opens(cx) {
            return (f32::from(self.open_width()), width * 1.5);
        }
        let page = self.page_area.size;
        geometry::floating_size((self.window_width, f32::from(page.height)), width)
    }

    /// « Ouvrir la carte » coupé, l'aperçu flotte sur sa rangée : la place qu'il lui demande de chaque côté de
    /// la carte (points). Rien quand la bande-annonce se joue dans la carte.
    pub fn room(&self, cx: &App) -> (f32, f32) {
        if !self.in_rail || self.plays_in_place(cx) {
            return (0.0, 0.0);
        }
        let placement = self.preview.as_ref().and_then(|drive| drive.placement.as_ref());
        let (Some(state), Some(anchor), Some(placement)) = (self.mini_state(), self.placed_anchor, placement) else {
            return (0.0, 0.0);
        };
        let left = f32::from(anchor.origin.x) - placement.left as f32;
        let right = (placement.left + placement.width) as f32 - f32::from(anchor.origin.x + anchor.size.width);
        (left.max(0.0) * state.phase.grow, right.max(0.0) * state.phase.grow)
    }

    fn mini_parts(
        &self,
        key: &str,
        m: &MiniMetrics,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> MiniParts {
        let entity = cx.entity();
        let drive = self.preview.as_ref();
        let episode = self.model.item.r#type == "Episode";
        let rateable =
            rating_identity(&self.model).is_some() && shared::feature_available(cx, "library.personalRating");
        let overlay = self
            .shared
            .read(cx)
            .overlay(OverlaySurface::Preview, self.resumes(), rateable)
            .cloned();
        let click = |action: TrayAction| -> Click {
            let entity = entity.clone();
            Box::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                entity.update(cx, |card, cx| card.act(action, window, cx));
            })
        };
        let id = format!("card.{key}");
        let name = card_title(&self.model);
        let device = self.shared.read(cx).device_state(&self.model.item.id);
        let in_place = self.plays_in_place(cx);
        let about = About {
            name: &name,
            episode,
            states: self.states,
            device,
        };
        let tray = match &overlay {
            Some(overlay) => row(
                (&format!("{id}.mini"), Dress::Video),
                (overlay, about),
                width - if overlay.rate { 140.0 } else { 40.0 },
                |action| match action {
                    TrayAction::Request | TrayAction::Dismiss => None,
                    _ => Some(click(action)),
                },
                window,
                cx,
            ),
            None => div(),
        };
        let stars = overlay
            .as_ref()
            .filter(|overlay| overlay.rate)
            .and_then(|_| rating_identity(&self.model))
            .map(|identity| {
                let value = self.shared.read(cx).rating_of(&identity);
                let (hover, pick) = self.star_acts(cx);
                let stars = hover_stars(
                    &format!("{id}.mini"),
                    crate::cards::frame::Scale(1.0),
                    18.0,
                    value,
                    self.star_hover,
                    hover,
                    pick,
                );
                stars.into_any_element()
            });
        let panel = drive.and_then(|drive| drive.panel.as_ref());
        let lines = panel
            .filter(|_| !in_place)
            .map(|panel| {
                let line = panel.first.as_ref().and_then(|line| info_line(m, line));
                line.into_iter().collect()
            })
            .unwrap_or_default();
        // La vidéo : montrée à sa première image, en fondu sur l'image fixe.
        let (video, video_fade) = match drive.and_then(|drive| drive.ticket.zip(drive.video_since)) {
            Some((ticket, since)) => {
                let t = (since.elapsed().as_secs_f32() / VIDEO_FADE.as_secs_f32()).clamp(0.0, 1.0);
                let element = port::port(cx).and_then(|port| port.element(ticket, cx));
                (element, (theme::ease_out())(t))
            }
            None => (None, 0.0),
        };
        let on_mute = {
            let entity = entity.clone();
            Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |card, cx| card.toggle_preview_sound(cx));
            })
        };
        let muted = drive.is_none_or(|drive| drive.muted);
        let volume = super::volume::VolumeParts {
            shown: if muted { 0.0 } else { super::sound::volume(cx) },
            open: self.sound_open.value(theme::ease_out()),
            on_volume: {
                let entity = entity.clone();
                std::rc::Rc::new(move |volume: f64, _: &mut Window, cx: &mut App| {
                    entity.update(cx, |card, cx| card.set_preview_volume(volume, cx));
                })
            },
            on_hover: {
                let entity = entity.clone();
                Box::new(move |hovered: &bool, _: &mut Window, cx: &mut App| {
                    let hovered = *hovered;
                    entity.update(cx, |card, cx| card.sound_hovered(hovered, cx));
                })
            },
        };
        MiniParts {
            backdrop_url: self.still_spec().map(|(url, _)| url),
            backdrop_size: self.still_spec().map(|(_, size)| size),
            video,
            video_fade,
            muted,
            on_mute,
            volume,
            tray,
            stars,
            name,
            lines,
        }
    }

    /// Une image de plus tant qu'une transition court.
    fn animate_mini(&self, window: &mut Window) {
        let fading = self
            .preview
            .as_ref()
            .and_then(|drive| drive.video_since)
            .is_some_and(|since| since.elapsed() < VIDEO_FADE);
        if self.mini.is_running() || fading || self.sound_open.is_running() {
            window.request_animation_frame();
        }
    }

    /// Repères de banc ; `….mini.video` : la première image est peinte.
    fn mini_probes(&self, video: bool) -> impl Iterator<Item = AnyElement> + use<> {
        let key = &self.model.key;
        let shown = video
            .then(|| crate::bench::probe(format!("card.{key}.mini.video")))
            .flatten();
        let card = crate::bench::probe(format!("card.{key}.mini"));
        card.map(IntoElement::into_any_element)
            .into_iter()
            .chain(shown.map(IntoElement::into_any_element))
    }

    /// Dans une rangée : la bande-annonce couvre la carte, à sa taille de l'instant.
    pub(crate) fn cover_layer(
        &mut self,
        state: MiniState,
        size: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        // Une affiche encore en train de s'ouvrir garde son volet : la vidéo attend qu'il y ait la place.
        let opened = if self.landscape() {
            1.0
        } else {
            self.open.value(theme::ease_out())
        };
        let ready = ((opened - 0.8) / 0.2).clamp(0.0, 1.0);
        let phase = MiniPhase {
            fade: state.phase.fade * ready,
            content: state.phase.content * ready,
            ..state.phase
        };
        if phase.fade <= 0.001 {
            return None;
        }
        let (width, height) = (f32::from(size.width), f32::from(size.height));
        let key = self.model.key.clone();
        let parts = self.mini_parts(&key, &MiniMetrics::of(width), width, window, cx);
        self.animate_mini(window);
        self.watch_window(window, cx);
        let probes = self.mini_probes(parts.video.is_some());
        let card = mini_card(&key, (width, height), phase, parts, false);
        let cover = div().absolute().top_0().left_0().w(size.width).h(size.height);
        Some(cover.children(probes).child(card).into_any_element())
    }

    /// Au-dessus d'une grille : peinte APRÈS le reste de la page, elle recouvre ses voisines ; `frame` : la
    /// taille de l'image de la carte, d'où elle part.
    pub(crate) fn mini_layer(
        &mut self,
        state: MiniState,
        frame: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let placement: PreviewPlacement = self.preview.as_ref()?.placement.clone()?;
        let anchor = self.placed_anchor?;
        let grow = state.phase.grow;
        let to_x = placement.left as f32 - f32::from(anchor.origin.x);
        let to_y = placement.top as f32 - f32::from(anchor.origin.y);
        let width = lerp(f32::from(frame.width), placement.width as f32, grow);
        let height = lerp(f32::from(frame.height), placement.height as f32, grow);
        let key = self.model.key.clone();
        let m = MiniMetrics::of(width);
        let parts = self.mini_parts(&key, &m, placement.width as f32, window, cx);
        self.animate_mini(window);
        self.watch_window(window, cx);
        let probes = self.mini_probes(parts.video.is_some());
        let card = mini_card(&key, (width, height), state.phase, parts, true);
        let surface = div().id(gpui::SharedString::from(format!("card-mini-{key}")));
        let surface = TitleCard::mini_pointer(surface, cx)
            .absolute()
            .left(px(lerp(0.0, to_x, grow)))
            .top(px(lerp(0.0, to_y, grow)))
            .children(probes)
            .cursor_pointer()
            // Elle prend le pointeur (les cartes qu'elle recouvre ne réagissent pas dessous), SAUF la
            // molette : elle la traverse jusqu'à la page, qui défile (D-13).
            .block_mouse_except_scroll()
            .on_click(cx.listener(|card, _: &ClickEvent, _, cx| card.open(cx)))
            // Un appui ailleurs, Échap : elle se ferme en douceur.
            .on_mouse_down_out(cx.listener(|card, _: &gpui::MouseDownEvent, _, cx| card.dismiss_preview(true, cx)))
            .child(card);
        Some(deferred(surface).with_priority(1).into_any_element())
    }
}
