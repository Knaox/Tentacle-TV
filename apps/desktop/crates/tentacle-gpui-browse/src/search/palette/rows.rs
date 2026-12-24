//! LES SECTIONS de la palette, dans l'ordre de l'écran (`order`) : le premier résultat ouvre la feuille sans
//! titre — sa taille le dit —, les autres groupes ont un intertitre discret, avec leur nombre total quand il
//! dépasse ce qui est montré ; les récentes, les genres et les studios sont des puces.
use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_client::{OmniboxSection, OmniboxTarget, SearchText};
use tentacle_gpui_kit::components::cap;
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};

use super::{Palette, order};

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
        // Le premier résultat, « Tous les résultats » : ils se passent d'un titre.
        OmniboxSection::Top | OmniboxSection::All => return None,
    })
}

impl Palette {
    /// Les sections, dans l'ordre de l'écran.
    pub(super) fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = &self.shown else {
            return div().into_any_element();
        };
        let hero = order::has_hero(shown);
        let mut out = div().flex().flex_col();
        let mut index = 0;
        while index < shown.options.len() {
            let section = shown.options[index].section;
            // Un groupe par section — et, hors bibliothèque, un par extension (`groupBySection`).
            let group = &shown.options[index].group;
            let end = (index..shown.options.len())
                .find(|&at| shown.options[at].section != section || &shown.options[at].group != group)
                .unwrap_or(shown.options.len());
            let total = match section {
                OmniboxSection::Movies => shown.totals[0],
                OmniboxSection::Series => shown.totals[1],
                OmniboxSection::Collections => shown.totals[2],
                OmniboxSection::People => shown.totals[3],
                _ => None,
            }
            .filter(|total| *total as usize > end - index);
            // Hors bibliothèque : le nom choisi par l'extension, puis « via <son nom> ».
            let title = match &shown.options[index].target {
                OmniboxTarget::External { provider, .. } => Some(format!(
                    "{} {}",
                    provider.label,
                    i18n::tr_with("search:externalBy", &[("name", provider.source.clone())])
                )),
                _ => section_title(section).map(i18n::tr),
            };
            let head = title
                .filter(|_| !(hero && index == 0))
                .map(|title| self.section_head(section, title, total, cx));
            let rows: Vec<AnyElement> = (index..end)
                .map(|at| {
                    let (option, line) = (&shown.options[at], &shown.lines[at]);
                    self.row(at, (section, &option.target), line, cx)
                })
                .collect();
            let body = if order::in_chips(section) {
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .px(px(12.0))
                    .pb(px(8.0))
                    .children(rows)
            } else {
                div().flex().flex_col().children(rows)
            };
            out = out.child(div().children(head).child(body));
            index = end;
        }
        out.into_any_element()
    }

    /// L'intertitre d'une section : son nom, « Effacer » des récentes, son nombre.
    fn section_head(
        &self,
        section: OmniboxSection,
        title: String,
        total: Option<f64>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let clear = (section == OmniboxSection::Recent).then(|| {
            div()
                .id("palette.clearRecent")
                .cursor_pointer()
                .text_size(px(12.0))
                .line_height(px(18.0))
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
            .pt(px(12.0))
            .pb(px(6.0))
            .child(cap(title))
            .children(clear)
            .children(total.map(|total| cap((total as i64).to_string())))
            .into_any_element()
    }
}
