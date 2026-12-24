//! Le SON de la mini-carte — `PreviewSoundControl` et `previewSurface.css` : en haut à droite de
//! la vidéo, le rond du son (`.card-preview-mute`) et, à sa GAUCHE, la réglette du volume
//! (`.card-preview-volume`, 2,6 × le rond de large) dépliée au survol du groupe — opacité en
//! 150 ms, échelle horizontale 0,6 → 1 en 180 ms depuis la droite, `--ease-out`. Pas de 5 ;
//! zéro coupe le son. GPUI n'a ni `<input type=range>` ni `transform` : la réglette est dessinée
//! (piste, part remplie et pastille) et son échelle se joue
//! par sa largeur, calée à droite.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, Bounds, Div, MouseButton, Pixels, SharedString, Stateful, Window, div, prelude::*, px, relative};

use super::metrics::MuteMetrics;
use crate::theme;

/// La part remplie de la réglette : blanche, comme tout ce qui se pose sur une vidéo.
const ACCENT: u32 = 0xFFFFFF;

pub type OnVolume = Rc<dyn Fn(f64, &mut Window, &mut App)>;
pub type OnHover = Box<dyn Fn(&bool, &mut Window, &mut App)>;

/// Ce que la réglette montre et ce qu'elle fait.
pub struct VolumeParts {
    /// 0 à 1 (0 quand le son est coupé : la référence montre zéro).
    pub shown: f64,
    /// L'ouverture de la réglette (0 repliée → 1 dépliée, déjà passée par sa courbe).
    pub open: f32,
    pub on_volume: OnVolume,
    pub on_hover: OnHover,
}

/// La position du pointeur sur la piste → le volume, au pas de 5 %.
pub fn volume_at(x: f32, bounds: Bounds<Pixels>) -> f64 {
    let width = f32::from(bounds.size.width).max(1.0);
    let t = ((x - f32::from(bounds.origin.x)) / width).clamp(0.0, 1.0);
    ((f64::from(t) * 20.0).round() / 20.0).clamp(0.0, 1.0)
}

/// La réglette seule (piste, part remplie, pastille), à sa taille dépliée.
fn track(id: SharedString, m: &MuteMetrics, parts: &VolumeParts) -> Stateful<Div> {
    let height = m.mute * 0.5;
    let bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
    let probe = {
        let bounds = bounds.clone();
        gpui::canvas(move |b, _, _| bounds.set(Some(b)), |_, _, _, _| {})
            .absolute()
            .inset_0()
    };
    let set = |bounds: Rc<Cell<Option<Bounds<Pixels>>>>, on: OnVolume| {
        move |x: f32, window: &mut Window, cx: &mut App| {
            if let Some(b) = bounds.get() {
                on(volume_at(x, b), window, cx);
            }
        }
    };
    let press = set(bounds.clone(), parts.on_volume.clone());
    let drag = set(bounds, parts.on_volume.clone());
    let shown = parts.shown.clamp(0.0, 1.0) as f32;
    let thumb = height;
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(m.mute * 2.6))
        .h(px(height))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            cx.stop_propagation();
            press(f32::from(event.position.x), window, cx);
        })
        .on_mouse_move(move |event, window, cx| {
            if event.pressed_button == Some(MouseButton::Left) {
                drag(f32::from(event.position.x), window, cx);
            }
        })
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(probe)
        // La piste (4 points), sa part remplie à la couleur d'accent.
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px((height - 4.0) / 2.0))
                .h(px(4.0))
                .rounded(theme::RADIUS_PILL)
                .bg(theme::hex_alpha(0xFFFFFF, 0.4))
                .child(
                    div()
                        .h_full()
                        .w(relative(shown))
                        .rounded(theme::RADIUS_PILL)
                        .bg(theme::hex(ACCENT)),
                ),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left(relative(shown))
                .ml(px(-thumb * shown))
                .size(px(thumb))
                .rounded(theme::RADIUS_PILL)
                .bg(theme::hex(ACCENT)),
        )
}

/// Le groupe du son : la réglette (dépliée selon `open`) à gauche du rond `button`.
pub fn sound_group(id: SharedString, m: &MuteMetrics, button: Stateful<Div>, parts: VolumeParts) -> Stateful<Div> {
    let open = parts.open.clamp(0.0, 1.0);
    let full = m.mute * 2.6;
    // `transform: scaleX(0.6 → 1)` depuis la droite : la largeur visible, calée à droite.
    let slot = div()
        .flex()
        .justify_end()
        .w(px(full))
        .h(px(m.mute * 0.5))
        .overflow_hidden()
        .opacity(open)
        // Le bord droit reste fixe : la réglette se découvre depuis la droite.
        .child(
            div()
                .flex()
                .justify_end()
                .w(px(full * (0.6 + 0.4 * open)))
                .overflow_hidden()
                .child(track(SharedString::from(format!("{id}.volume")), m, &parts)),
        );
    let on_hover = parts.on_hover;
    div()
        .id(id)
        .absolute()
        .top(px(m.edge))
        .right(px(m.edge))
        .flex()
        .items_center()
        .gap(px(m.mute * 0.25))
        .on_hover(move |hovered, window, cx| on_hover(hovered, window, cx))
        // Repliée, la réglette ne prend rien (`pointer-events: none`).
        .children((open > 0.01).then_some(slot))
        .child(button)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};

    #[test]
    fn the_slider_moves_by_steps_of_five() {
        let b = Bounds::new(point(px(100.0), px(0.0)), size(px(100.0), px(10.0)));
        assert_eq!(volume_at(100.0, b), 0.0);
        assert_eq!(volume_at(150.0, b), 0.5);
        assert_eq!(volume_at(162.0, b), 0.6);
        assert_eq!(volume_at(400.0, b), 1.0);
    }
}
