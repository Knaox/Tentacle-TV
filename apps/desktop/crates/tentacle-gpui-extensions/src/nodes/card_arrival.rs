//! L'ARRIVÉE d'un titre, dite par son affiche : elle attend en gris et reprend ses couleurs par le bas, à
//! mesure que l'avancement déclaré par l'extension monte ; un trait vif à la limite, le nombre en haut.
//! Rien ici ne sait de quelle extension il s'agit : un état et sa valeur suffisent (`band`, `progress`).
use gpui::{Div, div, prelude::*, px, size};
use tentacle_client::{ViewGridItem, ViewImage, ViewTone};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{i18n, theme};

use super::card::{CardShape, WHITE};
use crate::pane::Pane;
use crate::{look, media};

/// Le voile du gris : le nombre s'y lit, l'affiche s'y reconnaît.
const VEIL: f32 = 0.42;
/// Le nombre, sur une affiche au repos.
const NUMBER: f32 = 34.0;

/// La part arrivée (0 à 1) d'un état : la valeur connue ; sans elle, rien n'est arrivé d'un titre demandé
/// ou en route (`brand`, `info`) — et un autre état (disponible, refusé) ne parle pas d'arrivée. PUR.
pub(super) fn share_of(band: Option<(ViewTone, Option<f64>)>, progress: Option<Option<f64>>) -> Option<f32> {
    let clamp = |value: f64| {
        #[allow(clippy::cast_possible_truncation)]
        let share = value.clamp(0.0, 1.0) as f32;
        (share < 1.0).then_some(share)
    };
    if let Some(Some(value)) = progress {
        return clamp(value);
    }
    match band? {
        (ViewTone::Success | ViewTone::Neutral | ViewTone::Danger | ViewTone::Warning, None) => None,
        (_, Some(value)) => clamp(value),
        (ViewTone::Brand | ViewTone::Info, None) => Some(0.0),
    }
}

/// « 72 % », « 72% » ; rien tant que rien n'est arrivé.
fn number(share: f32) -> Option<String> {
    let percent = (share * 100.0).floor();
    (percent >= 1.0).then(|| match i18n::current_lang() {
        i18n::Lang::Fr => format!("{percent:.0}\u{a0}%"),
        i18n::Lang::En => format!("{percent:.0}%"),
    })
}

impl Pane {
    /// La part arrivée de cette case, si son état en parle ; seules une affiche et une vignette la montrent.
    pub(super) fn arrival(&mut self, item: &ViewGridItem, shape: CardShape) -> Option<f32> {
        if item.image.is_none() || !matches!(shape, CardShape::Poster | CardShape::Landscape) {
            return None;
        }
        let progress = item.progress.as_ref().map(|progress| self.progress_now(progress));
        share_of(item.band.as_ref().map(|band| (band.tone, band.value)), progress)
    }
}

/// L'image en attente : grise et voilée, puis en couleurs sur la part arrivée.
pub(super) fn picture(
    scope: &str,
    image: &ViewImage,
    share: f32,
    frame: (f32, f32),
    zoom: f32,
    radius: gpui::Pixels,
    cx: &mut gpui::App,
) -> Div {
    let (width, height) = frame;
    let whole = size(px(width), px(height));
    let arrived = (height * share).round();
    let layer = div().absolute().inset_0();
    layer
        .child(
            media::image_box(look::id(scope, "img-waiting"), image, whole, cx)
                .saturate(0.0)
                .zoom(zoom)
                .rounded(radius),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(radius)
                .bg(theme::hex_alpha(0x000000, VEIL)),
        )
        .when(arrived >= 1.0, |picture| {
            picture
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(arrived))
                        .overflow_hidden()
                        .child(
                            div().absolute().left_0().right_0().bottom_0().h(px(height)).child(
                                media::image_box(look::id(scope, "img"), image, whole, cx)
                                    .zoom(zoom)
                                    .rounded(radius),
                            ),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom(px(arrived - 1.5))
                        .h(px(3.0))
                        .bg(theme::palette().accent),
                )
        })
        .children(number(share).map(|said| {
            div().absolute().top(px(10.0)).left(px(12.0)).child(
                title(said, TitleSize::D3)
                    .points(px(NUMBER))
                    .max_width(px(width - 24.0))
                    .color(WHITE),
            )
        }))
}

#[cfg(test)]
mod tests {
    use super::share_of;
    use tentacle_client::ViewTone;

    #[test]
    fn un_etat_demande_attend_en_gris_un_etat_disponible_reste_en_couleurs() {
        assert_eq!(share_of(Some((ViewTone::Brand, None)), None), Some(0.0));
        assert_eq!(share_of(Some((ViewTone::Info, None)), None), Some(0.0));
        assert_eq!(share_of(Some((ViewTone::Success, None)), None), None);
        assert_eq!(share_of(Some((ViewTone::Danger, None)), None), None);
        assert_eq!(share_of(None, None), None);
    }

    #[test]
    fn la_valeur_connue_l_emporte_et_l_arrivee_complete_rend_l_affiche() {
        assert_eq!(share_of(Some((ViewTone::Info, Some(0.72))), None), Some(0.72));
        assert_eq!(share_of(Some((ViewTone::Info, Some(0.1))), Some(Some(0.5))), Some(0.5));
        assert_eq!(share_of(Some((ViewTone::Info, Some(1.0))), None), None);
        assert_eq!(share_of(None, Some(Some(-1.0))), Some(0.0));
        assert_eq!(share_of(None, Some(None)), None);
    }
}
