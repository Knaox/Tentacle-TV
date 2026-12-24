//! Le BILAN de Mes favoris : quatre puces qui COMPTENT et FILTRENT. Films / Séries posent le type ; À
//! reprendre / Pas encore vus posent le statut de la barre. Chaque famille compte dans le périmètre de
//! l'autre (le moteur : `FavoritesTiles`) ; toucher une puce active la relâche ; à zéro, elle ne se touche pas.
use gpui::{App, ClickEvent, Div, WeakEntity, div, prelude::*, px};
use tentacle_client::{FavoritesTiles, LibraryBrowseGesture};
use tentacle_gpui_kit::components::Chip;
use tentacle_gpui_kit::{Icon, i18n};

use super::ListPage;

fn tile(name: &'static str, icons: (Icon, Icon), label: &str, count: usize, on: bool) -> Chip {
    Chip::new(name, i18n::tr(label))
        .icon(if on { icons.1 } else { icons.0 })
        .count(count)
        .on(on)
        .disabled(count == 0 && !on)
}

/// Les quatre puces, en tête de la barre.
pub(super) fn favorites_tiles(page: &WeakEntity<ListPage>, tiles: &FavoritesTiles, cx: &App) -> Div {
    let Some(shown) = page.upgrade() else {
        return div();
    };
    let query = shown.read(cx).query.clone();
    let kind = |name, icons, label, count, wanted: &'static str| {
        let page = page.clone();
        tile(name, icons, label, count, query.kind == wanted).on_click(move |_: &ClickEvent, _, cx| {
            let _ = page.update(cx, |page, cx| {
                let next = if page.query.kind == wanted { "all" } else { wanted };
                page.set_query(|query| query.kind = next, cx);
            });
        })
    };
    let status = |name, icons, label, count, wanted: &'static str| {
        let on = query.state.status_filter.as_deref() == Some(wanted);
        let page = page.clone();
        tile(name, icons, label, count, on).on_click(move |_: &ClickEvent, _, cx| {
            let Ok(bar) = page.read_with(cx, |page, _| page.bar.clone()) else {
                return;
            };
            let value = (!on).then(|| wanted.to_owned());
            // Le statut vit dans la barre : elle l'applique et l'émet, la page relit.
            bar.update(cx, |bar, cx| {
                bar.apply(vec![LibraryBrowseGesture::PickStatus { value }], cx);
            });
        })
    };
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .child(kind(
            "favorites.tile.movies",
            (Icon::FilmSlate, Icon::FilmSlateFill),
            "favorites:statMovies",
            tiles.movies,
            "Movie",
        ))
        .child(kind(
            "favorites.tile.series",
            (Icon::Television, Icon::TelevisionFill),
            "favorites:statSeries",
            tiles.series,
            "Series",
        ))
        .child(status(
            "favorites.tile.resume",
            (Icon::ClockCounterClockwise, Icon::ClockCounterClockwiseFill),
            "favorites:statResume",
            tiles.resume,
            "IsResumable",
        ))
        .child(status(
            "favorites.tile.unplayed",
            (Icon::EyeSlash, Icon::EyeSlashFill),
            "favorites:statUnplayed",
            tiles.not_played,
            "IsUnplayed",
        ))
}
