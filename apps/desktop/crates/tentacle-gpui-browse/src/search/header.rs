//! L'EN-TÊTE de la recherche — `SearchPageHeader.tsx` : le grand champ en pilule (52 de haut,
//! loupe, croix qui efface), puis, une saisie posée, les onglets par type et leurs nombres.
//! Écart : le repère de l'onglet retenu ne GLISSE pas d'un onglet à l'autre (`SlidingMarker`).
use gpui::{App, ClickEvent, Div, Entity, SharedString, Window, div, prelude::*, px};
use gpui_base::input::InputState;
use tentacle_gpui_kit::components::ThemedInput;
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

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

/// Le grand champ (`field field-pill`, `h-[52px] pl-5 pr-2`) ; la croix n'existe qu'avec une saisie.
pub fn field(
    input: &Entity<InputState>,
    filled: bool,
    on_clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let p = theme::palette();
    div()
        .children(bench::probe("search-field"))
        .flex()
        .items_center()
        .gap(px(12.0))
        .h(px(52.0))
        .pl(px(20.0))
        .pr(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_2)
        .border_1()
        .border_color(p.border_subtle)
        .text_size(px(17.0))
        .text_color(p.text_primary)
        .child(icon(Icon::MagnifyingGlass, px(20.0), p.text_tertiary))
        .child(div().flex_1().min_w_0().child(ThemedInput::new(input)))
        .children(filled.then(|| {
            div()
                .id("search.clear")
                .children(bench::probe("search.clear"))
                .flex_none()
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .hover(|style| style.bg(p.fill_soft))
                .cursor_pointer()
                .tooltip(tentacle_gpui_kit::cards::tip::text(i18n::tr("search:clear")))
                .on_click(on_clear)
                .child(icon(Icon::X, px(18.0), p.text_secondary))
        }))
}

/// Les onglets (`lg-seg`) ; `count(tab)` : le nombre à côté du libellé (rien quand inconnu ou nul).
pub fn tabs(
    current: SearchTab,
    count: impl Fn(SearchTab) -> Option<i64>,
    on_tab: impl Fn(SearchTab, &mut App) + Clone + 'static,
) -> Div {
    let p = theme::palette();
    let options = TABS.into_iter().map(|tab| {
        let selected = tab == current;
        let name = SharedString::from(format!("search.tab.{}", tab.key()));
        let pick = on_tab.clone();
        let option = div()
            .id(name.clone())
            .children(bench::probe(name))
            .flex()
            .flex_none()
            .items_center()
            .min_h(px(32.0))
            .px(px(14.0))
            .rounded(theme::RADIUS_PILL)
            .text_size(px(13.0))
            .line_height(px(19.5))
            .font_weight(WEIGHT_SEMIBOLD)
            .whitespace_nowrap()
            .cursor_pointer()
            .on_click(move |_, _, cx| pick(tab, cx))
            .child(i18n::tr(&format!("search:{}", tab.key())))
            .children(
                count(tab)
                    .filter(|count| *count > 0)
                    .map(|count| div().ml(px(6.0)).text_color(p.text_tertiary).child(count.to_string())),
            );
        if selected {
            option
                .bg(p.surface_4)
                .text_color(p.text_primary)
                .shadow(theme::box_shadow(theme::shadows().shadow_edge))
        } else {
            option
                .text_color(p.text_secondary)
                .hover(|style| style.text_color(p.text_primary))
        }
    });
    div().mt(px(16.0)).flex().child(
        div()
            .flex()
            .flex_none()
            .items_center()
            .p(px(3.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_2)
            .children(options),
    )
}

/// Le geste « Tout voir » d'une section, s'il y en a un.
pub type SeeAll = Option<Box<dyn Fn(&mut App)>>;

/// Le titre d'une section (`Section` : `text-heading-2`, le nombre en petit, « Tout voir »).
pub fn section_head(name: &'static str, title: String, count: Option<i64>, on_see_all: SeeAll) -> Div {
    let p = theme::palette();
    div()
        .mb(px(12.0))
        .min_h(px(32.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .items_baseline()
                .child(
                    div()
                        .text_scale(theme::HEADING_2)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .children(count.map(|count| {
                    div()
                        .ml(px(8.0))
                        .text_size(px(14.0))
                        .font_weight(theme::WEIGHT_MEDIUM)
                        .text_color(p.text_tertiary)
                        .child(count.to_string())
                })),
        )
        .children(on_see_all.map(|see_all| {
            div()
                .id(SharedString::from(format!("{name}.seeAll")))
                .children(bench::probe(SharedString::from(format!("{name}.seeAll"))))
                .mr(px(-8.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .h(px(32.0))
                .px(px(12.0))
                .rounded(theme::RADIUS_PILL)
                .text_size(px(13.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .hover(|style| style.bg(p.fill_soft))
                .cursor_pointer()
                .on_click(move |_, _, cx| see_all(cx))
                .child(i18n::tr("search:seeAll"))
                .child(icon(Icon::CaretRightBold, px(14.0), p.text_primary))
        }))
}
