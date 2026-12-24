//! Le TEXTE d'une ligne de la palette : son titre (étroit et grand au premier résultat ; ailleurs les mots
//! tapés s'y détachent), ses faits, et pourquoi ce titre (« Avec Cary Grant »), à la couleur vive.
use gpui::{Div, HighlightStyle, StyledText, div, prelude::*, px};
use tentacle_client::OmniboxLine;
use tentacle_client::search_highlight::highlight_ranges;
use tentacle_gpui_kit::components::kbd;
use tentacle_gpui_kit::theme::{self, TextScaleExt, TitleSize, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use super::rows::said;

/// Les mots tapés à pleine encre, le reste en retrait — rien de tapé : tout à pleine encre.
fn marked(title: &str, terms: &[String]) -> StyledText {
    let ranges = highlight_ranges(title, terms);
    let quiet = HighlightStyle {
        color: Some(theme::palette().text_secondary.into()),
        ..Default::default()
    };
    let mut rest = Vec::new();
    let mut at = 0;
    for (from, to) in &ranges {
        if *from > at {
            rest.push((at..*from, quiet));
        }
        at = *to;
    }
    if !ranges.is_empty() && at < title.len() {
        rest.push((at..title.len(), quiet));
    }
    StyledText::new(title.to_owned()).with_highlights(rest)
}

/// Le titre, ses faits, la raison.
pub(super) fn texts(line: &OmniboxLine, hero: bool, terms: &[String]) -> Div {
    let p = theme::palette();
    let mut meta: Vec<String> = line.meta.iter().map(said).collect();
    meta.retain(|part| !part.is_empty());
    let mut meta = meta.join(" · ");
    if let Some(tail) = &line.meta_tail {
        let tail = said(tail);
        meta = if meta.is_empty() {
            tail
        } else {
            format!("{meta}, {tail}")
        };
    }
    let shown = !meta.is_empty();
    let reason = line.reason.as_ref().map(said).map(|reason| {
        let reason = if shown { format!(" · {reason}") } else { reason };
        div()
            .flex_none()
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.accent)
            .child(reason)
    });
    let title = div().truncate().text_color(p.text_primary);
    let title = if hero {
        title
            .text_scale(theme::title_at(TitleSize::D3, px(0.0)))
            .child(theme::title_text(line.title.clone()))
    } else {
        title
            .text_size(px(15.5))
            .line_height(px(22.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .child(marked(&line.title, terms))
    };
    let facts = (shown || reason.is_some()).then(|| {
        div()
            .mt(px(if hero { 4.0 } else { 0.0 }))
            .flex()
            .overflow_x_hidden()
            .text_size(px(14.0))
            .line_height(px(22.0))
            .text_color(p.text_tertiary)
            .child(div().min_w_0().truncate().child(meta))
            .children(reason)
    });
    div().flex_1().min_w_0().child(title).children(facts)
}

/// Un raccourci du pied : ses touches, son libellé.
pub(super) fn hint(keys: &[&str], label: String) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .gap(px(2.0))
                .children(keys.iter().map(|key| kbd(key.to_string()).min_w(px(18.0)))),
        )
        .child(label)
}
