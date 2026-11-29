//! LES REPÈRES du mode sélection — `SelectionMark`, `SelectedRing` : dans le COIN haut-gauche de
//! l'affiche (jamais au centre de l'image ; le coin haut-droit garde la pastille Ma liste · favori ·
//! vu), un rond de 28 : coché, l'aplat de l'accent et sa coche ; sinon un rond d'encre à liseré
//! clair ; un cadenas si Jellyfin refuse ; plus pâle tant que le verdict n'est pas là. Une carte
//! cochée a son anneau d'accent autour de l'affiche. Toute la carte coche au clic ; Maj + clic, la plage.
use gpui::{AnyElement, ClickEvent, Context, Div, Entity, SharedString, div, prelude::*, px};
use tentacle_client::DeletionGesture;
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{Icon, bench, icon};

use super::Mark;
use super::{DeletionHost, DeletionOps};
use crate::library::grid;

fn mark(state: Mark) -> Div {
    let p = theme::palette();
    let media = theme::palette_of(ThemeMode::Dark);
    let scrim = |alpha: f32| gpui::Rgba {
        a: alpha,
        ..theme::hex(0x000000)
    };
    let base = div()
        .absolute()
        .top(px(8.0))
        .left(px(8.0))
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .border_1();
    match state {
        Mark::Selected => base
            .border_color(gpui::transparent_black())
            .bg(p.accent)
            .shadow(vec![gpui::BoxShadow {
                color: scrim(0.35).into(),
                offset: gpui::point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(2.0),
                inset: false,
            }])
            .child(icon(Icon::CheckBold, px(16.0), p.on_accent)),
        Mark::Locked => base.border_color(gpui::transparent_black()).bg(scrim(0.6)).child(icon(
            Icon::Lock,
            px(14.0),
            media.on_media_secondary,
        )),
        Mark::Pending => base.border_color(media.on_media_muted).bg(scrim(0.3)),
        Mark::Unselected => base.border_color(media.on_media_secondary).bg(scrim(0.45)),
    }
}

/// Une affiche sous son repère : toute la carte est la case (le clic coche ; Maj + clic : la plage).
pub fn selectable_card<V: DeletionHost>(
    page: &V,
    card: &Entity<TitleCard>,
    card_width: f32,
    cx: &mut Context<V>,
) -> AnyElement {
    let id = card.read(cx).model().item.id.clone();
    let state = page.deletion().mark_of(&id);
    let name = SharedString::from(format!("library.check.{id}"));
    let selectable = matches!(state, Mark::Selected | Mark::Unselected);
    div()
        .relative()
        .child(card.clone())
        .child(
            div()
                .id(name.clone())
                .absolute()
                .inset_0()
                // Toute la carte est la case : le clic ne descend pas jusqu'à elle (la fiche).
                .occlude()
                .children(bench::probe(name))
                .when(selectable, |layer| layer.cursor_pointer())
                // L'anneau épouse l'affiche (2:3), pas le bloc du titre.
                .when(state == Mark::Selected, |layer| {
                    layer.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(card_width))
                            .h(px(card_width * 1.5))
                            .rounded(theme::RADIUS_LG)
                            .border_2()
                            .border_color(theme::palette().accent),
                    )
                })
                .on_click(cx.listener(move |page, event: &ClickEvent, _, cx| {
                    let id = id.clone();
                    let gesture = if event.modifiers().shift {
                        DeletionGesture::Range { id }
                    } else {
                        DeletionGesture::Toggle { id }
                    };
                    page.select(gesture, cx);
                }))
                .child(mark(state)),
        )
        .into_any_element()
}

/// Une rangée d'affiches sous leurs repères (`flex`, l'écart de la grille).
pub fn selectable_line<V: DeletionHost>(
    page: &V,
    cards: &[Entity<TitleCard>],
    card_width: f32,
    cx: &mut Context<V>,
) -> Vec<AnyElement> {
    cards
        .iter()
        .map(|card| selectable_card(page, card, card_width, cx))
        .collect()
}

/// La grille d'affiches de la bibliothèque sous les repères (`poster_grid`, rangées montées à la vue).
pub fn selectable_grid<V: DeletionHost>(
    page: &V,
    cards: &[Entity<TitleCard>],
    columns: usize,
    (card_width, stride): (f32, f32),
    rows: std::ops::Range<usize>,
    cx: &mut Context<V>,
) -> Div {
    let lines = rows.map(|row| {
        let start = row * columns;
        let end = (start + columns).min(cards.len());
        let line = selectable_line(page, &cards[start.min(end)..end], card_width, cx);
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(row as f32 * stride))
            .flex()
            .gap(px(grid::GAP))
            .children(line)
    });
    let total = grid::row_count(cards.len(), columns);
    div().relative().w_full().h(px(total as f32 * stride)).children(lines)
}
