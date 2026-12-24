//! LE BLOC TITRE : le titre géant du film (D0), qui rapetisse avant de se couper ; au-dessus, la sorte
//! du titre quand ce n'est ni un film ni une série ; dessous, le titre original et la série d'un épisode.
use gpui::{AnyElement, Corners, Div, Window, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::components::{TitleSize, tip, title as big_title};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use super::stage::Lines;
use crate::paint::art::{self, Art, Fit};

/// Un épisode, une saison, une collection : on le dit. Un film ou une série se reconnaît.
pub fn kicker(view: &FicheView, collection_count: Option<usize>, lines: &mut Lines) -> Option<AnyElement> {
    let key = match view.kind.as_str() {
        "Episode" => "media:kindEpisode",
        "Season" => "media:kindSeason",
        "BoxSet" => "media:kindCollection",
        _ => return None,
    };
    let mut label = i18n::tr(key);
    // Une collection dit aussi combien de titres elle tient.
    if view.kind == "BoxSet"
        && let Some(count) = collection_count.filter(|count| *count > 0)
    {
        label = format!("{label}, {}", t!("media:collectionTitles", count = count));
    }
    let line = div()
        .mb(px(12.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .font_weight(WEIGHT_650)
        .text_color(theme::palette().accent)
        .child(label);
    Some(lines.rise("detail-kicker", line))
}

/// Le LOGO du titre à la place de son nom écrit, quand Jellyfin en a un. La maquette écrit le titre partout
/// (décision du 23/12) ; un seul mot à changer pour y revenir.
pub const LOGO: bool = false;
const LOGO_BOX: (f32, f32) = (576.0, 176.0);

/// Le titre géant ; son logo si `LOGO`.
pub fn title(view: &FicheView, (logo, room): (&Art, f32), window: &Window, lines: &mut Lines) -> AnyElement {
    if let Some(((image, aspect), url)) = (logo.image().zip(logo.aspect())).zip(view.logo_url.clone()) {
        let width = room.min(LOGO_BOX.0);
        let drawn = art::painted(image.clone(), url, Fit::ContainLeft, Corners::default());
        let logo = div()
            .relative()
            .w(px(width))
            .h(px(LOGO_BOX.1.min(width / aspect)))
            .child(drawn);
        return lines.rise("detail-logo", logo);
    }
    lines.title(written(&view.name, room, window))
}

/// Le titre écrit, dans la place `room`.
pub fn written(name: &str, room: f32, window: &Window) -> Div {
    let letters = name.chars().count();
    let name = big_title(name.to_owned(), TitleSize::D0)
        .max_width(px(room))
        .lines(if letters > 34 { 3 } else { 2 });
    // Au-delà de seize lettres, un titre part plus petit (`clamp(54px, 8vw, 132px)`).
    let name = if letters > 16 {
        name.points(window.viewport_size().width.max(px(675.0)).min(px(1650.0)) * 0.08)
    } else {
        name
    };
    div().text_color(theme::palette().text_primary).child(name)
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
