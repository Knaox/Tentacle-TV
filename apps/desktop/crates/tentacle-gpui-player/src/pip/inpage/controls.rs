//! Les COMMANDES de la carte PiP dans la page (`inpage.rs`) : celles de la fenêtre PiP —
//! revenir au lecteur, fermer, −10 s, lecture, +30 s, le titre et la progression.

use gpui::{
    AnyElement, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use tentacle_gpui_kit::Icon;

use super::super::overlay::{self, ButtonLook, Variant};
use crate::contract::SeekMode;
use crate::video::Player;

/// Les commandes de la fenêtre PiP : revenir au lecteur, fermer, −10 s, lecture, +30 s, le titre et
/// la progression. Un appui sur un bouton ne porte pas la carte.
pub(super) fn controls(
    player: &Entity<Player>,
    paused: bool,
    position: f64,
    duration: f64,
    level: f32,
    title: &SharedString,
) -> impl IntoElement {
    let look = ButtonLook {
        hover: 0.0,
        press: 0.0,
        plain: false,
    };
    let act =
        |id: &'static str, variant: Variant, glyph: AnyElement, run: fn(&mut Player, &mut gpui::Context<Player>)| {
            let player = player.downgrade();
            overlay::button(id, variant, look, glyph)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, _, cx| {
                    let _ = player.update(cx, run);
                })
        };
    let center = overlay::row(px(16.0))
        .child(act(
            "back",
            Variant::Skip,
            overlay::skip_icon(true).into_any_element(),
            |p, _| skip_by(p, -10.0),
        ))
        .child(act(
            "play",
            Variant::Play,
            overlay::play_icon(paused, overlay::glyph_color(Variant::Play, look)).into_any_element(),
            |p, _| if p.state().paused { p.play() } else { p.pause() },
        ))
        .child(act(
            "forward",
            Variant::Skip,
            overlay::skip_icon(false).into_any_element(),
            |p, _| skip_by(p, 30.0),
        ));
    let expand = act(
        "expand",
        Variant::Chrome,
        overlay::corner_icon(Icon::ArrowSquareOut).into_any_element(),
        |p, cx| p.exit_pip(true, cx),
    );
    let close = act(
        "close",
        Variant::Chrome,
        overlay::corner_icon(Icon::X).into_any_element(),
        |p, cx| p.exit_pip(false, cx),
    );
    let fraction = if duration > 0.0 {
        (position / duration) as f32
    } else {
        0.0
    };
    div()
        .absolute()
        .inset_0()
        .opacity(level)
        .child(div().absolute().left(px(8.0)).top(px(8.0)).child(expand))
        .child(div().absolute().right(px(8.0)).top(px(8.0)).child(close))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(center),
        )
        .child(overlay::caption(title.as_ref(), position, duration))
        .child(overlay::progress(level, fraction, false))
}

/// Un saut relatif, borné au film.
fn skip_by(player: &mut Player, delta: f64) {
    let end = player.state().duration_seconds.unwrap_or(f64::MAX);
    let at = (player.state().position_seconds.unwrap_or(0.0) + delta).clamp(0.0, end);
    player.seek(at, SeekMode::Exact);
}
