//! Une CASE de grille — `PosterCard` de la page de demandes (CEF) : son image dans un cadre à sa forme (`ring-1`
//! du bord subtil), et POSÉS SUR l'image (blanc et noir constants : c'est l'image qui commande le
//! contraste) ses pastilles, sa note, son bandeau d'état ; dessous sa légende — titre, sous-titre,
//! lignes, logos, progression. Au survol l'image grandit DANS son cadre et le PLATEAU de ses gestes
//! se MONTE (`card_motion`, `tray`) ; rien au centre de l'image — le clic de la case fait son `open`.
//!
//! Chaque calque collé à un bord passe par la découpe du kit (`CardClip`) : GPUI ne rogne qu'en
//! rectangle, un calque sans les coins de la carte y redevenait carré (G-1).
use gpui::{AnyElement, BoxShadow, Context, Rgba, div, point, prelude::*, px, size};
use tentacle_client::ViewGridItem;
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::cards::markers::ON_MEDIA_PILL;
use tentacle_gpui_kit::components::{TitleSize, check, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon};

use super::card_band::{BAND_HEIGHT, PLATE, band};
use super::card_motion::{self, HoverLook};
pub use super::card_shape::{CardShape, card_height};
use super::tray::rate_title;
use crate::pane::Pane;
use crate::{look, media};

pub(super) const WHITE: Rgba = theme::hex(0xFFFFFF);

impl Pane {
    pub(super) fn grid_card(
        &mut self,
        key: &str,
        item: &ViewGridItem,
        shape: CardShape,
        fitted: Option<f32>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let scope = format!("{key}/{}", item.id);
        let (width, height) = shape.sized(fitted);
        let radius = shape.radius();
        let selecting = self.is_selecting(key);
        let chosen = selecting && self.ui.selected.contains(&item.id);
        let has_tray = !selecting && (item.primary.is_some() || !item.actions.is_empty());
        let hovered = has_tray && self.ui.hovered.as_deref() == Some(scope.as_str());
        // Une tuile sans image (un genre) porte son titre DANS le cadre ; un rond sans photo, la silhouette.
        let tile = item.image.is_none() && shape == CardShape::Square;
        let round = shape == CardShape::Round;
        // L'image d'une affiche ou d'une vignette grandit au survol (`group-hover:scale-[1.04]`).
        let zooms = !selecting && item.image.is_some() && matches!(shape, CardShape::Poster | CardShape::Landscape);
        let motion = if zooms || has_tray {
            card_motion::look(&scope)
        } else {
            HoverLook::default()
        };
        let clip = CardClip::new(radius);

        // `ring-1 ring-tentacle-border-subtle` : un anneau d'un point AUTOUR du cadre.
        let ring = BoxShadow {
            color: p.border_subtle.into(),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(1.0),
            inset: false,
        };
        let mut frame = div()
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded(radius)
            .overflow_hidden()
            .bg(p.surface_2)
            .shadow(vec![ring]);
        // Ce qui ARRIVE (un bandeau qui dit son avancement) reprend ses couleurs ; ce qu'on survole les a toutes.
        let coming = item.band.as_ref().and_then(|band| band.value);
        let revealed = item
            .reveal
            .or(coming)
            .filter(|share| *share < 1.0 && shape == CardShape::Poster && !hovered);
        let arriving = coming.filter(|_| revealed.is_some());
        frame = match &item.image {
            Some(image) if revealed.is_some() => {
                #[allow(clippy::cast_possible_truncation)]
                let share = revealed.unwrap_or(1.0) as f32;
                frame.child(self.revealed_image(&scope, image, (width, height), clip, share, cx))
            }
            Some(image) => frame.child(
                media::image_box(look::id(&scope, "img"), image, size(px(width), px(height)), cx)
                    .zoom(motion.scale())
                    .rounded(radius),
            ),
            // `UserIcon h-10 w-10 text-disabled`, au centre du rond.
            None if round => frame.child(clip.fill().flex().items_center().justify_center().child(icon(
                Icon::User,
                px(40.0),
                p.text_disabled,
            ))),
            None => frame.child(
                clip.fill()
                    .p(px(10.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(p.fill_soft)
                    .text_color(p.text_primary)
                    .text_size(px(if tile { 14.0 } else { 13.0 }))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .child(div().w_full().text_center().line_clamp(3).child(item.title.clone())),
            ),
        };
        // Au survol, les étoiles disent la note : la pastille cède la place (`!active`).
        let rated = item.rating.filter(|_| !selecting && !hovered && arriving.is_none());
        if !item.badges.is_empty() {
            frame = frame.child(
                div()
                    .absolute()
                    .top(px(8.0))
                    .left(px(8.0))
                    .right(px(if rated.is_some() { 60.0 } else { 8.0 }))
                    .flex()
                    .flex_wrap()
                    .gap(px(4.0))
                    .children(item.badges.iter().map(|badge| {
                        look::pill(badge.label.clone(), look::tone(badge.tone))
                            .bg(ON_MEDIA_PILL)
                            .text_color(WHITE)
                    })),
            );
        }
        let lift = if item.band.is_some() { BAND_HEIGHT } else { 0.0 };
        if let Some(rating) = rated {
            // La note : en haut à droite de l'image (la coche du mode sélection prend sa place) —
            // `RatingChip` de la page de demandes : `right-1.5 top-1.5 px-1.5 py-0.5 text-[10px]`, l'étoile ambre.
            frame = frame.child(
                div()
                    .absolute()
                    .top(px(6.0))
                    .right(px(6.0))
                    .h(px(18.0))
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(PLATE)
                    .text_color(WHITE)
                    .text_size(px(10.0))
                    .line_height(px(14.0))
                    .font_weight(WEIGHT_BOLD)
                    .child(icon(Icon::StarFill, px(10.0), theme::hex(0xF59E0B)))
                    .child(format!("{rating:.1}")),
            );
        }
        if let Some(value) = arriving {
            frame = frame.child(super::reveal::figure_shade(clip)).child(
                div().absolute().top(px(11.0)).left(px(12.0)).child(
                    title(crate::parts::percent(value), TitleSize::D2)
                        .points(px((width * 0.19).clamp(28.0, 44.0)))
                        .color(WHITE),
                ),
            );
        }
        if let Some(state) = &item.band {
            frame = frame.child(band(state, clip, arriving.is_none()));
        }
        if has_tray && motion.mounted() {
            frame = frame.child(self.tray(&scope, item, lift, clip, motion, cx));
        }
        frame = frame.children(card_motion::ticker(&scope, motion));
        if selecting {
            frame = frame.child(div().absolute().top(px(8.0)).right(px(8.0)).child(check(chosen)));
        }

        let mut caption = div().w_full().flex().flex_col().gap(px(2.0));
        if shape == CardShape::Square && !tile {
            // Le nom sous un logo : `text-[11px] font-medium text-secondary`, centré.
            caption = caption.child(
                div()
                    .text_size(px(11.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .truncate()
                    .text_center()
                    .child(item.title.clone()),
            );
        } else if !tile {
            caption = caption.child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .truncate()
                    .when(round, |title| {
                        title.mt(px(2.0)).text_center().whitespace_normal().line_clamp(2)
                    })
                    .child(item.title.clone()),
            );
        }
        if let Some(subtitle) = &item.subtitle {
            caption = caption.child(
                div()
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .text_color(p.text_tertiary)
                    .truncate()
                    .when(shape == CardShape::Round, |line| line.text_center())
                    .child(subtitle.clone()),
            );
        }
        for line in &item.lines {
            caption = caption.child(
                div()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .truncate()
                    .when(round, |line| line.text_center())
                    .child(line.clone()),
            );
        }
        caption = caption.children(media::logos(&scope, &item.logos, 18.0, 5, cx).map(|row| row.mt(px(3.0))));
        if let Some(progress) = &item.progress {
            caption = caption.child(div().mt(px(4.0)).child(self.progress_bar(progress, false)));
        }

        let (hover_scope, click_scope, item_id, open) =
            (scope.clone(), scope.clone(), item.id.clone(), item.open.clone());
        let rate = rate_title(item).map(str::to_owned);
        let clickable = selecting || item.open.as_ref().is_some_and(|open| !open.disabled);
        let card = div()
            .id(look::id(&scope, "card"))
            .relative()
            .flex_none()
            .w(px(width))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .children(bench::probe(format!("ext.item.{}", item.id)))
            .group(scope.clone())
            .child(
                frame
                    .when(chosen, |frame| frame.border_2().border_color(p.accent))
                    // `group-hover:-translate-y-0.5` : le logo d'une plateforme monte de 2 points au survol.
                    .when(
                        shape == CardShape::Square && item.image.is_some() && clickable,
                        |frame| frame.group_hover(scope.clone(), |style| style.top(px(-2.0))),
                    )
                    // `group-hover:ring-2 ring-brand/60` : le rond d'une personne s'entoure au survol.
                    .when(round && clickable, |frame| {
                        let brand = Rgba { a: 0.6, ..p.brand };
                        frame.group_hover(scope.clone(), move |style| {
                            style.shadow(vec![BoxShadow {
                                color: brand.into(),
                                offset: point(px(0.0), px(0.0)),
                                blur_radius: px(0.0),
                                spread_radius: px(2.0),
                                inset: false,
                            }])
                        })
                    }),
            )
            .child(caption)
            .when(clickable, |card| card.cursor_pointer())
            .when(has_tray || zooms, |card| {
                card.on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                    card_motion::hover(&hover_scope, *hovered);
                    if let Some(title) = rate.as_deref().filter(|_| *hovered) {
                        pane.learn_score(title, cx);
                    }
                    // Quitter une case n'efface pas le survol d'une AUTRE (l'ordre des évènements n'est pas garanti).
                    if has_tray && (*hovered || pane.ui.hovered.as_deref() == Some(hover_scope.as_str())) {
                        pane.ui.hovered = hovered.then(|| hover_scope.clone());
                    }
                    cx.notify();
                }))
            })
            .on_click(cx.listener(move |pane, _, _, cx| {
                if pane.ui.selecting.is_some() {
                    pane.ui.toggle_selected(&item_id);
                    cx.notify();
                } else if let Some(open) = &open {
                    pane.act(open, &click_scope, Default::default(), None, cx);
                }
            }));
        // L'aperçu de bande-annonce du titre que la case montre (`subject`, G-2 : `card_preview.rs`).
        let rail = fitted.is_none().then_some(key);
        self.with_preview(
            card.into_any_element(),
            &scope,
            item,
            (shape, width, height, rail),
            selecting || tile,
            cx,
        )
    }
}
