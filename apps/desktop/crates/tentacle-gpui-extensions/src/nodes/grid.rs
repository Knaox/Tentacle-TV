//! La GRILLE : des cases — affiches 2:3, vignettes 16:9, carrés, ronds. En RANGÉE (`row`) : une
//! piste qui défile de côté, ses cases à leur largeur. Hors rangée : des colonnes qui REMPLISSENT
//! la largeur du bloc (mesurée à la mise en place), comme une page de catalogue. Sa tête ouvre le
//! mode sélection et porte « Tout voir » ; son pied demande la page suivante.
use std::ops::Range;

use gpui::{AnyElement, Context, Div, IntoElement, Pixels, Window, canvas, div, prelude::*, px};
use tentacle_client::{MoreKind, ViewGridItem, ViewGridLayout, ViewNode};

use tentacle_gpui_kit::cards::{Seat, TitleCard};
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::rail::arrows::with_arrows;

use super::card::{CardShape, card_height};
use super::title_card::{Spot, is_title};
use crate::look;
use crate::pane::{Pane, rows};
use crate::parts::track;

/// L'écart entre deux cases (`ROW_GAP` des rangées de l'app).
pub(super) const GAP: f32 = 14.0;

/// De quoi voir venir les cases d'une rangée, de chaque côté de la fenêtre.
const AHEAD: f32 = 420.0;

/// Les cases d'une rangée qui se dessinent : `step` d'une case à la suivante, `scrolled` déjà passés. PUR, testé.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn shown(scrolled: f32, room: f32, step: f32, count: usize) -> Range<usize> {
    let at = |x: f32| (x / step).max(0.0) as usize;
    at(scrolled - AHEAD).min(count)..(at(scrolled + room + AHEAD) + 1).min(count)
}

impl Pane {
    /// La SONDE de largeur d'un bloc : mesurée à la mise en place, gardée par clé. Un changement
    /// redessine APRÈS l'image en cours (jamais un avis pendant le dessin : il serait perdu).
    pub(super) fn width_probe(&self, key: &str, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (me, key, known) = (cx.weak_entity(), key.to_owned(), self.ui.widths.get(key).copied());
        canvas(
            move |bounds, _, cx| {
                let width = f32::from(bounds.size.width);
                if width > 0.0 && known.is_none_or(|known| (known - width).abs() > 0.5) {
                    cx.defer(move |cx| {
                        let _ = me.update(cx, |pane, cx| {
                            pane.ui.widths.insert(key, width);
                            cx.notify();
                        });
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .w_full()
        .h(px(1.0))
    }

    /// La largeur d'un bloc : la sienne, mesurée ; à sa première image, celle du contenu de la page.
    pub(super) fn block_width(&self, key: &str, window: &Window) -> f32 {
        let whole = || {
            let doc = self.doc.as_ref();
            doc.map_or(1140.0, |doc| f32::from(self.content_width(doc, window)))
        };
        self.ui.widths.get(key).copied().unwrap_or_else(whole)
    }

    /// Ce qu'une rangée prend de chaque côté de son bloc : les gouttières de la page, si elle est à son premier niveau
    /// (ou dans une de ses sections) et que la page prend toute la largeur.
    fn rail_reach(&self, key: &str, cx: &Context<Self>) -> (Pixels, Pixels) {
        let top = key.starts_with("n.") && key.matches('.').count() <= 2;
        let whole = self.doc.as_ref().is_some_and(|doc| doc.width.is_none());
        // Un emplacement hors des pages est posé entre les gouttières de la page qui le porte.
        let slot = self.kind == crate::pane::PaneKind::Slot;
        if top && whole && (slot || self.is_page(cx)) {
            (page::PAD_LEFT, page::PAD_RIGHT)
        } else {
            (px(0.0), px(0.0))
        }
    }

    /// `hoisted` : la section qui porte cette grille a monté son « Tout voir » dans son en-tête.
    pub(super) fn grid_node(
        &mut self,
        key: &str,
        node: &ViewNode,
        hoisted: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let ViewNode::Grid {
            layout,
            row,
            items,
            empty,
            more,
            select,
            see_all,
            ..
        } = node
        else {
            return div();
        };
        let extra: Vec<ViewGridItem> = self.ui.more.get(key).map(|more| more.grid.clone()).unwrap_or_default();
        let mut block = div().relative().w_full().flex().flex_col().gap(px(10.0));
        if items.is_empty() && extra.is_empty() {
            return match empty {
                Some(empty) => block.child(self.empty_block(key, empty, cx)),
                None => block,
            };
        }
        let shape = CardShape::of(*layout);
        let mut head = self.collection_head(key, select.as_ref(), cx);
        if let Some(see_all) = see_all.as_ref().filter(|_| !hoisted) {
            // « Tout voir » : à droite de la tête (créée au besoin).
            let link = self.see_all_link(see_all, key, cx);
            head = Some(head.unwrap_or_else(|| div().w_full().flex().justify_end()).child(link));
        }
        block = block
            .children(head)
            .children(self.selection_bar(key, select.as_ref(), cx));
        // Des carrés SANS image (les genres) : les tuiles de raccourci, en grille qui remplit le bloc.
        if shape == CardShape::Square && items.iter().chain(extra.iter()).all(|item| item.image.is_none()) {
            let all: Vec<&ViewGridItem> = items.iter().chain(extra.iter()).collect();
            let width = self.ui.widths.get(key).copied();
            let tiles = self.shortcut_tiles(key, &all, width, cx);
            return block.child(self.width_probe(key, cx)).child(tiles);
        }
        // Hors rangée : la largeur d'une case est celle d'une colonne qui remplit le bloc.
        let fitted = if *row {
            None
        } else {
            self.ui.widths.get(key).and_then(|width| shape.fitted(*width))
        };
        let count = items.len() + extra.len();
        let (width, height) = shape.sized(fitted);
        // Une longue rangée ne dessine que les cases de la fenêtre, une longue grille ses lignes proches.
        let drawn = if *row {
            let scrolled = self
                .ui
                .tracks
                .get(key)
                .map_or(0.0, |track| -f32::from(track.offset().x));
            shown(scrolled, f32::from(page::width(window)), width + GAP, count)
        } else {
            0..count
        };
        let places = (!*row && count >= rows::MIN_ROWS).then(|| self.ui.rows.clone());
        let mut cards: Vec<AnyElement> = Vec::with_capacity(count);
        // La carte ouverte de la rangée : son rang, sa largeur ouverte.
        let mut opened = None;
        let selecting = self.is_selecting(key);
        let columns = self.ui.widths.get(key).copied().filter(|_| !*row);
        let columns = columns.map(|room| ((room + GAP) / (width + GAP) + 0.01).floor() as usize);
        for (index, item) in items.iter().chain(extra.iter()).enumerate() {
            let tall = card_height(item, shape, height);
            let blank = |tall: f32| div().flex_none().w(px(width)).h(px(tall));
            let scope = format!("{key}/{}", item.id);
            let far = match &places {
                Some(places) => places.far_height(&scope, window),
                None => tall.filter(|_| !drawn.contains(&index)),
            };
            let card = match far {
                Some(tall) => blank(tall).into_any_element(),
                None if is_title(item, shape, selecting) => {
                    let coming = item.band.as_ref().and_then(|band| band.value);
                    let spot = Spot {
                        shape,
                        width,
                        row: *row,
                        gap: GAP,
                        seat: columns.map(|columns| Seat::of(key, index, columns, GAP)),
                        figure: coming.filter(|share| *share < 1.0 && shape == CardShape::Poster),
                        bare: false,
                    };
                    let card = self.title_card(&scope, item, spot, window, cx);
                    let known = card.read(cx);
                    opened = known
                        .is_open()
                        .then(|| (index, f32::from(known.open_width())))
                        .or(opened);
                    TitleCard::element(&card, cx)
                }
                None => self.grid_card(key, item, shape, fitted, cx),
            };
            let Some(places) = &places else {
                cards.push(card);
                continue;
            };
            let probe = places.probe(scope, far.is_some(), window);
            cards.push(div().relative().flex_none().child(card).child(probe).into_any_element());
        }
        block = if *row {
            // La rangée : une piste qui défile de côté ; ses cases gardent leur largeur.
            // Ses flèches au survol, du côté où elle continue — comme les rangées de l'accueil (L-12).
            let scroll = self.ui.tracks.entry(key.to_owned()).or_default().clone();
            // Dans une page, la piste passe sous ses gouttières : une rangée ne se coupe qu'au bord de la fenêtre.
            let (left, right) = self.rail_reach(key, cx);
            // Elle glisse pour montrer entière la carte qui s'ouvre.
            let follow = self.ui.follows.entry(key.to_owned()).or_default();
            follow.step_between((left, right), (&scroll, opened), width + GAP, window);
            let track = track(look::id(key, "track"))
                .track_scroll(&scroll)
                .gap(px(GAP))
                .pl(left)
                .pr(right)
                .pb(px(4.0))
                .children(cards);
            let row = with_arrows(format!("ext-arrows-{key}"), &scroll, track, window, cx);
            block.child(div().ml(-left).mr(-right).child(row))
        } else {
            let line_gap = if matches!(layout, ViewGridLayout::Poster | ViewGridLayout::Landscape) {
                26.0
            } else {
                GAP
            };
            block.child(self.width_probe(key, cx)).child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .gap_x(px(GAP))
                    .gap_y(px(line_gap))
                    .children(cards),
            )
        };
        block.children(self.more_footer(key, more.as_ref(), MoreKind::Grid, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::shown;

    #[test]
    fn a_rail_draws_its_window_and_what_comes() {
        assert_eq!(shown(0.0, 1140.0, 196.0, 20), 0..8);
        assert_eq!(shown(1960.0, 1140.0, 196.0, 20), 7..18);
        assert_eq!(shown(0.0, 1140.0, 196.0, 4), 0..4);
    }
}
