//! Ce qui est POSÉ, un par un (`LibraryActiveFilterPills`, sous la rangée) : genres, plateformes,
//! années, note, favoris, visionnage — chaque puce se retire seule, puis « Tout effacer ». On lit
//! d'un regard pourquoi la grille est plus courte. Rien de posé : pas de rangée.
//!
//! Écart : les langues (audio, sous-titres) n'ont pas encore leur puce.
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::LibraryBrowseGesture;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::BrowseBar;

impl BrowseBar {
    /// Une puce posée (`chip chip-accent h-7`) et sa croix (20, ronde) qui lève le filtre.
    fn pill(&self, name: SharedString, label: String, gesture: LibraryBrowseGesture, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let hover = gpui::Rgba { a: 0.2, ..p.accent };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .h(px(28.0))
            .pl(px(10.0))
            .pr(px(4.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.accent_soft)
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.accent)
            .child(label)
            .child(
                div()
                    .id(name.clone())
                    .children(bench::probe(name))
                    .size(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .on_click(self.gesture(gesture, cx))
                    .child(icon(Icon::XBold, px(11.0), p.accent)),
            )
    }

    /// La rangée, ou rien quand aucun filtre n'est posé.
    pub(super) fn active_pills(&self, cx: &mut Context<Self>) -> Option<Div> {
        let state = self.state.clone();
        let mut pills: Vec<Div> = Vec::new();
        for id in &state.genre_ids {
            if let Some(genre) = self.genres.iter().find(|genre| &genre.id == id) {
                let gesture = LibraryBrowseGesture::ToggleGenre { id: id.clone() };
                pills.push(self.pill(
                    format!("library.active.genre.{id}").into(),
                    genre.name.clone(),
                    gesture,
                    cx,
                ));
            }
        }
        for id in &state.platform_ids {
            if let Some(platform) = self.platforms.iter().find(|platform| platform.id == *id) {
                let gesture = LibraryBrowseGesture::TogglePlatform { id: *id };
                pills.push(self.pill(
                    format!("library.active.platform.{id}").into(),
                    platform.name.clone(),
                    gesture,
                    cx,
                ));
            }
        }
        if state.year_from.is_some() || state.year_to.is_some() {
            let shown = |year: Option<i64>| year.map_or_else(|| "…".to_owned(), |year| year.to_string());
            let label = format!("{} — {}", shown(state.year_from), shown(state.year_to));
            pills.push(self.pill(
                "library.active.years".into(),
                label,
                LibraryBrowseGesture::ClearYears,
                cx,
            ));
        }
        if let Some(rating) = state.rating_min {
            let label = format!("★ {rating:.1}+");
            pills.push(self.pill(
                "library.active.rating".into(),
                label,
                LibraryBrowseGesture::ClearRating,
                cx,
            ));
        }
        if self.options.show_favorite && state.is_favorite {
            let label = i18n::tr("common:favorites");
            pills.push(self.pill(
                "library.active.favorite".into(),
                label,
                LibraryBrowseGesture::ToggleFavorite,
                cx,
            ));
        }
        let status_shown = self.options.show_status && self.segment.is_none();
        if let Some(status) = state
            .status_filter
            .as_deref()
            .filter(|status| status_shown && !status.is_empty())
        {
            let label = i18n::tr(if status == "IsUnplayed" {
                "common:unwatched"
            } else {
                "common:inProgress"
            });
            let gesture = LibraryBrowseGesture::PickStatus { value: None };
            pills.push(self.pill("library.active.status".into(), label, gesture, cx));
        }
        // Une recherche ou un filtre : combien de titres il en reste, et pourquoi.
        let searched = !state.search.trim().is_empty();
        let narrowed = self.narrowed && !pills.is_empty();
        if !narrowed && !searched {
            return None;
        }
        let count = (self.total).map(|total| i18n::tr_with("common:resultCount", &[("count", total.to_string())]));
        Some(
            div()
                .mt(px(14.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .mr(px(8.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(theme::palette().text_secondary)
                        .children(count),
                )
                .children(pills)
                .children(narrowed.then(|| {
                    Button::new("library.active.clear", i18n::tr("library:clearAll"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .on_click(self.gesture(LibraryBrowseGesture::Reset, cx))
                })),
        )
    }
}
