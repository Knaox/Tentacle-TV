//! La pastille « Fondu 5 s » du dock — `shell/crossfade/CrossfadeButton.tsx` (36 de haut, `px-2.5`, 12 / 600 ;
//! la teinte franche allumée, secondaire coupée) : au clic, le RÉGLAGE dans une bulle au-dessus du dock
//! (`CrossfadeDial` : la valeur en mots, « Couper » / « Activer », le DESSIN du fondu — les chemins du moteur,
//! `page` › `crossfade` —, la réglette à douze crans, l'aide). Le même réglage que la page des Réglages
//! (`settings_crossfade`). Un appui ailleurs ou Échap la referme.

use gpui::{Anchor, AnyElement, App, Global, SharedString, anchored, deferred, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, t, theme::WEIGHT_SEMIBOLD};

use crate::theme as oc;
use crate::views::settings_crossfade::stored_ms;

#[derive(Default)]
pub(super) struct Chip {
    pub(super) open: bool,
    /// La dernière durée allumée (« Activer » y revient).
    pub(super) last_on: Option<f64>,
    /// Les chemins du dessin, par durée (le moteur les rend une fois).
    pub(super) shapes: Vec<(f64, String, String)>,
    pub(super) asked: Option<f64>,
}

impl Global for Chip {}

pub fn close_any(cx: &mut App) -> bool {
    let open = cx.try_global::<Chip>().is_some_and(|chip| chip.open);
    if open {
        cx.default_global::<Chip>().open = false;
        crate::components::fade::poke(cx);
    }
    open
}

/// La pastille (et sa bulle ouverte) ; `labelled` : la valeur s'écrit (zone de 416 et plus).
pub fn crossfade_chip(labelled: bool, cx: &mut App) -> AnyElement {
    let night = oc::palette();
    let p = night.base;
    let ms = stored_ms(cx);
    let on = ms > 0.0;
    let ink = if on { night.accent } else { p.text_secondary };
    let chip_label = if on {
        t!("octaveShell:crossfade.chipOn", count = (ms / 1000.0) as i64)
    } else {
        t!("octaveShell:crossfade.chipOff")
    };
    let open = cx.try_global::<Chip>().is_some_and(|chip| chip.open);
    let button = div()
        .id("octave-crossfade-chip")
        .h_9()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .rounded_full()
        .px(px(10.0))
        .text_xs()
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(ink)
        .cursor_pointer()
        .when(!on, |button| {
            button.hover(move |style| style.text_color(p.text_primary))
        })
        .tooltip(components::tip(chip_label))
        .child(icon(Icon::Intersect, px(16.0), ink))
        .when(labelled, |button| {
            button.child(if on {
                format!("{} s", (ms / 1000.0) as i64)
            } else {
                t!("octaveShell:crossfade.off")
            })
        })
        .on_click(|_, _, cx| {
            cx.stop_propagation();
            let chip = cx.default_global::<Chip>();
            chip.open = !chip.open;
            crate::components::fade::poke(cx);
        });
    if !open {
        return button.into_any_element();
    }
    // La matière des menus : le réglage s'y pose comme une liste.
    let bubble = div()
        .id("octave-crossfade-bubble")
        .occlude()
        .mb(px(12.0))
        .on_mouse_down_out(|_, _, cx| {
            cx.default_global::<Chip>().open = false;
            crate::components::fade::poke(cx);
        })
        .child(components::surface_scope(
            components::menu().p(px(18.0)).child(super::crossfade_dial::dial(cx)),
        ));
    let bubble = tentacle_gpui_kit::motion::fade_in(
        SharedString::from("octave-crossfade-bubble"),
        bubble,
        tentacle_gpui_kit::theme::DURATION_MENU_IN,
    );
    div()
        .relative()
        .child(button)
        .child(
            div().absolute().right_0().top_0().child(
                deferred(
                    anchored()
                        .anchor(Anchor::BottomRight)
                        .snap_to_window_with_margin(px(12.0))
                        .child(bubble),
                )
                .with_priority(1),
            ),
        )
        .into_any_element()
}
