//! La mini-carte POSÉE sur sa carte : sa place à cet instant (de sa carte à sa place finale),
//! ce qu'elle porte (vidéo, plateau, étoiles, lignes), et ce que la carte lui cède (elle
//! s'efface dessous, sa légende aussi).
use gpui::{AnyElement, App, ClickEvent, Context, IntoElement, Pixels, Size, Window, deferred, div, prelude::*, px};
use tentacle_client::PreviewPlacement;

use super::lines::info_line;
use super::metrics::MiniMetrics;
use super::mini::{MiniParts, mini_card};
use super::motion::{MiniPhase, VIDEO_FADE};
use super::panel::preview_tray;
use super::port;
use crate::cards::shared::{self, OverlaySurface, rating_identity};
use crate::cards::stars::{HoverHalf, Pick, hover_stars};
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

    /// La place que la mini-carte demande à sa rangée, de chaque côté de la carte (points).
    pub fn room(&self) -> (f32, f32) {
        let (Some(state), Some(anchor), Some(drive)) = (self.mini_state(), self.placed_anchor, self.preview.as_ref())
        else {
            return (0.0, 0.0);
        };
        let Some(placement) = &drive.placement else {
            return (0.0, 0.0);
        };
        if !self.in_rail {
            return (0.0, 0.0);
        }
        let left = f32::from(anchor.origin.x) - placement.left as f32;
        let right = (placement.left + placement.width) as f32 - f32::from(anchor.origin.x + anchor.size.width);
        (left.max(0.0) * state.phase.grow, right.max(0.0) * state.phase.grow)
    }

    fn mini_parts(&self, key: &str, m: &MiniMetrics, window: &mut Window, cx: &mut Context<Self>) -> MiniParts {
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
        let tray = match &overlay {
            Some(overlay) => preview_tray(
                &id,
                m,
                overlay,
                (&name, episode, self.states, device),
                |action| match action {
                    TrayAction::Play | TrayAction::Toggle(_) | TrayAction::Offline | TrayAction::Details => {
                        Some(click(action))
                    }
                    _ => None,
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
                let hover = |score: u8| -> HoverHalf {
                    let entity = entity.clone();
                    Box::new(move |hovered: &bool, _: &mut Window, cx: &mut App| {
                        let hovered = *hovered;
                        entity.update(cx, |card, cx| {
                            if hovered || card.star_hover == Some(score) {
                                card.star_hover = hovered.then_some(score);
                                cx.notify();
                            }
                        });
                    })
                };
                let pick = |score: u8| -> Pick {
                    let entity = entity.clone();
                    Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                        entity.update(cx, |card, cx| card.rate(score, cx));
                    })
                };
                let stars = hover_stars(
                    &format!("{id}.mini"),
                    crate::cards::frame::Scale(1.0),
                    m.star,
                    value,
                    self.star_hover,
                    hover,
                    pick,
                );
                stars.into_any_element()
            });
        let panel = drive.and_then(|drive| drive.panel.as_ref());
        let lines = panel
            .map(|panel| {
                [panel.first.as_ref(), panel.last.as_ref()]
                    .into_iter()
                    .flatten()
                    .filter_map(|line| info_line(m, line))
                    .collect()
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
        let mute = {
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
            on_mute: mute,
            volume,
            tray,
            stars,
            logo_url: panel.and_then(|panel| panel.logo_url.clone()),
            name,
            lines,
        }
    }

    /// Le groupe du son est survolé : la réglette se déplie (150 / 180 ms), ou se replie.
    fn sound_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.sound_hover != hovered {
            self.sound_hover = hovered;
            let target = if hovered { 1.0 } else { 0.0 };
            self.sound_open
                .go(target, std::time::Duration::from_millis(180), theme::ease_out());
            cx.notify();
        }
    }

    /// La réglette : le volume, retenu sur l'appareil ; zéro coupe le son, plus de zéro le rend.
    fn set_preview_volume(&mut self, volume: f64, cx: &mut Context<Self>) {
        if std::env::var_os("TENTACLE_MUTE").is_some() {
            return;
        }
        super::sound::set_volume(volume, cx);
        let muted = volume <= 0.0;
        super::sound::set_muted(muted, cx);
        if let Some(drive) = self.preview.as_mut() {
            drive.muted = muted;
            if let (Some(ticket), Some(port)) = (drive.ticket, port::port(cx)) {
                port.set_volume(ticket, volume, cx);
                port.set_muted(ticket, muted, cx);
            }
        }
        cx.notify();
    }

    /// Le bouton du son de la mini-carte.
    fn toggle_preview_sound(&mut self, cx: &mut Context<Self>) {
        let Some(drive) = self.preview.as_mut() else {
            return;
        };
        // Un banc reste muet quoi qu'il arrive.
        if std::env::var_os("TENTACLE_MUTE").is_some() {
            return;
        }
        drive.muted = !drive.muted;
        // Retenu sur l'appareil pour les aperçus suivants (la référence).
        super::sound::set_muted(drive.muted, cx);
        if let (Some(ticket), Some(port)) = (drive.ticket, port::port(cx)) {
            port.set_muted(ticket, drive.muted, cx);
        }
        cx.notify();
    }

    /// La mini-carte, peinte APRÈS le reste de la page (elle recouvre ses voisines et déborde de
    /// sa rangée) ; `frame` : la taille de l'image de la carte.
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
        let stage = width * (placement.video_height / placement.width) as f32;
        let key = self.model.key.clone();
        let m = MiniMetrics::of(width);
        let parts = self.mini_parts(&key, &m, window, cx);
        // Tant qu'une transition court (la mini-carte, le fondu de la vidéo) : une image de plus.
        let fading = self
            .preview
            .as_ref()
            .and_then(|drive| drive.video_since)
            .is_some_and(|since| since.elapsed() < VIDEO_FADE);
        if self.mini.is_running() || fading || self.sound_open.is_running() {
            window.request_animation_frame();
        }
        // Le banc voit la vidéo montrée (sa première image peinte) : `card.<clé>.mini.video`.
        let video_probe = parts
            .video
            .is_some()
            .then(|| crate::bench::probe(format!("card.{key}.mini.video")))
            .flatten();
        self.watch_window(window, cx);
        let card = mini_card(&key, width, height, stage, state.phase, parts);
        let surface = div().id(gpui::SharedString::from(format!("card-mini-{key}")));
        let surface = TitleCard::mini_pointer(surface, cx)
            .absolute()
            .left(px(lerp(0.0, to_x, grow)))
            .top(px(lerp(0.0, to_y, grow)))
            .children(crate::bench::probe(format!("card.{key}.mini")))
            .children(video_probe)
            .cursor_pointer()
            // Elle prend le pointeur (les cartes qu'elle recouvre ne réagissent pas dessous), SAUF la
            // molette : elle traverse la mini-carte jusqu'à la page, qui défile (D-13, comme la
            // référence où la mini-carte vit dans le document).
            .block_mouse_except_scroll()
            .on_click(cx.listener(|card, _: &ClickEvent, _, cx| card.open(cx)))
            // Un appui ailleurs, Échap : elle se ferme en douceur (`usePreviewListeners`).
            .on_mouse_down_out(cx.listener(|card, _: &gpui::MouseDownEvent, _, cx| card.dismiss_preview(true, cx)))
            .child(card);
        Some(deferred(surface).with_priority(1).into_any_element())
    }
}
