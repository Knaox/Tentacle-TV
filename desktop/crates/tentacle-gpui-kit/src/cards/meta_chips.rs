//! Les PUCES du survol d'une carte — `CardMetaOverlay` (`MetaChips.tsx`) : en haut à gauche de
//! l'image (6 pt du bord, 4 pt d'écart), la qualité puis la pastille des langues, sur l'encre
//! `rgba(11,11,12,.72)`, 18 pt de haut, 10 pt en capitales ; la qualité en blanc plein, les
//! langues un cran plus discrètes (`on-media-secondary`). Elles fondent avec le survol (200 ms à
//! l'entrée, 130 à la sortie). Ce qu'elles disent vient du MOTEUR (`cardMeta`) : une affiche en
//! densité compacte (une puce qualité, deux langues), une vignette en densité pleine.
use gpui::{Context, Div, Rgba, div, prelude::*};
use tentacle_client::{CardMeta, CardsAnswer, CardsIntent, LibraryAnswer, LibraryIntent};

use super::card::{CardShape, TitleCard};
use super::frame::Scale;
use crate::engine;
use crate::theme::{self, WEIGHT_SEMIBOLD};

fn chip(s: Scale, text: &str, ink: Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(s.px(18.0))
        .px(s.px(6.0))
        .rounded(s.px(6.0))
        // `.chip-on-media` : `rgba(11, 11, 12, 0.72)`, écrit en dur par la feuille.
        .bg(theme::hex_alpha(0x0B0B0C, 0.72))
        .text_color(ink)
        .text_size(s.px(10.0))
        .line_height(s.px(10.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .child(text.to_uppercase())
}

/// Le calque des puces, à cette opacité (le fondu du survol).
pub(super) fn meta_layer(s: Scale, meta: &CardMeta, opacity: f32) -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .left(s.px(6.0))
        .top(s.px(6.0))
        .right(s.px(6.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(s.px(4.0))
        .opacity(opacity)
        .children(
            meta.quality
                .iter()
                .map(|quality| chip(s, &quality.text, p.on_media_primary)),
        )
        .children(
            meta.languages
                .iter()
                .map(|languages| chip(s, &languages.text, p.on_media_secondary)),
        )
}

impl TitleCard {
    /// Les puces de la carte, demandées au moteur au premier survol (une fois par carte).
    pub(super) fn ask_card_meta(&mut self, cx: &mut Context<Self>) {
        if self.meta_asked {
            return;
        }
        self.meta_asked = true;
        let client = engine::client(cx);
        let item = self.model.item.clone();
        let compact = self.shape == CardShape::Poster;
        cx.spawn(async move |card, cx| {
            let intent = LibraryIntent::Cards(CardsIntent::CardMeta {
                items: vec![item],
                compact,
            });
            if let Ok(LibraryAnswer::Cards(CardsAnswer::CardMeta(mut metas))) = client.ask(intent).await {
                let meta = metas.pop().flatten();
                let _ = card.update(cx, |card, cx| {
                    card.meta = meta;
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
