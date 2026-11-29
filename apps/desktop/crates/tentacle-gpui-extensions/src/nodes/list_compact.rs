//! La liste SERRÉE : celle qu'une `section` à l'habit `card` porte. Dans CEF, une liste posée dans une carte
//! (`<Card><ul className="divide-y">` des pages d'une extension : « Mes ajouts en cours », titres en attente)
//! est une suite de lignes séparées par un filet, sans fond au survol ni marge de côté — le cadre est la carte.
//! Les mots y sont plus petits (titre 14, le reste 12) et les pastilles d'état se posent au BOUT de la ligne.
use std::cell::Cell;

use gpui::{Div, div, prelude::*, px};
use tentacle_client::ViewListItem;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};

use crate::look;
use crate::parts::paragraphs;

thread_local! {
    /// Vrai pendant le rendu des enfants d'une carte (`section.look: card`) : ses listes sont serrées.
    static IN_CARD: Cell<bool> = const { Cell::new(false) };
}

/// Une liste rendue maintenant est-elle dans une carte ?
pub(super) fn in_card() -> bool {
    IN_CARD.get()
}

/// Rend `render` comme le contenu d'une carte (l'état d'avant est rendu ensuite : une carte dans une carte).
pub(super) fn inside_card<R>(render: impl FnOnce() -> R) -> R {
    let before = IN_CARD.replace(true);
    let out = render();
    IN_CARD.set(before);
    out
}

/// Les mots d'une ligne serrée (`RequestRow` du bundle) : titre 14, sous-titre 12, méta, puis le texte en
/// lignes de 12 — les pastilles n'y sont pas (`compact_badges`, au bout de la ligne).
pub(super) fn compact_words(item: &ViewListItem) -> Div {
    let p = theme::palette();
    let mut words = div().min_w_0().flex_1().flex().flex_col().child(
        div()
            .min_w_0()
            .truncate()
            .text_size(px(14.0))
            .line_height(px(20.0))
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.text_primary)
            .child(item.title.clone()),
    );
    if let Some(subtitle) = &item.subtitle {
        words = words.child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(12.0))
                .line_height(px(16.0))
                .text_color(p.text_secondary)
                .child(subtitle.clone()),
        );
    }
    if let Some(line) = look::meta_line(&item.meta) {
        words = words.child(
            div()
                .mt(px(4.0))
                .text_size(px(12.0))
                .line_height(px(16.0))
                .text_color(p.text_tertiary)
                .child(line),
        );
    }
    if let Some(text) = &item.text {
        words = words.child(
            div()
                .mt(px(4.0))
                .text_size(px(12.0))
                .line_height(px(16.0))
                .text_color(p.text_tertiary)
                .child(paragraphs(text, 0.0, None)),
        );
    }
    words
}

/// Les pastilles d'une ligne serrée, au bout, en haut (`StatusPill` du bundle, `items-start`).
pub(super) fn compact_badges(item: &ViewListItem) -> Option<Div> {
    look::badges(&item.badges).map(|badges| badges.flex_none().justify_end())
}
