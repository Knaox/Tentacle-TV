//! La glissière d'Octave — `shell/RangeSlider.tsx` + `.octave-range*` (`shell.css`) : un rail de
//! 4 px (`--oc-rail`), son remplissage (le dégradé de jauge pour la progression, la teinte franche
//! pour le volume), et la tête — un point d'ivoire cerclé d'encre — visible au SURVOL et à la
//! saisie seulement. Un appui saute à l'endroit visé, un glisser suit le pointeur.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Div, ElementId, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Stateful, Window, canvas, div,
    prelude::*, px,
};
use tentacle_gpui_kit::theme;

use crate::theme as oc;

/// Ce que la glissière remplit.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fill {
    Progress,
    Volume,
}

/// Un rapport (0 à 1) visé par le pointeur, d'après la place du rail.
fn ratio_at(x: Pixels, bounds: Bounds<Pixels>) -> f32 {
    let width = f32::from(bounds.size.width);
    if width <= 0.0 {
        return 0.0;
    }
    (f32::from(x - bounds.origin.x) / width).clamp(0.0, 1.0)
}

/// Une glissière ; `on_pick` reçoit le rapport visé (appui, puis glisser bouton tenu).
pub fn range(
    id: impl Into<ElementId>,
    fill: Fill,
    ratio: f32,
    disabled: bool,
    on_pick: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let night = oc::here();
    let p = night.base;
    let bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
    let id: ElementId = id.into();
    let group = format!("{id}-range");
    let ratio = ratio.clamp(0.0, 1.0);
    let measured = bounds.clone();
    let rail = div()
        .relative()
        .w_full()
        .h(oc::RAIL_HEIGHT)
        .rounded_full()
        .overflow_hidden()
        .bg(p.gauge_track)
        .when(disabled, |rail| rail.opacity(0.5))
        .child(
            canvas(move |b, _, _| measured.set(Some(b)), |_, _, _, _| {})
                .absolute()
                .size_full(),
        )
        .child({
            let filled = div()
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .rounded_full()
                .w(gpui::relative(ratio));
            match fill {
                Fill::Progress => filled.bg(theme::gauge_gradient()),
                Fill::Volume => filled.bg(night.accent),
            }
        });
    // La tête : `--oc-thumb-size` 12, `--oc-thumb` ivoire, anneau `--oc-thumb-ring` de 2 px.
    let head = div()
        .absolute()
        .top(px(12.0) - oc::THUMB_SIZE / 2.0)
        .left(gpui::relative(ratio))
        .ml(-oc::THUMB_SIZE / 2.0)
        .size(oc::THUMB_SIZE)
        .rounded_full()
        .bg(p.text_primary)
        .border_2()
        .border_color(p.surface_0)
        .opacity(0.0)
        .when(!disabled, |head| {
            head.group_hover(group.clone(), |style| style.opacity(1.0))
        });
    let pick = Rc::new(on_pick);
    let (down_pick, move_pick) = (pick.clone(), pick);
    let (down_bounds, move_bounds) = (bounds.clone(), bounds);
    div()
        .id(id)
        .group(group)
        .relative()
        .flex()
        .items_center()
        .h(px(24.0))
        .when(!disabled, |range| range.cursor_pointer())
        .child(rail)
        .child(head)
        .when(!disabled, |range| {
            range
                .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
                    if let Some(bounds) = down_bounds.get() {
                        down_pick(ratio_at(event.position.x, bounds), window, cx);
                    }
                })
                .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                    if event.pressed_button == Some(MouseButton::Left)
                        && let Some(bounds) = move_bounds.get()
                    {
                        move_pick(ratio_at(event.position.x, bounds), window, cx);
                    }
                })
        })
}

/// La progression (`SeekBar`) : l'heure, la glissière, la durée (`oc-meta text-[11px]`, 40 px de part et d'autre).
pub fn seek_row(id: &'static str, position: f64, duration: Option<f64>) -> Div {
    let p = oc::here().base;
    let seek_to = duration.unwrap_or(0.0);
    let ratio = if seek_to > 0.0 {
        (position / seek_to) as f32
    } else {
        0.0
    };
    div()
        .flex()
        .w_full()
        .items_center()
        .gap(px(10.0))
        .text_size(px(11.0))
        .text_color(p.text_tertiary)
        .child(
            div()
                .w_10()
                .flex_none()
                .flex()
                .justify_end()
                .child(duration_label(Some(position))),
        )
        .child(
            div()
                .flex_1()
                .child(range(id, Fill::Progress, ratio, seek_to <= 0.0, move |at, _, cx| {
                    crate::player::actions::seek(f64::from(at) * seek_to, cx)
                })),
        )
        .child(div().w_10().flex_none().child(duration_label(duration)))
}

/// `durationLabel` : « 3:07 », « 1:02:09 » ; inconnue : « –:–– ».
pub fn duration_label(ms: Option<f64>) -> String {
    let Some(ms) = ms.filter(|ms| ms.is_finite() && *ms >= 0.0) else {
        return "–:––".to_owned();
    };
    let total = (ms / 1000.0).floor() as u64;
    let (hours, minutes, seconds) = (total / 3600, (total % 3600) / 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::duration_label;

    #[test]
    fn une_duree_se_lit_comme_sur_le_web() {
        assert_eq!(duration_label(Some(187_400.0)), "3:07");
        assert_eq!(duration_label(Some(3_729_000.0)), "1:02:09");
        assert_eq!(duration_label(None), "–:––");
        assert_eq!(duration_label(Some(0.0)), "0:00");
    }
}
