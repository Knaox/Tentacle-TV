//! `ProfilePinPad.tsx` : le pavé du code d'un profil — son rond (96), son nom, l'état, les quatre
//! points, les touches. Les chiffres se tapent aussi au clavier (la vue les écoute).
use gpui::{
    Animation, AnimationExt, App, ClickEvent, CursorStyle, IntoElement, ParentElement, SharedString, Styled, Window,
    div, prelude::*, px,
};
use std::time::Duration;
use tentacle_client::{PinEntry, PinPhase};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::avatar::family_avatar;
use super::model::Tile;
use crate::text::tracked_title;

/// `FAMILY_PIN_LENGTH`.
const PIN_LENGTH: usize = 4;
/// `h2.text-2xl.font-bold.tracking-tight` : Bricolage 24 / 32, 700, −0,025 em.
const NAME: TextScale = TextScale {
    weight: Some(theme::WEIGHT_BOLD),
    // Un `h2` : la police des titres.
    display: true,
    tracking_em: -0.025,
    ..theme::TEXT_2XL
};

type Press = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Une touche : rond de 56, `--surface-2` (survol `--surface-3`), 20 / 600.
fn key(id: SharedString, content: impl IntoElement, disabled: bool, on_press: Press) -> impl IntoElement {
    let p = theme::palette();
    let base = div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id.to_string()))
        .size(px(56.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_2)
        .text_color(p.text_primary)
        .text_size(px(20.0))
        .line_height(px(28.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .child(content);
    if disabled {
        return base.opacity(0.4).cursor(CursorStyle::OperationNotAllowed);
    }
    let pressed = 56.0 * theme::PRESS_SCALE;
    base.cursor_pointer()
        .hover(|style| style.bg(p.surface_3))
        .active(move |style| style.size(px(pressed)).m(px((56.0 - pressed) / 2.0)))
        .on_click(on_press)
}

/// `@keyframes shake` : l'écart horizontal à l'instant `t` (0 à 1). La courbe du CSS
/// (`cubic-bezier(0.36, 0.07, 0.19, 0.97)`) vaut ENTRE deux étapes, pas sur l'animation entière.
fn shake_offset(t: f32, ease: impl Fn(f32) -> f32) -> f32 {
    const STEPS: [(f32, f32); 11] = [
        (0.0, 0.0),
        (0.1, -1.0),
        (0.2, 2.0),
        (0.3, -3.0),
        (0.4, 3.0),
        (0.5, -3.0),
        (0.6, 3.0),
        (0.7, -3.0),
        (0.8, 2.0),
        (0.9, -1.0),
        (1.0, 0.0),
    ];
    let next = STEPS
        .iter()
        .position(|(at, _)| *at >= t)
        .unwrap_or(STEPS.len() - 1)
        .max(1);
    let ((from_at, from), (to_at, to)) = (STEPS[next - 1], STEPS[next]);
    from + (to - from) * ease(((t - from_at) / (to_at - from_at)).clamp(0.0, 1.0))
}

pub struct PinPadProps<'a> {
    pub tile: &'a Tile,
    pub entry: &'a PinEntry,
    pub message: Option<SharedString>,
    /// Change à chaque refus : la secousse rejoue.
    pub refusals: usize,
}

/// Le pavé ; `on_digit(chiffre)` et `on_erase` reviennent à la vue.
pub fn pin_pad(
    props: PinPadProps<'_>,
    on_digit: impl Fn(&'static str) -> Press,
    on_erase: Press,
    window: &mut Window,
) -> impl IntoElement {
    let p = theme::palette();
    let entry = props.entry;
    let typed = entry.digits.chars().count();
    let busy = matches!(entry.phase, PinPhase::Checking | PinPhase::Locked);
    let refused = matches!(entry.phase, PinPhase::Wrong | PinPhase::Locked);
    let status: SharedString = props.message.unwrap_or_else(|| {
        if entry.phase == PinPhase::Checking {
            t!("profilePicker:pin.checking").into()
        } else if typed > 0 {
            t!("profilePicker:pin.progress", count = typed).into()
        } else {
            t!("profilePicker:pin.prompt").into()
        }
    });
    let dots = div()
        .mt(px(20.0))
        .relative()
        .flex()
        .gap(px(16.0))
        .children((0..PIN_LENGTH).map(|index| {
            // Un point : le cerne (`inset 0 0 0 1.5px var(--fill-strong)`), plein une fois tapé.
            div()
                .size(px(14.0))
                .rounded(theme::RADIUS_PILL)
                .border(px(1.5))
                .border_color(p.fill_strong)
                .when(index < typed, |dot| dot.bg(p.text_primary).border_color(p.text_primary))
        }));
    let dots = if entry.phase == PinPhase::Wrong {
        dots.with_animation(
            ("pin-shake", props.refusals),
            // `animate-shake` : 0,42 s.
            Animation::new(Duration::from_millis(420)),
            |dots, t| dots.left(px(shake_offset(t, theme::cubic_bezier(0.36, 0.07, 0.19, 0.97)))),
        )
        .into_any_element()
    } else {
        dots.into_any_element()
    };
    let digits = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let mut keys = div().mt(px(28.0)).grid().grid_cols(3).gap(px(12.0));
    for digit in digits {
        keys = keys.child(key(format!("pin.key.{digit}").into(), digit, busy, on_digit(digit)));
    }
    keys = keys
        .child(div().size(px(56.0)))
        .child(key("pin.key.0".into(), "0", busy, on_digit("0")))
        .child(key(
            "pin.key.erase".into(),
            icon(Icon::Backspace, px(20.0), p.text_primary),
            busy || typed == 0,
            on_erase,
        ));
    div()
        .flex()
        .flex_col()
        .items_center()
        .child(family_avatar(props.tile, px(96.0), "pin"))
        .child(div().mt(px(20.0)).child(tracked_title(
            props.tile.name.clone(),
            NAME,
            p.text_primary,
            px(480.0),
            window,
        )))
        .child(
            div()
                .mt(px(8.0))
                .min_h(px(20.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(if refused { p.status_error_fg } else { p.text_tertiary })
                .child(status),
        )
        .child(dots)
        .child(keys)
}

#[cfg(test)]
mod tests {
    use super::shake_offset;

    #[test]
    fn the_shake_starts_and_ends_at_rest_and_peaks_at_three() {
        let linear = |x: f32| x;
        assert_eq!(shake_offset(0.0, linear), 0.0);
        assert_eq!(shake_offset(1.0, linear), 0.0);
        assert!((shake_offset(0.4, linear) - 3.0).abs() < 1e-4);
        assert!(shake_offset(0.35, linear).abs() < 1e-4);
    }
}
