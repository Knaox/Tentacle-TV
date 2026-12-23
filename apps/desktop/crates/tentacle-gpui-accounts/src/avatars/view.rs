//! Le RENDU de la galerie. Mesures relevées (1440 × 900, feuille de 880) : en-tête (24 de côté,
//! 20 en haut, 16 en bas, titre à l'affiche) ; corps défilant de 504 au plus (`min(56vh, 560px)`),
//! sections à 18, grille de cases de 96 (4 d'écart) ; pied
//! (récit du personnage, « Pas maintenant » / « Annuler », « Choisir … »).
use gpui::{Context, Div, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_client::{AvatarCharacter, AvatarTroupe};
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, IconButton, TitleSize, Tone, cap, modal, tag, title};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, i18n, t, theme};

use super::gallery::{Gallery, GalleryMode};
use super::tile::{Lifted, TileProps, avatar_tile, upload_tile};
use crate::profiles::stop_color;

/// La largeur du contenu d'une feuille de 880 (24 de marge) et le pas d'une case.
const CELL: f32 = 96.0;
const GAP: f32 = 4.0;
fn section(name: String, columns: u16, cells: Vec<gpui::AnyElement>) -> Div {
    div().mb(px(18.0)).child(div().mb(px(6.0)).child(cap(name))).child(
        div()
            .grid()
            .grid_cols(columns)
            .gap(px(GAP))
            .children(cells.into_iter().map(|cell| div().flex().justify_center().child(cell))),
    )
}

impl Gallery {
    fn header(&self) -> Div {
        let p = theme::palette();
        let invite = self.mode == GalleryMode::Invite;
        let heading = if invite {
            t!("avatars:invite.title")
        } else {
            t!("avatars:title")
        };
        let subtitle = div()
            .mt(px(8.0))
            .flex()
            .items_center()
            .text_size(px(15.0))
            .line_height(px(22.0))
            .text_color(p.text_secondary);
        let subtitle = if invite {
            subtitle
                .child(
                    div()
                        .mr(px(8.0))
                        .flex_none()
                        .child(tag(t!("avatars:invite.eyebrow"), Tone::Key)),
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
                    .child(title(heading, TitleSize::D2).max_width(px(700.0)).color(p.text_primary))
                    .child(subtitle),
            )
            .child(
                IconButton::new("avatars.close", Icon::X)
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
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
        ));
        for collection in troupe.collections {
            let cells = troupe
                .characters
                .iter()
                .filter(|character| character.collection == collection)
                .map(|character| self.tile(character, cx))
                .collect();
            let title = i18n::tr(&format!("avatars:collections.{collection}"));
            body = body.child(section(title, columns, cells));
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
            .child(self.header())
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
