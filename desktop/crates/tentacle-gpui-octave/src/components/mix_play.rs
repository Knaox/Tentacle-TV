//! Le bouton Lecture d'une carte de mix (`MixCard`) : Lecture, ou Pause / Reprise sur le mix EN
//! COURS — alors toujours visible, pas seulement au survol.

use gpui::{App, Div, SharedString, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{t, theme};

use crate::data::for_you::Mix;
use crate::player::actions;
use crate::theme as oc;

/// Le bouton d'un mix : Lecture, ou Pause / Reprise sur le mix EN COURS (toujours visible alors).
pub fn mix_play(id: SharedString, amount: f32, mix: &Mix, cx: &App) -> Stateful<Div> {
    let p = theme::palette();
    let context = mix.context();
    let (current, playing) = crate::player::runtime::existing(cx).map_or((false, false), |player| {
        let player = player.read(cx);
        let current = player.snapshot.current.is_some() && player.queue.context_id.as_deref() == Some(context.as_str());
        (current, current && player.snapshot.wants_play)
    });
    let shown = if current { 1.0 } else { amount };
    let rise = (theme::ease_out())(shown);
    let tracks = mix.tracks.clone();
    div()
        .id(id)
        .absolute()
        .right_2()
        .bottom(px(8.0 - 6.0 * (1.0 - rise)))
        .flex()
        .size_11()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme::cta_brand_gradient())
        .shadow(oc::shadow_play())
        .opacity(shown)
        .cursor_pointer()
        .tooltip(tentacle_gpui_kit::components::tip(t!(
            "music:octaveHome.mixPlay",
            title = mix.title()
        )))
        .child(div().when(!playing, |glyph| glyph.ml(px(2.0))).child(icon(
            if playing { Icon::PauseFill } else { Icon::PlayFill },
            px(20.0),
            p.cta_brand_fg,
        )))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            if current {
                actions::simple("toggle", cx);
            } else {
                actions::play_list(&tracks, 0, Some(context.clone()), cx);
            }
        })
}
