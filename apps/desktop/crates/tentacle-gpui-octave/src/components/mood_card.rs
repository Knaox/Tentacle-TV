//! La carte d'une AMBIANCE — `moods/MoodCard.tsx`, `MoodArtwork.tsx`, `moods.css` : son image (sa couleur,
//! assombrie en haut à gauche là où son nom se pose, et la houle d'Octave au pied — deux vagues FIXES, à la phase
//! propre à l'ambiance, qui glissent d'un pas au survol), son nom en blanc, et le bouton Lecture au survol. Le clic
//! ouvre sa page ; Lecture la lit d'un geste. Ce que l'extension de musique de la séance sert, rien d'autre.

use gpui::{
    AnyElement, App, Background, Div, Pixels, SharedString, Window, div, linear_color_stop, linear_gradient,
    prelude::*, px, size,
};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::{components, engine, i18n, route, t};

use super::fade;
use super::wave::{self, Frame, RoundFloor, Wave};
use crate::data::extension::{self, Mood};
use crate::paths;
use crate::player::actions;
use crate::theme as oc;

/// La phase des vagues d'une ambiance (`phaseOf`) : deux cartes voisines n'ont pas la même mer.
fn phase_of(id: &str) -> f32 {
    let hash = id
        .encode_utf16()
        .fold(0_u32, |hash, unit| (hash * 31 + u32::from(unit)) % 997);
    (hash % 60) as f32
}

/// L'image d'une ambiance, dans la boîte de son parent ; `slide` : le survol de sa carte (0 → 1), qui fait
/// glisser la houle de 12 points.
pub fn mood_artwork(mood: &Mood, side: gpui::Size<Pixels>, radius: Pixels, slide: f32) -> Div {
    let phase = phase_of(&mood.id);
    let white = |alpha: f32| Background::from(theme::hex_alpha(0xFFFFFF, alpha));
    let waves = vec![
        (
            Wave {
                period: 60.0,
                amplitude: 4.0,
                baseline: 88.0,
                phase,
            },
            white(0.1),
        ),
        (
            Wave {
                period: 44.0,
                amplitude: 3.0,
                baseline: 100.0,
                phase: phase + 17.0,
            },
            white(0.08),
        ),
    ];
    // Le dessin fait 160 × 120, posé de −8 à +16 points autour de la boîte (`-left-2`, `w-[calc(100%+24px)]`).
    let frame = Frame {
        width: 160.0,
        height: 120.0,
        shift: 0.0,
        lift: 1.0,
    };
    // La houle se referme sur les coins arrondis de la carte, pas sur le bas carré de sa boîte (M-21).
    let (inset_left, inset_right) = (8.0 + 12.0 * slide, 16.0 - 12.0 * slide);
    let floor = RoundFloor {
        left: inset_left,
        right: inset_right,
        radius: f32::from(radius),
    };
    div()
        .relative()
        .flex_none()
        .w(side.width)
        .h(side.height)
        .rounded(radius)
        .overflow_hidden()
        // `moodBackground` : assombrie en haut à gauche, sa couleur vers le bas à droite.
        .bg(linear_gradient(
            135.0,
            linear_color_stop(mood.shade, 0.0),
            linear_color_stop(mood.color, 1.0),
        ))
        .children(mood.artwork_url.clone().map(|url| {
            // Son rayon sur l'image elle-même : GPUI ne la rogne pas à celui de la carte (M-21).
            div().absolute().inset_0().opacity(0.3).child(
                ImageBox::new(SharedString::from(format!("octave-mood-art-{}", mood.id)), Some(url))
                    .display_size(side)
                    .rounded(radius),
            )
        }))
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(-inset_left))
                .right(px(-inset_right))
                .child(wave::bodies(waves, frame, Some(floor))),
        )
}

/// Lire une ambiance D'UN GESTE (`useMoodPlayback`) : sa playlist demandée, lue depuis le début.
pub fn play(id: &str, cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let (client, id) = (engine::client(cx), id.to_owned());
    let lang = i18n::current_lang().code().to_owned();
    cx.spawn(async move |cx| {
        let Ok(Some(mix)) = extension::mood(client, id.clone(), lang).await else {
            return;
        };
        if !mix.tracks.is_empty() {
            cx.update(|cx| actions::play_list(&mix.tracks, 0, Some(Mood::context(&id)), cx));
        }
    })
    .detach();
}

/// La carte, de `width` points (`octave-card p-2`, image 4:3).
pub fn mood_card(mood: &Mood, width: Pixels, window: &mut Window, cx: &mut App) -> AnyElement {
    let key = SharedString::from(format!("octave-mood-{}", mood.id));
    let hover = fade::amount(&key, window, cx);
    let art_width = width - px(16.0);
    let art = size(art_width, art_width * 0.75);
    let (open, play_id, hover_key) = (paths::mood(&mood.id), mood.id.clone(), key.clone());
    let play_button = div()
        .id(SharedString::from(format!("{key}-play")))
        .absolute()
        .right_2()
        .bottom(px(8.0 - 6.0 * (1.0 - (theme::ease_out())(hover))))
        .flex()
        .size_11()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme::cta_brand_gradient())
        .shadow(oc::shadow_play())
        .opacity(hover)
        .cursor_pointer()
        .tooltip(components::tip(t!("music:moods.play", name = mood.name.clone())))
        .child(
            div()
                .ml(px(2.0))
                .child(icon(Icon::PlayFill, px(20.0), theme::palette().cta_brand_fg)),
        )
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            play(&play_id, cx);
        });
    div()
        .id(key)
        .relative()
        .children(tentacle_gpui_kit::bench::probe(format!("octave-mood|{}", mood.id)))
        .flex_none()
        .w(width)
        .p_2()
        .rounded(oc::RADIUS_ART)
        .cursor_pointer()
        .bg(fade::over(oc::palette().hover, hover))
        .on_hover(move |hovered, _, cx| fade::hovered(&hover_key, *hovered, cx))
        .on_click(move |_, _, cx| route::navigate(open.as_str(), cx))
        .child(
            div()
                .relative()
                .rounded(oc::RADIUS_ART)
                .shadow(oc::shadow_art())
                .child(mood_artwork(mood, art, oc::RADIUS_ART, hover))
                .child(
                    // Son nom, en haut (`left-3 right-3 top-2.5`, 18 / 700, blanc).
                    div()
                        .absolute()
                        .left_3()
                        .right_3()
                        .top(px(10.0))
                        .truncate()
                        .text_lg()
                        .line_height(px(24.0))
                        .font_weight(WEIGHT_BOLD)
                        .text_color(theme::hex(0xFFFFFF))
                        .child(mood.name.clone()),
                )
                .child(play_button),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::phase_of;

    #[test]
    fn la_phase_d_une_ambiance_est_stable_et_bornee() {
        assert_eq!(phase_of("chill"), phase_of("chill"));
        assert!((0.0..60.0).contains(&phase_of("soiree")));
        assert_ne!(phase_of("chill"), phase_of("sport"));
    }
}
