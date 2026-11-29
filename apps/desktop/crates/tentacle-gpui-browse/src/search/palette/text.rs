//! Le TEXTE d'une option de la palette : son titre, les mots tapés surlignés (`HighlightedText` —
//! demi-gras à l'encre principale ; dans le grand titre du meilleur résultat, la ligne garde sa
//! graisse et sa couleur), puis la ligne de méta, la raison à l'accent.
use gpui::{Div, HighlightStyle, StyledText, div, prelude::*, px};
use tentacle_client::OmniboxLine;
use tentacle_client::search_highlight::highlight_ranges;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use super::rows::said;

/// Le titre, ses mots trouvés surlignés (`plain` : le grand titre, rien ne change d'habit).
fn marked(title: &str, terms: &[String], plain: bool) -> StyledText {
    let ranges = if plain {
        Vec::new()
    } else {
        highlight_ranges(title, terms)
    };
    let style = HighlightStyle {
        color: Some(theme::palette().text_primary.into()),
        font_weight: Some(WEIGHT_SEMIBOLD),
        ..Default::default()
    };
    StyledText::new(title.to_owned()).with_highlights(ranges.into_iter().map(|(a, b)| (a..b, style)))
}

/// Le titre et la ligne de méta (la raison à l'accent).
pub(super) fn texts(line: &OmniboxLine, top: bool, terms: &[String]) -> Div {
    let p = theme::palette();
    let mut meta: Vec<String> = line.meta.iter().map(said).collect();
    meta.retain(|part| !part.is_empty());
    let mut meta = meta.join(" · ");
    if let Some(tail) = &line.meta_tail {
        meta = format!("{meta} — {}", said(tail));
    }
    let reason = line.reason.as_ref().map(said);
    let meta_shown = !meta.is_empty();
    let title = div()
        .truncate()
        .text_size(px(if top { 17.0 } else { 14.0 }))
        .line_height(px(if top { 20.5 } else { 20.0 }))
        .font_weight(if top { WEIGHT_SEMIBOLD } else { theme::WEIGHT_NORMAL })
        .text_color(if top { p.text_primary } else { p.text_secondary })
        .child(marked(&line.title, terms, top));
    let sub = div()
        .mt(px(if top { 4.0 } else { 2.0 }))
        .flex()
        .truncate()
        .text_size(px(if top { 13.0 } else { 12.0 }))
        .line_height(px(if top { 19.5 } else { 16.0 }))
        .text_color(p.text_tertiary)
        .child(meta)
        .children(reason.clone().filter(|_| !top).map(|reason| {
            // Sans méta (une série à compléter), la raison seule, sans « · » devant.
            let reason = if meta_shown { format!(" · {reason}") } else { reason };
            div().text_color(p.accent).child(reason)
        }));
    let pill = reason.filter(|_| top).map(|reason| {
        div().flex().mt(px(8.0)).child(
            div()
                .px(px(10.0))
                .py(px(2.0))
                .rounded(theme::RADIUS_PILL)
                .bg(p.accent_soft)
                .text_size(px(11.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.accent)
                .child(reason),
        )
    });
    div().flex_1().min_w_0().child(title).child(sub).children(pill)
}
