//! Les FEUX de macOS au-dessus de la vidéo. La scène va bord à bord : fermer, réduire, agrandir se
//! posent donc sur l'image, et s'effacent AVEC les commandes, comme dans les lecteurs d'Apple — ils
//! reparaissent au premier mouvement. Ailleurs (Windows, Linux) le cadre est celui du système : rien.
//!
//! ⚠️ Ils reviennent TOUJOURS : en plein écran (leur barre descend du bord de l'écran), pendant
//! l'attente et sur un écran de panne, réduit en incrustation, la lecture fermée, et à toute autre
//! adresse (`follow_route`, le filet de sécurité). Une fenêtre sans feux ne se fermerait plus.

use gpui::{InteractiveElement, IntoElement, MouseButton, Pixels, Styled, Window, div};
use tentacle_gpui_kit::{page, theme};

/// Les adresses qui jouent une vidéo bord à bord.
fn plays(path: &str) -> bool {
    path.starts_with("/watch/") || path == "/trailer"
}

/// L'adresse a changé : ailleurs que sur une vidéo, les feux sont là.
pub(super) fn follow_route(path: &str) {
    if !plays(path) {
        restore();
    }
}

/// L'opacité des feux à cette image. Une scène QUITTÉE, dessinée encore le temps de sa sortie, n'y
/// touche plus.
pub(crate) fn show(window: &Window, level: f32) {
    if page::speaks() {
        native::set(window, if window.is_fullscreen() { 1.0 } else { level });
    }
}

/// Les feux entièrement là.
pub(crate) fn restore() {
    native::restore();
}

/// Ce que les feux prennent en haut de la scène ; rien sans eux.
fn strip(window: &Window) -> Pixels {
    if window.is_fullscreen() {
        gpui::px(0.0)
    } else {
        theme::BAND_HEIGHT
    }
}

/// La poignée de la fenêtre : la bande des feux se TIRE pour la déplacer, un double clic l'agrandit —
/// comme une barre de titre, invisible.
pub(crate) fn grip(window: &Window) -> Option<impl IntoElement + use<>> {
    let height = strip(window);
    (height > gpui::px(0.0)).then(|| {
        div()
            .id("player-grip")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(height)
            .occlude()
            .on_mouse_down(MouseButton::Left, |event, window, _| {
                if event.click_count == 2 {
                    window.titlebar_double_click();
                } else {
                    window.start_window_move();
                }
            })
    })
}

#[cfg(target_os = "macos")]
mod native {
    use std::cell::RefCell;

    use gpui::Window;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSButton, NSWindowButton};

    use crate::video::surface::WindowAnchor;

    const LIGHTS: [NSWindowButton; 3] = [
        NSWindowButton::CloseButton,
        NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton,
    ];

    thread_local! {
        /// Les feux qu'on a pâlis, et à combien. Vide : ils sont entiers.
        static PALE: RefCell<Option<(Vec<Retained<NSButton>>, f32)>> = const { RefCell::new(None) };
    }

    pub(super) fn set(window: &Window, level: f32) {
        // Par centièmes : le système n'est pas rappelé pour rien.
        let level = (level.clamp(0.0, 1.0) * 100.0).round() / 100.0;
        if level >= 1.0 {
            return restore();
        }
        PALE.with_borrow_mut(|pale| {
            if pale.is_none() {
                let Some(host) = WindowAnchor::of(window).and_then(|anchor| anchor.view().window()) else {
                    return;
                };
                let lights = LIGHTS
                    .iter()
                    .filter_map(|light| host.standardWindowButton(*light))
                    .collect();
                *pale = Some((lights, 1.0));
            }
            if let Some((lights, shown)) = pale.as_mut().filter(|(_, shown)| *shown != level) {
                for light in lights.iter() {
                    light.setAlphaValue(f64::from(level));
                }
                *shown = level;
            }
        });
    }

    pub(super) fn restore() {
        if let Some((lights, _)) = PALE.take() {
            for light in &lights {
                light.setAlphaValue(1.0);
            }
        }
    }

    /// Banc : l'opacité que portent les feux.
    #[cfg(feature = "bench")]
    pub(super) fn shown() -> f32 {
        PALE.with_borrow(|pale| pale.as_ref().map_or(1.0, |(_, level)| *level))
    }
}

#[cfg(not(target_os = "macos"))]
mod native {
    pub(super) fn set(_: &gpui::Window, _: f32) {}
    pub(super) fn restore() {}
    #[cfg(feature = "bench")]
    pub(super) fn shown() -> f32 {
        1.0
    }
}

/// Banc : un repère dont la LARGEUR est l'opacité des feux (100 : entiers), lu par `find`.
#[cfg(feature = "bench")]
pub(crate) fn probe() -> impl IntoElement {
    use gpui::ParentElement;
    div()
        .absolute()
        .top_0()
        .left_0()
        .w(gpui::px(native::shown() * 100.0))
        .h(gpui::px(1.0))
        .children(tentacle_gpui_kit::bench::probe("player.lights"))
}

#[cfg(test)]
mod tests {
    use super::plays;

    #[test]
    fn only_a_playing_page_may_dim_the_lights() {
        assert!(plays("/watch/7df9ae54") && plays("/trailer"));
        for path in [
            "/",
            "/media/7df9ae54",
            "/trailers",
            "/watchlist",
            "/watch-together",
            "/dev/lecture",
        ] {
            assert!(!plays(path), "{path}");
        }
    }
}
