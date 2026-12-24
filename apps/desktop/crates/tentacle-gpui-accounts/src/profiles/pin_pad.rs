//! LE CODE PIN d'un profil : son portrait sur la moitié gauche ; à droite, aux couleurs du portrait, son
//! nom, l'état, les quatre points et les touches. Les chiffres se tapent aussi au clavier (la vue les
//! écoute). La règle des quatre chiffres, les essais et le blocage sont au moteur.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, CursorStyle, Div, IntoElement, ParentElement, SharedString,
    Styled, Window, div, linear_color_stop, linear_gradient, prelude::*, px,
};
use tentacle_client::{PinEntry, PinPhase};
use tentacle_gpui_kit::components::{TitleSize, Titled, title};
use tentacle_gpui_kit::theme::{self, Scope, TextScale, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::model::Tile;
use super::portrait::{Room, portrait, skin_of};

/// `FAMILY_PIN_LENGTH`.
const PIN_LENGTH: usize = 4;
/// `.keys` : des ronds de 74, écartés de 12 ; `font: 600 27px var(--disp)`.
const KEY: f32 = 74.0;
const DIGIT: TextScale = TextScale {
    size: px(27.0),
    line_height: px(32.0),
    weight: Some(theme::WEIGHT_SEMIBOLD),
    display: false,
    tracking_em: 0.0,
};

pub type Press = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Une touche. `tip` : ce qu'elle fait, quand elle ne porte qu'un dessin.
fn key(id: SharedString, content: AnyElement, tip: Option<String>, disabled: bool, on_press: Press) -> AnyElement {
    let p = theme::palette();
    let base = div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id.to_string()))
        .size(px(KEY))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_medium)
        .text_color(p.text_primary)
        .text_scale(DIGIT)
        .child(content)
        .when_some(tip, |key, tip| key.title(tip));
    if disabled {
        return base
            .opacity(0.4)
            .cursor(CursorStyle::OperationNotAllowed)
            .into_any_element();
    }
    let pressed = KEY * theme::PRESS_SCALE;
    base.cursor_pointer()
        .hover(|style| style.bg(p.surface_4))
        .active(move |style| style.size(px(pressed)).m(px((KEY - pressed) / 2.0)))
        .on_click(on_press)
        .into_any_element()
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

/// Les touches, dans l'ordre du pavé ; `on_digit` suit le même.
pub const DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

/// L'écran entier : le portrait, le pavé.
pub fn pin_screen(
    props: PinPadProps<'_>,
    on_digit: Vec<Press>,
    on_erase: Press,
    on_back: Press,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let viewport = window.viewport_size();
    let half = (viewport.width / 2.0).round();
    let room = Room {
        // La moitié de la fenêtre, recadrée ; jamais étirée dans une fenêtre très large.
        picture: half.min(viewport.height * 1.25),
        height: viewport.height,
        column: half.min(viewport.height),
        opens: None,
    };
    let picture = portrait(props.tile, room, "pin", window, cx);
    let skin = skin_of(props.tile);
    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(half)
                .overflow_hidden()
                .child(picture),
        )
        .child(
            div()
                .absolute()
                .left(half)
                .right_0()
                .top_0()
                .bottom_0()
                .child(theme::scoped(Scope::Film(skin), move || {
                    pad(props, half - px(48.0), on_digit, on_erase, on_back)
                })),
        )
}

/// Ce que l'écran dit : le message du moteur, la vérification, combien de chiffres, ou l'invite.
fn status(message: Option<SharedString>, phase: PinPhase, typed: usize) -> SharedString {
    message.unwrap_or_else(|| {
        if phase == PinPhase::Checking {
            t!("profilePicker:pin.checking").into()
        } else if typed > 0 {
            t!("profilePicker:pin.progress", count = typed).into()
        } else {
            t!("profilePicker:pin.prompt").into()
        }
    })
}

fn dots(typed: usize, wrong: bool, refusals: usize) -> AnyElement {
    let p = theme::palette();
    let row = div()
        .relative()
        .flex()
        .gap(px(16.0))
        .children((0..PIN_LENGTH).map(|index| {
            div().size(px(16.0)).rounded(theme::RADIUS_PILL).border_2().map(|dot| {
                if index < typed {
                    dot.bg(p.accent).border_color(p.accent)
                } else if wrong {
                    dot.border_color(p.status_error_fg)
                } else {
                    dot.border_color(p.text_tertiary)
                }
            })
        }));
    if !wrong || tentacle_gpui_kit::device::reduced_motion() {
        return row.into_any_element();
    }
    row.with_animation(
        ("pin-shake", refusals),
        // `animate-shake` : 0,42 s.
        Animation::new(Duration::from_millis(420)),
        |row, t| row.left(px(shake_offset(t, theme::cubic_bezier(0.36, 0.07, 0.19, 0.97)))),
    )
    .into_any_element()
}

/// La moitié droite. À construire dans la portée des couleurs du portrait.
fn pad(props: PinPadProps<'_>, width: gpui::Pixels, on_digit: Vec<Press>, on_erase: Press, on_back: Press) -> Div {
    let p = theme::palette();
    let entry = props.entry;
    let typed = entry.digits.chars().count();
    let busy = matches!(entry.phase, PinPhase::Checking | PinPhase::Locked);
    let refused = matches!(entry.phase, PinPhase::Wrong | PinPhase::Locked);
    let glyph = |which: Icon| icon(which, px(26.0), p.text_primary).into_any_element();
    let mut digits: Vec<AnyElement> = DIGITS
        .into_iter()
        .zip(on_digit)
        .map(|(digit, press)| {
            let id = SharedString::from(format!("pin.key.{digit}"));
            key(id, digit.into_any_element(), None, busy, press)
        })
        .collect();
    // Le 0 est au pied, entre les deux gestes.
    let zero = digits.pop();
    let keys = div()
        .grid()
        .grid_cols(3)
        .gap(px(12.0))
        .children(digits)
        // Revenir reste possible pendant un blocage.
        .child(key(
            "profiles.back".into(),
            glyph(Icon::ArrowLeft),
            Some(t!("profilePicker:pin.back")),
            false,
            on_back,
        ))
        .children(zero)
        .child(key(
            "pin.key.erase".into(),
            glyph(Icon::Backspace),
            Some(t!("profilePicker:pin.erase")),
            busy || typed == 0,
            on_erase,
        ));
    div()
        .size_full()
        .bg(linear_gradient(
            215.0,
            linear_color_stop(p.surface_2, 0.0),
            linear_color_stop(p.surface_0, 0.7),
        ))
        .text_color(p.text_primary)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(26.0))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(
                    div().w(width).text_center().child(
                        title(props.tile.name.clone(), TitleSize::D1)
                            .max_width(width)
                            .color(p.text_primary),
                    ),
                )
                .child(
                    div()
                        .min_h(px(24.0))
                        .max_w(px(380.0))
                        .text_center()
                        .text_size(px(16.0))
                        .line_height(px(24.0))
                        .text_color(if refused { p.status_error_fg } else { p.text_secondary })
                        .child(status(props.message, entry.phase, typed)),
                ),
        )
        .child(dots(typed, refused, props.refusals))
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
