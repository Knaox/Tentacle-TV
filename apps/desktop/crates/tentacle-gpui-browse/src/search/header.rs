//! L'EN-TÊTE des résultats : combien, en combien de temps, et les puces par type avec leurs nombres ; le
//! titre d'une section et son « Tout voir ».
use gpui::{App, Div, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::components::Chip;
use tentacle_gpui_kit::theme::{self, TextScaleExt, TitleSize, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, i18n, t};

use super::load::SearchFound;

/// Les onglets (`SEARCH_TABS`), dans leur ordre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchTab {
    #[default]
    All,
    Movies,
    Series,
    Collections,
    People,
    Episodes,
}

pub const TABS: [SearchTab; 6] = [
    SearchTab::All,
    SearchTab::Movies,
    SearchTab::Series,
    SearchTab::Collections,
    SearchTab::People,
    SearchTab::Episodes,
];

impl SearchTab {
    /// Son nom dans l'adresse (`?tab=`) et sa clé de texte (espace `search`).
    pub fn key(self) -> &'static str {
        match self {
            SearchTab::All => "all",
            SearchTab::Movies => "movies",
            SearchTab::Series => "series",
            SearchTab::Collections => "collections",
            SearchTab::People => "people",
            SearchTab::Episodes => "episodes",
        }
    }

    pub fn from_key(key: &str) -> Self {
        TABS.into_iter().find(|tab| tab.key() == key).unwrap_or_default()
    }
}

/// « 3 titres, trouvé en 4 ms », sous le champ.
pub fn status(found: Option<&SearchFound>) -> Div {
    let line = found.map(|found| {
        let count: i64 = found.totals.iter().take(3).flatten().sum();
        let titles = i18n::tr_with("search:countTitles", &[("count", count.to_string())]);
        match found.took_ms {
            Some(ms) => t!("mueDiscover:foundIn", titles = titles, ms = ms.max(1)),
            None => titles,
        }
    });
    div()
        .flex_none()
        .h(px(22.0))
        .text_size(px(14.5))
        .line_height(px(22.0))
        .text_color(theme::palette().text_tertiary)
        .children(line)
}

/// Les types en puces ; `count(type)` : le nombre à côté du nom (rien quand inconnu ou nul).
pub fn tabs(
    current: SearchTab,
    count: impl Fn(SearchTab) -> Option<i64>,
    on_tab: impl Fn(SearchTab, &mut App) + Clone + 'static,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .children(TABS.into_iter().map(|tab| {
            let pick = on_tab.clone();
            Chip::new(
                SharedString::from(format!("search.tab.{}", tab.key())),
                i18n::tr(&format!("search:{}", tab.key())),
            )
            .on(tab == current)
            .count(count(tab).unwrap_or_default().max(0) as usize)
            .on_click(move |_, _, cx| pick(tab, cx))
        }))
}

/// Le geste « Tout voir » d'une section, s'il y en a un.
pub type SeeAll = Option<Box<dyn Fn(&mut App)>>;

/// Le titre d'une section, seul (D3).
pub fn heading(text: String) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_scale(theme::title_at(TitleSize::D3, px(0.0)))
        .text_color(theme::palette().text_primary)
        .child(theme::title_text(text))
}

/// Le titre d'une section, son nombre, et « Tout voir » poussé à droite.
pub fn section_head(name: &str, title: String, count: Option<i64>, on_see_all: SeeAll) -> Div {
    let p = theme::palette();
    div()
        .mb(px(18.0))
        .flex()
        .items_end()
        .gap(px(14.0))
        .child(heading(title))
        .children(count.map(|count| {
            div()
                .flex_none()
                .text_size(px(14.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(count.to_string())
        }))
        .children(on_see_all.map(|see_all| {
            let id = SharedString::from(format!("{name}.seeAll"));
            div()
                .id(id.clone())
                .relative()
                .children(bench::probe(id))
                .ml_auto()
                .flex_none()
                .text_size(px(14.0))
                .line_height(px(22.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_secondary)
                .hover(|style| style.text_color(p.accent))
                .cursor_pointer()
                .on_click(move |_, _, cx| see_all(cx))
                .child(i18n::tr("search:seeAll"))
        }))
}
