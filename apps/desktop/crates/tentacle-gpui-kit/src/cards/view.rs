//! Le DESSIN de la carte : le cadre, ses calques dans l'ordre de peinture du web, la légende.
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, IntoElement, Render, SharedString, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px, size,
};

use super::caption::{card_title, grid_caption, row_caption, search_caption};
use super::card::{CardCaption, CardShape, TitleCard};
use super::clip::CardClip;
use super::frame::{FrameSpec, Scale, card_frame};
use super::hover::hover_shell;
use super::markers::{RatingPlace, added_count_badge, progress_bar, rating_badge, status_markers};
use super::tray::{Click, TrayAction};
use crate::bench;
use crate::images::ImageBox;
use crate::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD};

/// `--card-reveal-scrim` : le dégradé du bas d'une vignette, sous le code et le titre de
/// l'épisode — `rgba(0,0,0,0) 0%, .38 34%, .88 100%`, en deux calques à deux arrêts.
fn reveal_scrim() -> [Div; 2] {
    let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
    [
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(gpui::relative(0.33))
            .h(gpui::relative(0.17))
            .bg(linear_gradient(180.0, stop(0.0, 0.0), stop(0.38, 1.0))),
        CardClip::new(theme::RADIUS_LG)
            .bottom(gpui::relative(0.33))
            .bg(linear_gradient(180.0, stop(0.38, 0.0), stop(0.88, 1.0))),
    ]
}

impl TitleCard {
    pub(super) fn click(entity: &gpui::Entity<Self>, action: TrayAction) -> Click {
        let entity = entity.clone();
        Box::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            entity.update(cx, |card, cx| card.act(action, window, cx));
        })
    }

    /// Le code et le titre de l'épisode, posés en bas à gauche d'une vignette (`CardEpisodeCaption`).
    fn episode_caption(&self, s: Scale, hover: f32) -> Option<Div> {
        if self.model.item.r#type != "Episode" {
            return None;
        }
        // La légende se resserre à gauche du plateau le temps du survol (`pr-28` → `pr-[11.5rem]`).
        let inset = 112.0 + (184.0 - 112.0) * hover;
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(s.px(14.0))
                .pl(s.px(12.0))
                .pr(s.px(inset))
                .text_color(theme::palette().on_media_primary)
                .children(self.model.episode_code.clone().map(|code| {
                    div()
                        .text_size(s.px(10.0))
                        .line_height(s.px(15.0))
                        .font_weight(WEIGHT_BOLD)
                        .child(code.to_uppercase())
                }))
                .child(
                    div()
                        .text_size(s.px(12.0))
                        .line_height(s.px(16.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .truncate()
                        .child(self.model.item.name.clone()),
                ),
        )
    }
}

impl Render for TitleCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let lift = self.lift.value(theme::ease_out());
        let reveal = self.reveal.value(theme::ease_out());
        if self.lift.is_running() || self.reveal.is_running() {
            window.request_animation_frame();
        }
        let s = Scale::of_hover(lift);
        let landscape = self.shape == CardShape::Landscape;
        let width = self.width;
        let height = if landscape { width * 9.0 / 16.0 } else { width * 1.5 };
        let rest = size(width, height);
        let key = self.model.key.clone();
        let watched = self.is_watched();
        let progress = self.model.progress_percent;
        let url = if landscape {
            self.model.banner_url.clone()
        } else {
            self.model.poster_url.clone()
        };

        let mut layers: Vec<AnyElement> = Vec::new();
        // Une vignette entamée montre l'image de sa REPRISE (`CardTrickplayImage` : la case de la
        // planche trickplay à la position où l'on s'est arrêté) ; sinon son image.
        let resume = self.model.resume_frame.as_ref().filter(|_| landscape);
        layers.push(
            super::frame::clip()
                .image(ImageBox::new(SharedString::from(format!("card-image-{key}")), url).display_size(rest))
                .into_any_element(),
        );
        // Posée PAR-DESSUS l'image du titre : une planche qui ne charge pas la laisse voir.
        layers.extend(resume.map(|frame| {
            let sheet = ImageBox::new(
                SharedString::from(format!("card-resume-{key}")),
                Some(frame.url.clone()),
            )
            // La case SEULE, découpée au décodage (I-7) : jamais la planche entière en mémoire.
            .tile(
                frame.columns as u32,
                frame.rows as u32,
                frame.col as u32,
                frame.row as u32,
            )
            .display_size(rest)
            .placeholder(crate::images::Placeholder::None)
            .rounded(theme::RADIUS_LG);
            // En absolu : dans le flux, elle se poserait SOUS l'image du titre, hors du cadre.
            div().absolute().inset_0().child(sheet).into_any_element()
        }));
        if landscape {
            layers.extend(reveal_scrim().map(IntoElement::into_any_element));
        } else {
            let grouped = i64::from(self.model.item.recently_added_count.unwrap_or(0));
            layers.extend(added_count_badge(s, grouped).map(IntoElement::into_any_element));
        }
        // Au survol les marqueurs cèdent la place : une information à la fois sur la carte visée.
        let at_rest = 1.0 - reveal;
        let place = match (landscape, !watched && progress >= 1.0) {
            (true, _) => RatingPlace::TopLeft,
            (false, true) => RatingPlace::AboveProgress,
            (false, false) => RatingPlace::BottomLeft,
        };
        let rating = rating_badge(format!("card-rating-{key}"), s, &self.model.markers, place, at_rest);
        layers.extend(rating.map(IntoElement::into_any_element));
        layers.extend(
            status_markers(s, &self.statuses(), self.model.markers.device, at_rest).map(IntoElement::into_any_element),
        );
        if landscape {
            layers.extend(self.episode_caption(s, lift).map(IntoElement::into_any_element));
        }
        // Le survol n'existe que pendant le survol (et le temps de son fondu de sortie).
        if (self.hovered || reveal > 0.001)
            && let Some(overlay) = self.overlay(cx)
        {
            let group = self.hover_group(s, &overlay, window, cx);
            layers.push(hover_shell(s, landscape, reveal, group).into_any_element());
            // Les puces qualité et langues, en haut à gauche, par-dessus le voile du survol.
            layers.extend(
                self.meta
                    .as_ref()
                    .map(|meta| super::meta_chips::meta_layer(s, meta, reveal).into_any_element()),
            );
        }
        if !watched {
            layers.extend(progress_bar(s, progress).map(IntoElement::into_any_element));
        }

        // La mini-carte d'aperçu, si elle existe : la carte s'efface dessous, sa légende aussi.
        self.viewport = size(crate::rail::page_width(window), window.viewport_size().height);
        if let Some(drive) = self.preview.as_mut() {
            drive.window = Some(window.window_handle());
        }
        // Les zones des commandes se relèvent à chaque dessin (`hover_group::control_zone`).
        self.controls.set([None; 2]);
        let mini = self.mini_state();
        let mini_layer = mini.and_then(|state| self.mini_layer(state, rest, window, cx));
        if mini_layer.is_none() {
            self.mini_gone(window, cx);
        }
        self.watch_hidden(cx);
        self.relocate_pointer(window, cx);
        let still = self.still_layer(window, cx);
        let concealed = mini.is_some_and(|state| state.concealed);
        let caption_opacity = mini.map_or(1.0, |state| 1.0 - state.phase.fade);
        let context_menu = self.context_menu_layer(cx);
        // Le cadre dit sa place dans la fenêtre : la mini-carte s'y ancre, et un titre peint à
        // l'écran se fait préparer par le serveur (`preview::warm`).
        let anchor = self.anchor.clone();
        let subject = super::preview::subject::of_card(&self.model);
        let probe = gpui::canvas(
            move |bounds, window, cx| {
                anchor.set(Some(bounds));
                if let Some(subject) = &subject {
                    super::preview::warm::seen(subject, bounds, window.viewport_size(), cx);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .w(width)
        .h(height);
        let frame = card_frame(
            FrameSpec {
                size: rest,
                hover: lift,
                opacity: if concealed { 0.0 } else { 1.0 },
            },
            layers,
        );
        // La légende : des mots côte à côte (une grille : « 2017 » « Film »), sinon une ligne.
        let caption: Vec<String> = if landscape {
            self.model.runtime_label.clone().into_iter().collect()
        } else {
            match self.caption {
                CardCaption::Row => row_caption(&self.model).into_iter().collect(),
                CardCaption::Grid => grid_caption(&self.model),
                CardCaption::Search => vec![search_caption(&self.model)],
            }
        };
        // `.card-caption` : `--text-tertiary` en sombre, `--text-secondary` en clair (contraste AA).
        let caption_ink = match theme::mode() {
            theme::ThemeMode::Dark => p.text_tertiary,
            theme::ThemeMode::Light => p.text_secondary,
        };
        div()
            .id(SharedString::from(format!("card-{key}")))
            .relative()
            .children(bench::probe(format!("card.{key}")))
            .w(width)
            .flex_none()
            .cursor_pointer()
            // Le survol tient malgré une touche (la référence ne le retire jamais au clavier).
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|card, hovered: &bool, window, cx| card.hover_changed(false, *hovered, window, cx)))
            .on_mouse_move(cx.listener(|card, event: &gpui::MouseMoveEvent, window, cx| {
                if super::pointer::hover_returns(event, card.card_hover || card.mini_hover, window, cx) {
                    card.hover_changed(false, true, window, cx);
                }
                card.pointer_moved(event.position, cx);
            }))
            .on_scroll(cx.listener(|card, event: &gpui::ScrollEvent, _, cx| card.wheel_turned(event.position, cx)))
            .on_click(cx.listener(|card, _: &ClickEvent, _, cx| card.open(cx)))
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(|card, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    card.open_context_menu(event.position, cx);
                }),
            )
            // La place de l'image (posée en absolu par-dessus), puis l'écart de la légende — en
            // REMBOURRAGE : une marge du premier enfant fusionnerait avec celle d'un parent bloc.
            .pt(height + px(10.0))
            .child(
                div()
                    .px(px(2.0))
                    .opacity(caption_opacity)
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .truncate()
                            .child(card_title(&self.model)),
                    )
                    .children((!caption.is_empty()).then(|| {
                        div()
                            .mt(px(2.0))
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .text_size(px(12.0))
                            .line_height(px(16.0))
                            .text_color(caption_ink)
                            .children(caption.into_iter().map(|text| div().truncate().child(text)))
                    })),
            )
            .child(probe)
            .child(frame)
            .children(still)
            .children(mini_layer)
            .children(context_menu)
    }
}
