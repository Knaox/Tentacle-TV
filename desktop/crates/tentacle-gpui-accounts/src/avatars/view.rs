//! Le RENDU de la galerie. Mesures relevées (1440 × 900, feuille de 880) : en-tête (24 de côté,
//! 20 en haut, 16 en bas, titre 18 / 600) ; corps défilant de 504 au plus (`min(56vh, 560px)`),
//! sections à 16, titres 11 en capitales (0,12 em), grille de cases de 96 (4 d'écart) ; pied
//! (récit du personnage, « Pas maintenant » / « Annuler », « Choisir … »).
use gpui::{Context, Div, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_client::{AvatarCharacter, AvatarTroupe};
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::gallery::{Gallery, GalleryMode};
use super::tile::{Lifted, TileProps, avatar_tile, upload_tile};
use crate::profiles::stop_color;
use crate::text::{tracked, tracked_title};

/// La largeur du contenu d'une feuille de 880 (24 de marge) et le pas d'une case.
const CELL: f32 = 96.0;
const GAP: f32 = 4.0;
/// `text-[11px] font-semibold uppercase tracking-[0.12em]`.
const SECTION: TextScale = TextScale {
    size: px(11.0),
    line_height: px(16.5),
    weight: Some(theme::WEIGHT_SEMIBOLD),
    display: false,
    tracking_em: 0.12,
};

fn section(title: String, columns: u16, cells: Vec<gpui::AnyElement>, window: &mut Window) -> Div {
    let p = theme::palette();
    div()
        .mb(px(16.0))
        .child(div().mb(px(4.0)).child(tracked(
            title.to_uppercase().into(),
            SECTION,
            px(11.0 * 0.12),
            p.text_quaternary,
            window,
        )))
        .child(
            div()
                .grid()
                .grid_cols(columns)
                .gap(px(GAP))
                .children(cells.into_iter().map(|cell| div().flex().justify_center().child(cell))),
        )
}

impl Gallery {
    fn header(&self, window: &mut Window) -> Div {
        let p = theme::palette();
        let invite = self.mode == GalleryMode::Invite;
        let title = if invite {
            t!("avatars:invite.title")
        } else {
            t!("avatars:title")
        };
        let subtitle = div()
            .mt(px(4.0))
            .flex()
            .items_center()
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(p.text_tertiary);
        let subtitle = if invite {
            subtitle
                .child(
                    // `chip chip-accent mr-2` : « Nouveau ».
                    div()
                        .mr(px(8.0))
                        .h(px(24.0))
                        .px(px(8.0))
                        .flex()
                        .flex_none()
                        .items_center()
                        .rounded(theme::RADIUS_SM)
                        .bg(p.accent_soft)
                        .text_color(p.accent)
                        .text_size(px(12.0))
                        .line_height(px(12.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .child(t!("avatars:invite.eyebrow")),
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .child(t!("avatars:invite.subtitle", count = 36)),
                )
        } else {
            subtitle.child(t!("avatars:subtitle"))
        };
        div()
            .px(px(24.0))
            .pt(px(20.0))
            .pb(px(16.0))
            .flex()
            .items_start()
            .justify_between()
            .gap(px(16.0))
            .border_b_1()
            .border_color(p.border_subtle)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(tracked_title(
                        title,
                        theme::HEADING_3,
                        p.text_primary,
                        px(700.0),
                        window,
                    ))
                    .child(subtitle),
            )
            .child(
                // `icon-btn -mr-2 -mt-1 h-9 w-9` : 36, la croix de 20.
                div()
                    .id("avatars.close")
                    .relative()
                    .children(bench::probe("avatars.close"))
                    .mt(px(-4.0))
                    .mr(px(-8.0))
                    .size(px(36.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .cursor_pointer()
                    .hover(|style| style.bg(p.fill_soft))
                    .child(icon(Icon::X, px(20.0), p.text_secondary))
                    .on_click(|_, _, cx| modal::close(cx)),
            )
    }

    fn grid(&self, troupe: &AvatarTroupe, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let viewport = window.viewport_size();
        // La feuille : 880 au plus, 16 de marge de fenêtre ; son contenu : 24 de marge.
        // … et la barre de défilement du corps en prend 8 à droite.
        let inner = (viewport.width - px(32.0)).min(px(880.0)) - px(48.0) - px(8.0);
        let columns = (((inner / px(1.0)) + GAP) / (CELL + GAP)).floor().max(1.0) as u16;
        let upload = upload_tile(
            t!("avatars:upload").into(),
            self.busy,
            cx.listener(|view, _, _, cx| view.import(cx)),
        );
        let mut body = div().child(section(
            t!("avatars:yourPhoto"),
            columns,
            vec![upload.into_any_element()],
            window,
        ));
        for collection in troupe.collections {
            let cells = troupe
                .characters
                .iter()
                .filter(|character| character.collection == collection)
                .map(|character| self.tile(character, cx))
                .collect();
            let title = i18n::tr(&format!("avatars:collections.{collection}"));
            body = body.child(section(title, columns, cells, window));
        }
        body
    }

    fn tile(&self, character: &AvatarCharacter, cx: &mut Context<Self>) -> gpui::AnyElement {
        let id: SharedString = character.id.into();
        let hovered = self.hovered.id.as_ref() == Some(&id);
        let (pick, hover) = (id.clone(), id.clone());
        avatar_tile(
            TileProps {
                name: i18n::tr(&format!("avatars:characters.{}.name", character.id)).into(),
                tone: stop_color(character.tone),
                temperament: character.temperament,
                chosen: self.chosen.as_ref() == Some(&id),
                lifted: Lifted {
                    on: hovered,
                    // Seule la tuile qu'on vient de quitter se repose en mouvement.
                    flips: (hovered || self.hovered.flips > 0 && self.last_left(&id)).then_some(self.hovered.flips),
                },
                disabled: self.busy,
                id,
            },
            cx.listener(move |view, _, _, cx| view.choose(pick.clone(), cx)),
            cx.listener(move |view, on: &bool, _, cx| view.hover(&hover, *on, cx)),
        )
        .into_any_element()
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let max_height = (viewport.height * 0.56).min(px(560.0));
        let body = match self.troupe.state() {
            Loadable::Ready(troupe) => {
                let troupe = troupe.clone();
                if !self.presented {
                    // Le premier personnage est présenté à l'ouverture (le focus du web).
                    self.presented = true;
                    self.preview = troupe.characters.first().map(|character| character.id.into());
                }
                self.grid(&troupe, window, cx)
            }
            _ => div().h(px(240.0)),
        };
        // La barre de défilement d'un conteneur (`index.css`) : 8 de large, le pouce de 4
        // (bordure transparente de 2), `--surface-4`.
        let p = theme::palette();
        let (offset, hidden) = (-self.scroll.offset().y, self.scroll.max_offset().y);
        let visible = self.scroll.bounds().size.height;
        let thumb = (hidden > px(0.0) && visible > px(0.0)).then(|| {
            let total = visible + hidden;
            div()
                .absolute()
                .right(px(2.0))
                .top(visible * (offset / total) + px(2.0))
                .w(px(4.0))
                .h(visible * (visible / total) - px(4.0))
                .rounded(theme::RADIUS_PILL)
                .bg(p.surface_4)
        });
        div()
            .flex()
            .flex_col()
            .child(self.header(window))
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .id("avatars-scroll")
                            .max_h(max_height)
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .on_scroll(|_, window, _| window.refresh())
                            .pl(px(24.0))
                            .pr(px(32.0))
                            .pt(px(16.0))
                            .pb(px(8.0))
                            .child(body),
                    )
                    .children(thumb),
            )
            .child(self.footer(cx))
    }
}
