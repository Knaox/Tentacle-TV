//! LE VISUEL d'en-tête — `DetailPoster.tsx` : l'affiche 2:3 d'un film, d'une série, d'une collection ;
//! la vignette 16:9 d'un épisode, sur une colonne plus large. Aligné sur le BAS du bloc titre, la
//! ligne des actions. Une seule ombre portée ; au survol, le coin « agrandir ».
use gpui::{AnyElement, Bounds, BoxShadow, Corners, Pixels, div, point, prelude::*, px, size};
use tentacle_client::FicheView;
use tentacle_gpui_kit::icons::logo;
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{Icon, icon};

use super::StageArt;
use super::arrival::Cascade;
use super::facts::meta_chip;
use super::geometry::Geometry;
use crate::paint::art::{self, Fit};

/// `rounded-tile`.
const RADIUS: f32 = 16.0;

/// La taille du visuel : l'affiche 2:3, ou la vignette 16:9 d'un épisode ; rien sous 640 de large.
fn frame_size(view: &FicheView, geometry: &Geometry) -> Option<(f32, f32)> {
    if view.poster_wide {
        geometry.episode_width.map(|width| (width, width * 9.0 / 16.0))
    } else {
        geometry.poster_width.map(|width| (width, width * 1.5))
    }
}

/// La place de l'affiche dans la page (la cible du vol) : calée en bas à gauche du bloc titre.
pub fn target(view: &FicheView, geometry: &Geometry) -> Option<Bounds<Pixels>> {
    let (width, height) = frame_size(view, geometry)?;
    Some(Bounds::new(
        point(
            px(geometry.padding_x),
            px(geometry.stage_min_height - geometry.padding_bottom - height),
        ),
        size(px(width), px(height)),
    ))
}

/// `concealed` : le visuel de la carte est EN VOL vers cette place — l'affiche ne se montre qu'une
/// fois qu'il s'est posé.
pub fn poster(
    view: &FicheView,
    stage_art: &StageArt,
    geometry: &Geometry,
    (cascade, concealed): (Cascade, bool),
    open: Option<super::stage::OpenImages>,
) -> Option<AnyElement> {
    let p = theme::palette();
    let on_media = theme::palette_of(ThemeMode::Dark);
    let (width, height) = frame_size(view, geometry)?;
    let image = stage_art
        .poster
        .image()
        .zip(view.poster_url.clone())
        .map(|(image, url)| {
            art::painted(
                image.clone(),
                url,
                Fit::Cover {
                    focus_x: 0.5,
                    focus_y: 0.5,
                },
                Corners::all(px(RADIUS)),
            )
        });
    // Le coin « agrandir » : `right-2 top-2 h-9 w-9 rounded-pill bg-[rgba(scrim, 0.6)]`, montré au survol.
    let expand = div()
        .absolute()
        .top(px(8.0))
        .right(px(8.0))
        .size(px(36.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(theme::scrim_media(0.6))
        .invisible()
        // Le coin ne paraît qu'avec la visionneuse (pas encore portée).
        .when(open.is_some(), |corner| {
            corner.group_hover("detail-poster", |style| style.visible())
        })
        .child(icon(Icon::ArrowsOutSimple, px(16.0), on_media.on_media_primary));
    // La qualité et les langues sur le visuel, comme sur les vignettes (`CardMetaOverlay` : `left-1.5 top-1.5 gap-1`).
    let meta = &view.meta;
    let chips = (!meta.poster_chips.is_empty() || meta.languages.is_some()).then(|| {
        div()
            .absolute()
            .top(px(6.0))
            .left(px(6.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.0))
            .children(
                meta.poster_chips
                    .iter()
                    .map(|chip| meta_chip(&chip.text, on_media.on_media_primary)),
            )
            // La pastille des langues, un cran plus discrète (`tone="lang"`).
            .children(
                meta.languages
                    .as_ref()
                    .map(|languages| meta_chip(&languages.text, on_media.on_media_secondary)),
            )
    });
    let frame = div()
        .id("detail.poster")
        .group("detail-poster")
        // `cursor-zoom-in` : l'affiche ouvre la visionneuse sur elle-même.
        .when_some(open, |frame, open| {
            frame
                .cursor_pointer()
                .on_click(move |event, window, cx| open(event, window, cx))
        })
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(RADIUS))
        .bg(p.surface_2)
        // `0 24px 60px -20px rgba(0, 0, 0, 0.9)` (le style en ligne de `DetailPoster`).
        .shadow(vec![BoxShadow {
            color: theme::scrim_media(0.9).into(),
            offset: point(px(0.0), px(24.0)),
            blur_radius: px(60.0),
            spread_radius: px(-20.0),
            inset: false,
        }])
        .children(image)
        // Sans affiche : la mascotte et le titre (`DetailPosterFallback`), la scène garde sa composition.
        .when(
            view.poster_url.is_none() || matches!(stage_art.poster, crate::paint::art::Art::Failed),
            |frame| {
                frame.child(
                    div()
                        .absolute()
                        .size_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .opacity(0.8)
                                .child(logo(px(if view.poster_wide { 72.0 } else { 96.0 }))),
                        )
                        .child(
                            // `mt-3 line-clamp-3 px-4 text-center font-display md:text-lg font-bold leading-tight`.
                            div()
                                .mt(px(12.0))
                                .px(px(16.0))
                                .w_full()
                                .text_center()
                                .font_family(theme::FONT_DISPLAY)
                                .text_size(px(18.0))
                                .line_height(px(22.5))
                                .font_weight(theme::WEIGHT_BOLD)
                                .text_color(p.text_primary)
                                .line_clamp(3)
                                .text_ellipsis()
                                .child(view.name.clone()),
                        ),
                )
            },
        )
        .child(expand)
        .children(chips)
        .when(concealed, |frame| frame.invisible());
    Some(cascade.poster("detail-poster-in", frame))
}
