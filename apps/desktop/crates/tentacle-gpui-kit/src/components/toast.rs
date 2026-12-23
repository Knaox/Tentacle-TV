//! L'AVIS (`.ui-toast`) : un message bref en bas de la fenêtre, qui part seul. Un calque de racine.
//!
//! ```ignore
//! toast::show(cx, t!("common:saved"));
//! ```
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, Global, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};

use super::Floats as _;
use crate::glass::{self, GlassSpec};
use crate::theme::{self, ThemeMode, WEIGHT_650};
use crate::{layers, motion};

/// Le temps qu'un avis reste à l'écran.
const SHOWN: Duration = Duration::from_millis(4000);
/// Avec une action, plus longtemps (`ACTION_DURATION_MS`).
const SHOWN_WITH_ACTION: Duration = Duration::from_millis(7000);
/// Pas plus de trois à la fois : le plus ancien cède.
const MAX: usize = 3;

/// Le geste d'un avis (« Ouvrir », « Changer ») : son libellé et ce qu'il fait.
type Action = (SharedString, Rc<dyn Fn(&mut App)>);

struct Toast {
    serial: usize,
    text: SharedString,
    action: Option<Action>,
}

#[derive(Default)]
struct Toasts {
    shown: Vec<Toast>,
    count: usize,
    /// Ce qui occupe le bas de la fenêtre (le dock d'Octave) : l'avis se pose au-dessus.
    bottom_inset: f32,
}

impl Global for Toasts {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(Toasts::default());
    layers::register(cx, layers::TOAST, render);
}

/// Montre un avis (texte déjà traduit) ; il part au bout de 4 s.
pub fn show(cx: &mut App, text: impl Into<SharedString>) {
    push(cx, text.into(), None);
}

/// Un avis avec un GESTE (`Toast` de la référence, `action`) : le libellé en accent à droite du
/// texte ; un clic le joue et ferme l'avis, qui reste 7 s.
pub fn show_with_action(
    cx: &mut App,
    text: impl Into<SharedString>,
    label: impl Into<SharedString>,
    on_action: impl Fn(&mut App) + 'static,
) {
    push(cx, text.into(), Some((label.into(), Rc::new(on_action))));
}

/// Une barre posée en bas de la fenêtre (le dock d'Octave, sa hauteur en points ; 0 quand il part) :
/// les avis se posent au-dessus d'elle, comme chez la référence.
pub fn set_bottom_inset(cx: &mut App, inset: f32) {
    let toasts = cx.global_mut::<Toasts>();
    if toasts.bottom_inset != inset {
        toasts.bottom_inset = inset;
        cx.refresh_windows();
    }
}

fn dismiss(cx: &mut App, serial: usize) {
    cx.global_mut::<Toasts>().shown.retain(|toast| toast.serial != serial);
    cx.refresh_windows();
}

fn push(cx: &mut App, text: SharedString, action: Option<Action>) {
    let shown = if action.is_some() { SHOWN_WITH_ACTION } else { SHOWN };
    let toasts = cx.global_mut::<Toasts>();
    toasts.count += 1;
    let serial = toasts.count;
    toasts.shown.push(Toast { serial, text, action });
    if toasts.shown.len() > MAX {
        toasts.shown.remove(0);
    }
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(shown).await;
        cx.update(|cx| dismiss(cx, serial));
    })
    .detach();
}

fn render(_: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let toasts = cx.global::<Toasts>();
    if toasts.shown.is_empty() {
        return None;
    }
    let p = theme::palette();
    let other = theme::palette_of(match theme::mode() {
        ThemeMode::Dark => ThemeMode::Light,
        ThemeMode::Light => ThemeMode::Dark,
    });
    let rows = toasts.shown.iter().map(|toast| {
        // `.toast` : 12 × 20, coins de 24, l'encre pour fond et la page pour texte, 15 / 650 — jamais du
        // verre : un avis se lit d'un coup d'œil sur n'importe quel film.
        // L'avis flotte sur la page : il arrête le clic et le survol (H-29).
        let row = glass::surface(("ui-toast", toast.serial), GlassSpec::surface().off())
            .floats()
            .px(px(20.0))
            .py(px(12.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .rounded(px(24.0))
            .bg(p.cta_primary_bg)
            .shadow(theme::shadow_dropdown())
            .text_color(p.cta_primary_fg)
            .text_size(px(15.0))
            .line_height(px(20.0))
            .font_weight(WEIGHT_650)
            .child(toast.text.clone())
            .children(toast.action.clone().map(|(label, on_action)| {
                let serial = toast.serial;
                div()
                    .id(("ui-toast-action", serial))
                    .flex_none()
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(theme::RADIUS_MD)
                    .cursor_pointer()
                    .font_weight(theme::WEIGHT_BOLD)
                    // La vive de l'AUTRE schéma : le fond de l'avis est l'encre de celui-ci.
                    .text_color(other.accent)
                    .hover(|style| style.underline())
                    .child(label)
                    .on_click(move |_, _, cx| {
                        on_action(cx);
                        dismiss(cx, serial);
                    })
            }));
        motion::rise_in(("toast", toast.serial), row, theme::DURATION_SLOW, 12.0)
    });
    Some(
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_end()
            .gap(px(8.0))
            .pb(px(32.0 + toasts.bottom_inset))
            .children(rows)
            .into_any_element(),
    )
}
