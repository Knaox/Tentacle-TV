//! LA CARTE D'UN MIX : le territoire de sa première pochette — son aplat, son encre —, son nom en grand, et les
//! pochettes qu'il mêle en éventail au pied. Au survol elles se lèvent, et le bouton Lecture paraît.
use gpui::{AnyElement, App, Pixels, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, Scope, scoped};
use tentacle_gpui_kit::{bench, route};

use super::artwork::Artwork;
use super::{fade, mix_play};
use crate::data::cover;
use crate::data::for_you::Mix;
use crate::paths;

const HEIGHT: Pixels = px(216.0);
const COVER: f32 = 122.0;
/// Ce que l'éventail prend à droite : les mots s'arrêtent avant lui.
const FAN: f32 = 214.0;

pub fn mix_card(mix: &Mix, width: Pixels, window: &mut Window, cx: &mut App) -> AnyElement {
    let covers = mix.covers(3);
    match cover::skin(covers.first().map(String::as_str), cx) {
        Some(skin) => scoped(Scope::Film(skin), || card(mix, &covers, width, window, cx)).into_any_element(),
        None => card(mix, &covers, width, window, cx),
    }
}

fn card(mix: &Mix, covers: &[String], width: Pixels, window: &mut Window, cx: &mut App) -> AnyElement {
    let p = theme::palette();
    let key = SharedString::from(format!("octave-mix-{}", mix.id));
    let hover = fade::amount(&key, window, cx);
    let to = paths::home_mix(&mix.id);
    // La première pochette devant, à droite ; les autres dépassent derrière elle.
    let fan: Vec<AnyElement> = covers
        .iter()
        .enumerate()
        .rev()
        .map(|(rank, url)| {
            let back = rank as f32;
            let lift = hover * (10.0 + 5.0 * back);
            div()
                .absolute()
                .right(px(22.0 + back * (34.0 + 6.0 * hover)))
                .bottom(px(-34.0 + back * 8.0 + lift))
                .rounded(crate::theme::RADIUS_ART)
                .shadow(crate::theme::shadow_art())
                .child(
                    Artwork::new(SharedString::from(format!("{key}-{rank}")), Some(url), px(COVER))
                        .radius(crate::theme::RADIUS_ART)
                        .label(mix.title())
                        .render(cx),
                )
                .into_any_element()
        })
        .collect();
    let hovering = key.clone();
    div()
        .id(key.clone())
        .relative()
        .children(bench::probe(key.clone()))
        .w(width)
        .h(HEIGHT)
        .flex_none()
        .overflow_hidden()
        .rounded(px(20.0))
        .bg(fade::mix(p.surface_3, p.surface_4, hover))
        .cursor_pointer()
        .on_hover(move |hovered, _, cx| fade::hovered(&hovering, *hovered, cx))
        .on_click(move |_, _, cx| route::navigate(to.as_str(), cx))
        .children(fan)
        .child(
            div()
                .absolute()
                .left(px(20.0))
                .top(px(20.0))
                .right(px(20.0))
                .child(
                    title(mix.title(), TitleSize::D2)
                        .points(px((f32::from(width) * 0.125).clamp(27.0, 46.0)))
                        .max_width((width - px(40.0)) * 0.72)
                        .lines(2),
                )
                .child(
                    div()
                        .mt(px(8.0))
                        .max_w((width - px(FAN + 40.0)).max(px(96.0)))
                        .line_clamp(2)
                        .text_size(px(13.5))
                        .line_height(px(19.0))
                        .text_color(p.text_secondary)
                        .child(mix.subtitle()),
                ),
        )
        .child(
            div()
                .absolute()
                .left(px(20.0))
                .bottom(px(18.0))
                .child(mix_play::mix_play(
                    SharedString::from(format!("{key}-play")),
                    hover,
                    mix,
                    cx,
                )),
        )
        .into_any_element()
}
