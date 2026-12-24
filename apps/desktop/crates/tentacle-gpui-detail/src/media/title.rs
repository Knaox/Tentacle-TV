//! LE BLOC TITRE : le logo du film, ou son titre géant (D0), qui rapetisse avant de se couper ; au-dessus, le
//! logo de la série d'un épisode, ou la sorte du titre ; dessous, le titre original et la série d'un épisode.
use gpui::{AnyElement, App, Empty, Window, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::components::{TitleSize, tip, title as big_title};
use tentacle_gpui_kit::theme::{self, Scope, WEIGHT_650, WEIGHT_SEMIBOLD, in_scope};
use tentacle_gpui_kit::title_logo::{FilmTitle, film_title};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use super::geometry::Geometry;
use super::stage::Lines;

/// Le corps du logo d'une série, au-dessus du nom d'un épisode ou d'une saison ; et sa hauteur au plus.
const SERIES_LOGO: (f32, f32) = (52.0, 64.0);

/// Un épisode, une saison, une collection : on le dit. Un film ou une série se reconnaît.
fn sort(view: &FicheView, collection_count: Option<usize>) -> Option<String> {
    let key = match view.kind.as_str() {
        "Episode" => "media:kindEpisode",
        "Season" => "media:kindSeason",
        "BoxSet" => "media:kindCollection",
        _ => return None,
    };
    let label = i18n::tr(key);
    // Une collection dit aussi combien de titres elle tient.
    Some(
        match collection_count.filter(|count| view.kind == "BoxSet" && *count > 0) {
            Some(count) => format!("{label}, {}", t!("media:collectionTitles", count = count)),
            None => label,
        },
    )
}

/// Au-dessus du titre : le logo de la série d'un épisode ou d'une saison ; sans lui, la sorte du titre.
pub fn kicker(view: &FicheView, collection_count: Option<usize>, lines: &mut Lines) -> Option<AnyElement> {
    let written = div()
        .text_size(px(15.0))
        .line_height(px(22.0))
        .font_weight(WEIGHT_650)
        .text_color(theme::palette().accent)
        .child(sort(view, collection_count)?);
    let line = match (view.kind.as_str(), &view.series_name) {
        ("Episode" | "Season", Some(series)) => {
            let (points, height) = SERIES_LOGO;
            film_title("detail.series", series.clone(), view.logo_url.as_deref(), written)
                .like(TitleSize::D3)
                .points(px(points))
                .max_height(px(height))
                .into_any_element()
        }
        _ => written.into_any_element(),
    };
    Some(lines.rise("detail-kicker", div().mb(px(12.0)).child(line)))
}

/// La place d'un titre dans la scène d'une image large.
pub fn room(geometry: &Geometry) -> f32 {
    geometry.content().min(1000.0)
}

/// Le titre géant : le logo du film ou de la série quand il en a un, sinon son nom écrit.
pub fn title(name: &str, logo: Option<&str>, room: f32, window: &Window) -> FilmTitle {
    let letters = name.chars().count();
    let written = big_title(name.to_owned(), TitleSize::D0)
        .max_width(px(room))
        .lines(if letters > 34 { 3 } else { 2 });
    // Au-delà de seize lettres, un titre part plus petit (`clamp(54px, 8vw, 132px)`).
    let written = if letters > 16 {
        written.points(window.viewport_size().width.max(px(675.0)).min(px(1650.0)) * 0.08)
    } else {
        written
    };
    let written = div().text_color(theme::palette().text_primary).child(written);
    film_title("detail", name.to_owned(), logo, written).room(px(room))
}

/// Demande d'avance le logo d'une fiche qu'on vise, à la taille où sa scène le montrera.
pub(crate) fn warm(view: &FicheView, window: &Window, cx: &mut App) {
    let room = room(&Geometry::of(window));
    // Une image fait la scène : elle est sombre (`stage`), le logo se compose pour elle.
    let dark = view.backdrop_url.is_some() || view.poster_url.is_some();
    let mut ask = || {
        film_title("detail", view.name.clone(), own_logo(view), Empty)
            .room(px(room))
            .warm(window, cx)
    };
    if dark { in_scope(Scope::Dark, ask) } else { ask() }
}

/// Le logo du TITRE, pas celui qu'un épisode ou une saison emprunte à sa série.
pub fn own_logo(view: &FicheView) -> Option<&str> {
    (view.logo_url.as_deref()).filter(|url| is_of(url, &view.id))
}

/// Cette image est-elle à ce titre ?
pub fn is_of(url: &str, id: &str) -> bool {
    url.contains(&format!("/Items/{id}/"))
}

pub fn original_title(view: &FicheView, lines: &mut Lines) -> Option<AnyElement> {
    let original = view.original_title.clone().filter(|original| *original != view.name)?;
    let line = div()
        .mt(px(10.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(theme::palette().text_secondary)
        .child(original);
    Some(lines.rise("detail-original", line))
}

/// Un épisode : « Série — S1E2 », qui ouvre la fiche de la série.
pub fn series_link(view: &FicheView, lines: &mut Lines) -> Option<AnyElement> {
    if view.kind != "Episode" {
        return None;
    }
    let (series_id, series_name) = (view.series_id.clone()?, view.series_name.clone()?);
    let p = theme::palette();
    let label = match (view.season_number, view.episode_number) {
        (Some(season), Some(episode)) => format!("{series_name} — S{season}E{episode}"),
        _ => series_name,
    };
    let link = div()
        .id("detail.series")
        .mt(px(10.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .py(px(4.0))
        .text_size(px(18.0))
        .line_height(px(26.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(p.text_secondary)
        .cursor_pointer()
        .hover(move |style| style.text_color(p.accent))
        .tooltip(tip(i18n::tr("common:goToSeries")))
        .child(label)
        .child(icon(Icon::CaretRight, px(16.0), p.text_secondary))
        .on_click(move |_, _, cx| route::navigate(format!("/media/{series_id}").as_str(), cx));
    Some(lines.rise("detail-series", link))
}
