//! Une CASE de grille : son image dans un cadre à sa forme, et POSÉS SUR l'image (blanc et noir
//! constants : c'est l'image qui commande le contraste) ses pastilles, sa note, son bandeau d'état
//! et l'avancement de celui-ci ; dessous sa légende — titre, sous-titre, lignes, logos, progression.
//! Au survol, le PLATEAU de ses gestes se MONTE (jamais laissé à l'opacité 0) : l'action principale
//! en tête, puis ses gestes ; rien au centre de l'image — le clic de la case fait son `open`.
use gpui::{AnyElement, Context, Div, Rgba, div, prelude::*, px, size};
use tentacle_client::{ViewBand, ViewGridItem, ViewGridLayout};
use tentacle_gpui_kit::cards::markers::ON_MEDIA_PILL;
use tentacle_gpui_kit::components::check;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon};

use super::progress::gauge;
use crate::pane::Pane;
use crate::{look, media};

pub(super) const WHITE: Rgba = theme::hex(0xFFFFFF);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardShape {
    Poster,
    Landscape,
    Square,
    Round,
}

impl CardShape {
    pub fn of(layout: ViewGridLayout) -> Self {
        match layout {
            ViewGridLayout::Poster => Self::Poster,
            ViewGridLayout::Landscape => Self::Landscape,
            ViewGridLayout::Square => Self::Square,
            ViewGridLayout::Round => Self::Round,
        }
    }

    /// La largeur et la hauteur du cadre.
    pub fn frame(self) -> (f32, f32) {
        match self {
            Self::Poster => (168.0, 252.0),
            Self::Landscape => (300.0, 168.75),
            Self::Square => (136.0, 136.0),
            Self::Round => (116.0, 116.0),
        }
    }

    /// La largeur d'une case quand ses colonnes REMPLISSENT `width` (un rond garde sa taille) :
    /// autant de colonnes que la largeur de repos en laisse tenir, au demi-point inférieur.
    pub fn fitted(self, width: f32) -> Option<f32> {
        if self == Self::Round {
            return None;
        }
        let (rest, _) = self.frame();
        let gap = super::grid::GAP;
        let columns = ((width + gap) / (rest + gap)).floor().max(1.0);
        Some(((width - (columns - 1.0) * gap) / columns * 2.0).floor() / 2.0)
    }

    /// Le cadre à cette largeur (ses proportions gardées).
    fn sized(self, fitted: Option<f32>) -> (f32, f32) {
        let (width, height) = self.frame();
        match fitted {
            Some(fitted) => (fitted, (fitted * height / width).round()),
            None => (width, height),
        }
    }

    fn radius(self) -> gpui::Pixels {
        match self {
            Self::Round => theme::RADIUS_PILL,
            _ => theme::RADIUS_LG,
        }
    }
}

/// Le bandeau d'état au pied de l'image : un filet à son ton, son libellé à son ton sur l'encre, et
/// son avancement dessous.
fn band(band: &ViewBand, radius: gpui::Pixels) -> Div {
    let ink = look::tone(band.tone);
    // Sur une image : l'encre et le blanc sont constants, seul le ton vient de la palette.
    let label = if band.tone == tentacle_client::ViewTone::Neutral {
        WHITE
    } else {
        ink.strong
    };
    let mut strip = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .flex()
        .flex_col()
        .rounded_b(radius)
        .overflow_hidden()
        .child(
            div()
                .w_full()
                .h(px(28.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .gap(px(5.0))
                .border_t_2()
                .border_color(ink.strong)
                .bg(theme::hex_alpha(0x0B0B0C, 0.86))
                .text_color(label)
                .text_size(px(11.5))
                .font_weight(WEIGHT_BOLD)
                // L'icône du bandeau (« ⏱ Demandé »), à la couleur de son libellé.
                .children(
                    band.icon
                        .as_deref()
                        .and_then(look::glyph)
                        .map(|glyph| icon(glyph, px(12.0), label).flex_none()),
                )
                .child(div().truncate().child(band.label.clone())),
        );
    if let Some(value) = band.value {
        strip = strip.child(gauge(Some(value), band.tone, 3.0).rounded(px(0.0)));
    }
    strip
}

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
        // Une tuile sans image (un genre) porte son titre DANS le cadre.
        let tile = item.image.is_none() && matches!(shape, CardShape::Square | CardShape::Round);

        let mut frame = div()
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded(radius)
            .overflow_hidden()
            .bg(p.surface_2);
        frame = match &item.image {
            Some(image) => frame.child(
                media::image_box(look::id(&scope, "img"), image, size(px(width), px(height)), cx).rounded(radius),
            ),
            None => frame.child(
                div()
                    .size_full()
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
        // Le liseré : un trait clair par-dessus l'image (elle se détache d'un fond de même teinte).
        frame = frame.child(
            div()
                .absolute()
                .inset_0()
                .rounded(radius)
                .border_1()
                .border_color(theme::hex_alpha(0xFFFFFF, 0.08)),
        );
        let rated = item.rating.filter(|_| !selecting);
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
        let lift = if item.band.is_some() { 30.0 } else { 0.0 };
        if let Some(rating) = rated {
            // La note : en haut à droite de l'image (la coche du mode sélection prend sa place).
            frame = frame.child(
                div()
                    .absolute()
                    .top(px(8.0))
                    .right(px(8.0))
                    .h(px(22.0))
                    .px(px(7.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(ON_MEDIA_PILL)
                    .text_color(WHITE)
                    .text_size(px(11.5))
                    .font_weight(WEIGHT_BOLD)
                    .child(icon(Icon::StarFill, px(11.0), theme::hex(0xF5C518)))
                    .child(format!("{rating:.1}")),
            );
        }
        if let Some(state) = &item.band {
            frame = frame.child(band(state, radius));
        }
        if hovered {
            frame = frame.child(self.tray(&scope, item, lift, radius, cx));
        }
        if selecting {
            frame = frame.child(div().absolute().top(px(8.0)).right(px(8.0)).child(check(chosen)));
        }

        let mut caption = div().w_full().flex().flex_col().gap(px(2.0));
        if !tile {
            caption = caption.child(
                div()
                    .text_size(px(13.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .truncate()
                    .when(shape == CardShape::Round, |title| title.text_center())
                    .child(item.title.clone()),
            );
        }
        if let Some(subtitle) = &item.subtitle {
            caption = caption.child(
                div()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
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
                    .child(line.clone()),
            );
        }
        caption = caption.children(media::logos(&scope, &item.logos, 18.0, 5, cx).map(|row| row.mt(px(3.0))));
        if let Some(progress) = &item.progress {
            caption = caption.child(div().mt(px(4.0)).child(self.progress_bar(progress, false)));
        }

        let (hover_scope, click_scope, item_id, open) =
            (scope.clone(), scope.clone(), item.id.clone(), item.open.clone());
        let clickable = selecting || item.open.as_ref().is_some_and(|open| !open.disabled);
        div()
            .id(look::id(&scope, "card"))
            .relative()
            .flex_none()
            .w(px(width))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .children(bench::probe(format!("ext.item.{}", item.id)))
            .child(frame.when(chosen, |frame| frame.border_2().border_color(p.accent)))
            .child(caption)
            .when(clickable, |card| card.cursor_pointer())
            .when(has_tray, |card| {
                card.on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                    let now = hovered.then(|| hover_scope.clone());
                    // Quitter une case n'efface pas le survol d'une AUTRE (l'ordre des évènements n'est pas garanti).
                    if *hovered || pane.ui.hovered.as_deref() == Some(hover_scope.as_str()) {
                        pane.ui.hovered = now;
                        cx.notify();
                    }
                }))
            })
            .on_click(cx.listener(move |pane, _, _, cx| {
                if pane.ui.selecting.is_some() {
                    pane.ui.toggle_selected(&item_id);
                    cx.notify();
                } else if let Some(open) = &open {
                    pane.act(open, &click_scope, Default::default(), None, cx);
                }
            }))
            .into_any_element()
    }
}
