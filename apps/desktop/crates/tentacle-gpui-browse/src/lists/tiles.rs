//! Le BILAN de Mes favoris — `FavoritesOverview` du web : quatre tuiles qui COMPTENT et
//! FILTRENT. Films / Séries posent le type ; À reprendre / Pas encore vus posent le statut de la
//! barre. Chaque famille compte dans le périmètre de l'autre (le moteur : `FavoritesTiles`) ;
//! toucher une tuile active la relâche ; une tuile à zéro, inactive, ne se touche pas.
use gpui::{Context, Div, SharedString, Stateful, div, prelude::*, px};
use tentacle_client::{FavoritesTiles, LibraryBrowseGesture};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::ListPage;

/// Une tuile (`.ui-tile`) : la pastille d'icône, le compte, le libellé.
fn tile(name: &'static str, icons: (Icon, Icon), label: &str, count: usize, active: bool) -> Stateful<Div> {
    let p = theme::palette();
    let disabled = count == 0 && !active;
    let id = SharedString::from(name);
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .flex()
        .flex_1()
        .items_center()
        .gap(px(12.0))
        .min_h(px(64.0))
        .px(px(16.0))
        .py(px(12.0))
        .rounded(theme::RADIUS_LG)
        .bg(if active { p.accent_soft } else { p.surface_1 })
        .when(active, |tile| tile.border_1().border_color(p.accent))
        .when(disabled, |tile| tile.opacity(0.45))
        .when(!disabled, |tile| tile.cursor_pointer())
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(36.0))
                .rounded(theme::RADIUS_MD)
                .bg(if active { p.accent } else { p.fill_soft })
                .child(icon(
                    if active { icons.1 } else { icons.0 },
                    px(18.0),
                    if active {
                        theme::hex_alpha(0xFFFFFF, 1.0)
                    } else {
                        p.text_secondary
                    },
                )),
        )
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .font_family(theme::FONT_DISPLAY)
                        .text_size(px(20.0))
                        .line_height(px(20.0))
                        .font_weight(WEIGHT_BOLD)
                        .text_color(p.text_primary)
                        .child(count.to_string()),
                )
                .child(
                    div()
                        .mt(px(4.0))
                        .truncate()
                        .text_size(px(12.0))
                        .font_weight(WEIGHT_MEDIUM)
                        .text_color(if active { p.accent } else { p.text_tertiary })
                        .child(i18n::tr(label)),
                ),
        )
}

impl ListPage {
    /// Les quatre tuiles, sous le panneau d'outils.
    pub(super) fn favorites_tiles(&self, tiles: &FavoritesTiles, cx: &mut Context<Self>) -> Div {
        let kind = self.query.kind;
        let status = self.query.state.status_filter.clone();
        let status_on = |value: &str| status.as_deref() == Some(value);
        let type_tile = |name, icons, label, count, wanted: &'static str, cx: &mut Context<Self>| {
            tile(name, icons, label, count, kind == wanted).on_click(cx.listener(move |page, _, _, cx| {
                let next = if page.query.kind == wanted { "all" } else { wanted };
                page.set_query(|query| query.kind = next, cx);
            }))
        };
        let status_tile = |name, icons, label, count, wanted: &'static str, cx: &mut Context<Self>| {
            tile(name, icons, label, count, status_on(wanted)).on_click(cx.listener(move |page, _, _, cx| {
                let on = page.query.state.status_filter.as_deref() == Some(wanted);
                let value = (!on).then(|| wanted.to_owned());
                // Le statut vit dans la barre : elle l'applique et l'émet, la page relit.
                page.bar.update(cx, |bar, cx| {
                    bar.apply(vec![LibraryBrowseGesture::PickStatus { value }], cx)
                });
            }))
        };
        div()
            .mb(px(24.0))
            .flex()
            .gap(px(12.0))
            .child(type_tile(
                "favorites.tile.movies",
                (Icon::FilmSlate, Icon::FilmSlateFill),
                "favorites:statMovies",
                tiles.movies,
                "Movie",
                cx,
            ))
            .child(type_tile(
                "favorites.tile.series",
                (Icon::Television, Icon::TelevisionFill),
                "favorites:statSeries",
                tiles.series,
                "Series",
                cx,
            ))
            .child(status_tile(
                "favorites.tile.resume",
                (Icon::ClockCounterClockwise, Icon::ClockCounterClockwiseFill),
                "favorites:statResume",
                tiles.resume,
                "IsResumable",
                cx,
            ))
            .child(status_tile(
                "favorites.tile.unplayed",
                (Icon::EyeSlash, Icon::EyeSlashFill),
                "favorites:statUnplayed",
                tiles.not_played,
                "IsUnplayed",
                cx,
            ))
    }
}
