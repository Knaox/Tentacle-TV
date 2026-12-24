//! Le repère de la PREMIÈRE visite — `shell/OctaveFirstVisitHint.tsx` et `firstVisitHint.ts` : « Octave,
//! le mode musique de Tentacle — pour revenir aux films et séries, c'est ici », à DROITE du cartouche
//! du mode (la bascule Vidéo / Octave de la colonne), une bulle de 256 points (`octave-bubble` : encre de
//! menu, rayon et ombre de menu) avec sa pointe vers lui (`octave-hint-tip-left`). Une fois par appareil
//! (`tentacle_octave_intro_seen` = "1", marquée dès qu'elle paraît) ; relue toutes les 900 ms tant
//! qu'un recouvrement la retient (un menu, une fenêtre) ; « Compris », ou le premier clic ailleurs, la referme. Elle entre
//! en fondu (`octave-enter` : 200 ms, montée de 4 points).

use std::time::Duration;

use gpui::{Animation, AnimationExt, AnyElement, App, Global, anchored, deferred, div, prelude::*, px, svg};
use tentacle_gpui_kit::components::{Button, ButtonSize};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{device, t};

use crate::components::fade;
use crate::theme as oc;

/// ⚠️ Clé traversée par une chaîne (la même que CEF) : jamais renommée.
const FIRST_VISIT_HINT_KEY: &str = "tentacle_octave_intro_seen";
/// `FIRST_VISIT_HINT_DELAY_MS` : le court répit avant de paraître, puis le pas de la relecture.
const DELAY: Duration = Duration::from_millis(900);

#[derive(Default)]
struct Hint {
    armed: bool,
    shown: bool,
}

impl Global for Hint {}

fn seen(cx: &App) -> bool {
    device::get(FIRST_VISIT_HINT_KEY, cx).as_deref() == Some("1")
}

/// Rien par-dessus : ni un menu de titre, ni une FENÊTRE (`modalOpen()` de la
/// référence : `aria-modal` — « Nouveautés », code PIN, choix d'une playlist…).
fn overlay_open(cx: &App) -> bool {
    crate::components::track_menu::any_open(cx) || tentacle_gpui_kit::components::modal::is_open(cx)
}

/// À l'entrée dans Octave : arme la relecture, une fois par lancement, si le repère n'a jamais paru.
pub fn arm(cx: &mut App) {
    if seen(cx) || cx.try_global::<Hint>().is_some_and(|hint| hint.armed) {
        return;
    }
    cx.default_global::<Hint>().armed = true;
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(DELAY).await;
            let done = cx.update(|cx| {
                if seen(cx) {
                    return true;
                }
                if overlay_open(cx) {
                    return false;
                }
                device::set(FIRST_VISIT_HINT_KEY, "1", cx);
                cx.default_global::<Hint>().shown = true;
                fade::poke(cx);
                true
            });
            if done {
                break;
            }
        }
    })
    .detach();
}

fn close(cx: &mut App) {
    cx.default_global::<Hint>().shown = false;
    fade::poke(cx);
}

/// La bulle, à droite de la colonne, à la hauteur de sa bascule.
pub fn bubble(cx: &App) -> Option<AnyElement> {
    // Une fenêtre ouverte APRÈS elle la couvre (la référence la pose sous ses modales) : jamais par-dessus.
    if !cx.try_global::<Hint>().is_some_and(|hint| hint.shown) || tentacle_gpui_kit::components::modal::is_open(cx) {
        return None;
    }
    let oc = oc::palette();
    let p = oc.base;
    let card = div()
        .id("octave-first-visit")
        .occlude()
        .relative()
        .w(px(256.0))
        .p(px(18.0))
        .rounded(px(18.0))
        .bg(oc.ink_menu)
        .shadow(oc::shadow_menu())
        // Elle couvre le titre de la page : le premier geste, où qu'il tombe, la referme.
        .on_mouse_down_out(|_, _, cx| close(cx))
        // La pointe : un carré de 12 tourné d'un huitième de tour (`top: 18px; left: -5px`).
        .child(
            svg()
                .path(Icon::OctaveHintTip.path())
                .absolute()
                .top(px(15.5))
                .left(px(-7.5))
                .size(px(17.0))
                .text_color(oc.ink_menu),
        )
        .child(
            div()
                .text_size(px(16.0))
                .line_height(px(21.6))
                .font_weight(theme::WEIGHT_650)
                .text_color(p.text_primary)
                .child(t!("octaveShell:firstVisit.title")),
        )
        .child(
            div()
                .mt(px(4.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(t!("octaveShell:firstVisit.body")),
        )
        .child(
            div().mt(px(14.0)).flex().child(
                Button::new("octave-first-visit-dismiss", t!("octaveShell:firstVisit.dismiss"))
                    .size(ButtonSize::Small)
                    .on_click(|_, _, cx| close(cx)),
            ),
        )
        .with_animation(
            "octave-first-visit-in",
            Animation::new(Duration::from_millis(200)).with_easing(theme::ease_out()),
            |card, delta| card.opacity(delta).mt(px(4.0 * (1.0 - delta))),
        );
    Some(
        div()
            .absolute()
            .top(px(112.0))
            .left(tentacle_gpui_kit::page::bleed() + px(14.0))
            .child(deferred(anchored().child(card)).with_priority(1))
            .into_any_element(),
    )
}
