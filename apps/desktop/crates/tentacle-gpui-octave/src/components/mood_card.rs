//! Une AMBIANCE de l'extension de musique : un aplat à SES couleurs, son nom en grand, un horizon de bâtonnets
//! qui lui est propre (et l'image que l'extension lui donne, en filigrane).
use gpui::{
    AnyElement, App, Div, Pixels, SharedString, Window, div, linear_color_stop, linear_gradient, prelude::*, px, size,
};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::{components, engine, i18n, route, t, theme};

use super::{fade, sound_wave};
use crate::data::extension::{self, Mood};
use crate::paths;
use crate::player::actions;
use crate::theme as oc;

const WHITE: u32 = 0xFFFFFF;

/// L'image d'une ambiance, dans la boîte de son parent.
pub fn mood_artwork(mood: &Mood, side: gpui::Size<Pixels>, radius: Pixels) -> Div {
    div()
        .relative()
        .flex_none()
        .w(side.width)
        .h(side.height)
        .rounded(radius)
        .overflow_hidden()
        .bg(linear_gradient(
            135.0,
            linear_color_stop(mood.shade, 0.0),
            linear_color_stop(mood.color, 1.0),
        ))
        .children(mood.artwork_url.clone().map(|url| {
            // Son rayon sur l'image elle-même : GPUI ne la rogne pas à celui de la carte (M-21).
            let id = SharedString::from(format!("octave-mood-art-{}", mood.id));
            let image = ImageBox::new(id, Some(url)).display_size(side).rounded(radius);
            div().absolute().inset_0().opacity(0.3).child(image)
        }))
        .child(
            // Un peu en retrait des coins arrondis, que GPUI ne rogne pas.
            div()
                .absolute()
                .left(radius * 0.8)
                .right(radius * 0.8)
                .bottom_0()
                .h(side.height * 0.46)
                .child(sound_wave::skyline(&mood.id, theme::hex_alpha(WHITE, 0.2))),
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

/// La carte, de `width` points (128 de haut).
pub fn mood_card(mood: &Mood, width: Pixels, window: &mut Window, cx: &mut App) -> AnyElement {
    let key = SharedString::from(format!("octave-mood-{}", mood.id));
    let hover = fade::amount(&key, window, cx);
    let (open, play_id, hover_key) = (paths::mood(&mood.id), mood.id.clone(), key.clone());
    let play_button = div()
        .id(SharedString::from(format!("{key}-play")))
        .absolute()
        .right(px(14.0))
        .bottom(px(14.0))
        .flex()
        .size_11()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme::hex(WHITE))
        .shadow(oc::shadow_play())
        .opacity(hover)
        .cursor_pointer()
        .tooltip(components::tip(t!("music:moods.play", name = mood.name.clone())))
        .child(div().ml(px(2.0)).child(icon(Icon::PlayFill, px(20.0), mood.shade)))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            play(&play_id, cx);
        });
    div()
        .id(key)
        .relative()
        .children(tentacle_gpui_kit::bench::probe(format!("octave-mood|{}", mood.id)))
        .flex_none()
        .cursor_pointer()
        .on_hover(move |hovered, _, cx| fade::hovered(&hover_key, *hovered, cx))
        .on_click(move |_, _, cx| route::navigate(open.as_str(), cx))
        .child(mood_artwork(mood, size(width, px(128.0)), oc::RADIUS_ART_LG))
        .child(
            div().absolute().left(px(18.0)).right(px(18.0)).top(px(16.0)).child(
                title(mood.name.clone(), TitleSize::D3)
                    .max_width(width - px(36.0))
                    .lines(2)
                    .color(theme::hex(WHITE)),
            ),
        )
        .child(play_button)
        .into_any_element()
}
