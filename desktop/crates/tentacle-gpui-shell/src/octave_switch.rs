//! La BASCULE D'OCTAVE de la barre du haut (`OctaveModeSwitch` placement « tentacle »,
//! `octaveModeSwitch.css`) : une piste de 50 × 30 (`--fill-strong`, bordée `--border-subtle`,
//! `--border-strong` au survol), le pouce blanc de 24 et le glyphe d'Octave.
//!
//! Elle n'existe que si la zone `octave` la PROPOSE (`bar::provide_when(BarAction::Octave, …)` : la
//! musique est disponible) — rien de musical dans Tentacle sinon (D-15). Au clic, le pouce GLISSE de
//! 2 à 22 points et la piste prend l'`--accent` en fondu (`--duration-base`, `--ease-out`) pendant
//! que le geste de la zone part (elle mène à `/octave`).
use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{Animation, AnimationExt, BoxShadow, Div, ElementId, Hsla, Stateful, div, point, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};

thread_local! {
    /// L'instant où la bascule a été allumée (au clic) et le numéro de ce clic ; elle s'éteint une
    /// fois Octave quitté.
    static ON_AT: Cell<Option<(Instant, u64)>> = const { Cell::new(None) };
}

/// Le clic : la bascule s'allume (son animation part au prochain rendu).
pub fn switch_on() {
    let count = ON_AT.get().map_or(0, |(_, count)| count + 1);
    ON_AT.set(Some((Instant::now(), count)));
}

/// Allumée depuis cet instant — tant qu'Octave est ouvert, ou le temps d'y aller.
fn on_since(in_octave: bool) -> Option<(Instant, u64)> {
    ON_AT
        .get()
        .filter(|(at, _)| in_octave || at.elapsed() < Duration::from_secs(2))
}

/// La bascule, éteinte ou allumée (le glissement se joue une fois, depuis le clic).
pub fn octave_switch(in_octave: bool) -> Stateful<Div> {
    let p = theme::palette();
    let since = on_since(in_octave);
    let thumb = div()
        .absolute()
        .top(px(2.0))
        .left(px(2.0))
        .size(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(hex(0xFFFFFF))
        .shadow(vec![BoxShadow {
            color: Hsla::from(hex_alpha(0, 0.4)),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(3.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .child(icon(
            Icon::OctaveGlyph,
            px(18.0),
            if since.is_some() {
                p.brand_accent_dark
            } else {
                hex(0x3D3249)
            },
        ));
    // `.octave-switch-track::before` : l'accent, sous le pouce, qui paraît en fondu.
    let accent = div().absolute().inset_0().rounded(theme::RADIUS_PILL).bg(p.accent);
    let mut track = div()
        .id("nav-octave-track")
        .relative()
        .w(px(50.0))
        .h(px(30.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_strong)
        .border_1()
        .border_color(p.border_subtle)
        .hover(move |style| style.border_color(p.border_strong));
    track = match since {
        None => track.child(thumb),
        Some((at, stamp)) => {
            let run = Animation::new(theme::DURATION_BASE).with_easing(theme::ease_out());
            // Le glissement part du clic, pas du rendu : un rendu tardif ne le rejoue pas en entier.
            let done = at.elapsed() >= theme::DURATION_BASE;
            let from_accent = ElementId::Name(format!("octave-accent-{stamp}").into());
            let from_thumb = ElementId::Name(format!("octave-thumb-{stamp}").into());
            if done {
                track.child(accent).child(thumb.left(px(22.0)))
            } else {
                track
                    .child(accent.with_animation(from_accent, run.clone(), |el, t| el.opacity(t)))
                    .child(thumb.with_animation(from_thumb, run, |el, t| el.left(px(2.0 + 20.0 * t))))
            }
        }
    };
    div()
        .id("nav-octave")
        .relative()
        .h(px(36.0))
        .flex()
        .flex_none()
        .items_center()
        .cursor_pointer()
        .child(track)
}
