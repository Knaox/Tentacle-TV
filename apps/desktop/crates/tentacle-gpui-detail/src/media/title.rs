//! LE BLOC TITRE — `DetailTitle.tsx`, `DetailTextColumn.tsx` : l'assise du texte, le surtitre (la
//! sorte du titre), le LOGO du titre quand Jellyfin en a un — le nom en texte sinon —, le titre
//! original, et le lien vers la série d'un épisode. Tout est posé sur le décor : jetons `on-media`.
use gpui::{AnyElement, Corners, Div, Rgba, div, linear_color_stop, linear_gradient, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::theme::{self, TextScaleExt, ThemeMode};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use super::StageArt;
use super::geometry::Geometry;
use super::stage::Lines;
use crate::paint::art::{self, Fit};
use crate::text::{Face, tracked, tracked_lines};

/// Dans la colonne, le texte « secondaire » posé sur média passe de 80 à 90 % de blanc
/// (`.detail-text-column { --on-media-secondary: rgba(255, 255, 255, 0.9) }`).
pub fn secondary() -> Rgba {
    theme::hex_alpha(0xFFFFFF, 0.9)
}

/// `.detail-text-scrim` : l'assise du texte, PLEINE LARGEUR, du bas de la scène jusqu'à 120 px
/// au-dessus du bloc — une montée sur 220 px, une extinction sur les 56 derniers. Chaque tronçon
/// est un dégradé à deux arrêts : la somme EST le dégradé du CSS.
pub fn text_scrim(geometry: &Geometry) -> Div {
    // `--detail-text-scrim-alpha`.
    let alpha = if geometry.light { 0.54 } else { 0.52 };
    let veil = |part: f32| theme::scrim_media(alpha * part);
    let band = |from: f32, to: f32| {
        div().absolute().left_0().right_0().bg(linear_gradient(
            180.0,
            linear_color_stop(veil(from), 0.0),
            linear_color_stop(veil(to), 1.0),
        ))
    };
    div()
        .absolute()
        .top(px(-120.0))
        .left_0()
        .right_0()
        .bottom_0()
        .child(band(0.0, 0.16).top_0().h(px(55.0)))
        .child(band(0.16, 0.5).top(px(55.0)).h(px(55.0)))
        .child(band(0.5, 0.84).top(px(110.0)).h(px(55.0)))
        .child(band(0.84, 1.0).top(px(165.0)).h(px(55.0)))
        .child(band(1.0, 1.0).top(px(220.0)).bottom(px(56.0)))
        .child(band(1.0, 0.5).bottom(px(28.0)).h(px(28.0)))
        .child(band(0.5, 0.0).bottom_0().h(px(28.0)))
}

/// Le surtitre : ce qu'on regarde (`KIND_KEYS`).
pub fn kicker(view: &FicheView, collection_count: Option<usize>, lines: &mut Lines) -> Option<AnyElement> {
    let key = match view.kind.as_str() {
        "Movie" => "media:kindMovie",
        "Series" => "media:kindSeries",
        "Episode" => "media:kindEpisode",
        "Season" => "media:kindSeason",
        "BoxSet" => "media:kindCollection",
        _ => return None,
    };
    // `text-xs font-semibold uppercase tracking-[0.06em]` : 12 / 16, 0,72 px d'interlettrage.
    let face = Face::text(12.0, 16.0, theme::WEIGHT_SEMIBOLD, 0.72, secondary());
    // Une collection dit aussi combien de titres elle tient (`collectionTitles`).
    let mut label = i18n::tr(key);
    if view.kind == "BoxSet"
        && let Some(count) = collection_count.filter(|count| *count > 0)
    {
        label = format!("{label} · {}", t!("media:collectionTitles", count = count));
    }
    let line = tracked(&label.to_uppercase(), face).mb(px(12.0));
    Some(lines.rise("detail-kicker", line))
}

/// La largeur de la colonne de texte : ce que la rangée laisse à côté de l'affiche (`max-w-4xl`).
pub(super) fn column_width(view: &FicheView, geometry: &Geometry) -> f32 {
    let poster = if view.poster_wide {
        geometry.episode_width
    } else {
        geometry.poster_width
    };
    let beside = poster.map_or(0.0, |width| width + geometry.gap);
    (geometry.width - 2.0 * geometry.padding_x - beside).clamp(0.0, 896.0)
}

/// Le logo du titre, sinon son nom (`h1`).
pub fn title(view: &FicheView, stage_art: &StageArt, geometry: &Geometry, lines: &mut Lines) -> Option<AnyElement> {
    let p = theme::palette_of(ThemeMode::Dark);
    if let Some((image, aspect)) = stage_art.logo.image().zip(stage_art.logo.aspect())
        && let Some(url) = view.logo_url.clone()
    {
        // `block w-[92%] max-w-[36rem]` ; l'image : `h-auto w-auto max-w-full max-h-*`, calée à gauche.
        let box_width = (column_width(view, geometry) * 0.92).min(576.0);
        let height = geometry.logo_max_height.min(box_width / aspect);
        let logo = div().relative().w(px(box_width)).h(px(height)).child(art::painted(
            image.clone(),
            url,
            Fit::ContainLeft,
            Corners::default(),
        ));
        return Some(lines.rise("detail-logo", logo));
    }
    // Tant que le logo n'est pas là, le NOM en texte : jamais une fiche sans titre.
    let scale = if geometry.xl {
        // `xl:text-[4.25rem] xl:font-[780] xl:leading-[0.97] xl:tracking-[-0.035em]`.
        theme::TextScale {
            size: px(68.0),
            line_height: px(68.0 * 0.97),
            weight: Some(theme::WEIGHT_780),
            display: true,
            tracking_em: -0.035,
        }
    } else if geometry.md {
        theme::DISPLAY_2
    } else {
        theme::DISPLAY_3
    };
    // `max-w-3xl line-clamp-3`, coupé aux mots.
    let width = column_width(view, geometry).min(768.0);
    let name = tracked_lines(&view.name, Face::scale(scale, p.on_media_primary), width, 3);
    Some(lines.rise("detail-name", name))
}

pub fn original_title(view: &FicheView, lines: &mut Lines) -> Option<AnyElement> {
    let original = view.original_title.clone()?;
    let line = div()
        .mt(px(8.0))
        .text_scale(theme::TEXT_SM)
        .text_color(secondary())
        .child(original);
    Some(lines.rise("detail-original", line))
}

/// Un épisode : « Série — S1E2 », qui ouvre la fiche de la série.
pub fn series_link(view: &FicheView, lines: &mut Lines) -> Option<AnyElement> {
    if view.kind != "Episode" {
        return None;
    }
    let (series_id, series_name) = (view.series_id.clone()?, view.series_name.clone()?);
    let p = theme::palette_of(ThemeMode::Dark);
    // « Série — S1E2 » : les numéros nus, comme le web (`S{ParentIndexNumber}E{IndexNumber}`).
    let label = match (view.season_number, view.episode_number) {
        (Some(season), Some(episode)) => format!("{series_name} — S{season}E{episode}"),
        _ => series_name,
    };
    let link = div()
        .id("detail.series")
        .mt(px(6.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .py(px(4.0))
        .text_scale(theme::TEXT_LG)
        .font_weight(theme::WEIGHT_MEDIUM)
        .text_color(secondary())
        .cursor_pointer()
        .hover(|style| style.text_color(p.on_media_primary))
        // `title={t("common:goToSeries")}` (H-6).
        .tooltip(tentacle_gpui_kit::components::tip(i18n::tr("common:goToSeries")))
        .child(label)
        .child(icon(Icon::CaretRight, px(16.0), secondary()))
        .on_click(move |_, _, cx| route::navigate(format!("/media/{series_id}").as_str(), cx));
    Some(lines.rise("detail-series", link))
}
