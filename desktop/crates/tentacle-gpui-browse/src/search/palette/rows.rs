//! LES OPTIONS de la palette — `OmniboxList`, `OmniboxRows`, `OmniboxTopHit`, `OmniboxChips` :
//! une section par groupe (titre en capitales, « Effacer » des récentes, nombre total quand il
//! dépasse ce qui est montré), puis ses rangées (52 de haut ; l'active sur `--fill-soft`, son trait
//! d'accent à gauche, « ↵ » à droite) — ou ses puces (genres, studios). Le survol rend une option
//! active ; le clic l'ouvre. Le texte vient tout écrit du moteur (`OmniboxLine`).
//!
//! Écart : les mots cherchés ne sont pas surlignés (`HighlightedText`).
use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_client::{OmniboxSection, OmniboxTarget, SearchText};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use super::Palette;

/// Un texte du moteur, traduit.
pub fn said(text: &SearchText) -> String {
    match (&text.key, &text.text) {
        (Some(key), _) => {
            let params: Vec<(&str, String)> = text.params.iter().map(|p| (p.name.as_str(), p.value.clone())).collect();
            i18n::tr_with(key, &params)
        }
        (None, Some(text)) => text.clone(),
        _ => String::new(),
    }
}

fn section_title(section: OmniboxSection) -> Option<&'static str> {
    Some(match section {
        OmniboxSection::Top => "search:topResult",
        OmniboxSection::Movies => "search:movies",
        OmniboxSection::Series => "search:series",
        OmniboxSection::Collections => "search:collections",
        OmniboxSection::People => "search:people",
        OmniboxSection::Episodes => "search:episodes",
        // « À demander » : le nom de la rangée des téléviseurs, dans l'espace des demandes.
        OmniboxSection::Missing => "requests:searchRow",
        // Hors bibliothèque : le nom que l'extension a choisi (`head_of`).
        OmniboxSection::External => return None,
        OmniboxSection::Facets => "search:facets",
        OmniboxSection::Recent => "search:recent",
        OmniboxSection::Resume => "search:continueWatching",
        OmniboxSection::Genres => "search:browseGenres",
        OmniboxSection::All => return None,
    })
}

impl Palette {
    /// Les sections, dans l'ordre du moteur.
    pub(super) fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let Some(shown) = self.shown.clone() else {
            return div().into_any_element();
        };
        let mut out = div().flex().flex_col();
        let mut index = 0;
        while index < shown.options.len() {
            let section = shown.options[index].section;
            // Un groupe par section — et, hors bibliothèque, un par extension (`groupBySection`).
            let group = shown.options[index].group.clone();
            let end = (index..shown.options.len())
                .find(|&at| shown.options[at].section != section || shown.options[at].group != group)
                .unwrap_or(shown.options.len());
            let total = match section {
                OmniboxSection::Movies => shown.totals[0],
                OmniboxSection::Series => shown.totals[1],
                OmniboxSection::Collections => shown.totals[2],
                OmniboxSection::People => shown.totals[3],
                _ => None,
            }
            .filter(|total| *total as usize > end - index);
            // Hors bibliothèque : le nom choisi par l'extension, puis « via <son nom> » en casse normale.
            let (title, via) = match &shown.options[index].target {
                OmniboxTarget::External { provider, .. } => (
                    Some(provider.label.clone()),
                    Some(i18n::tr_with("search:externalBy", &[("name", provider.source.clone())])),
                ),
                _ => (section_title(section).map(i18n::tr), None),
            };
            let head = title.map(|title| {
                let clear = (section == OmniboxSection::Recent).then(|| {
                    div()
                        .id("palette.clearRecent")
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .font_weight(WEIGHT_MEDIUM)
                        .text_color(p.text_tertiary)
                        .hover(|style| style.text_color(p.text_primary))
                        .on_click(cx.listener(|palette, _: &gpui::ClickEvent, _, cx| palette.forget(None, cx)))
                        .child(i18n::tr("search:clearRecent"))
                });
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(12.0))
                    .pt(px(10.0))
                    .pb(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .text_size(px(11.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_quaternary)
                            .child(title.to_uppercase())
                            .children(via.map(|via| div().ml(px(6.0)).font_weight(WEIGHT_MEDIUM).child(via))),
                    )
                    .children(clear)
                    .children(total.map(|total| {
                        div()
                            .text_size(px(11.0))
                            .text_color(p.text_quaternary)
                            .child((total as i64).to_string())
                    }))
            });
            let chips = matches!(section, OmniboxSection::Facets | OmniboxSection::Genres);
            let rows: Vec<AnyElement> = (index..end)
                .map(|at| self.row(at, section, &shown.lines[at], cx))
                .collect();
            let body = if chips {
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .px(px(12.0))
                    .pb(px(4.0))
                    .children(rows)
            } else {
                div().flex().flex_col().gap(px(2.0)).children(rows)
            };
            out = out.child(
                div()
                    .mt(px(if index == 0 { 0.0 } else { 6.0 }))
                    .children(head)
                    .child(body),
            );
            index = end;
        }
        out.into_any_element()
    }
}
