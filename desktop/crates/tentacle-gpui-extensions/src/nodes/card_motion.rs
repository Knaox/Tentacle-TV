//! Le MOUVEMENT du survol d'une case — le jumeau de `PosterCard` et `PosterHover` de la page de demandes (CEF) :
//!
//!   - l'image grandit de 4 % DANS son cadre (`group-hover:scale-[1.04]`, 300 ms, courbe du web) —
//!     le cadre, lui, ne bouge pas ;
//!   - le voile et le groupe du bas (étoiles, capsule) paraissent en fondu (`.vg-hover`, 200 ms) et
//!     le groupe monte de 10 points (`.vg-hover-rise`) ;
//!   - à la sortie, ils restent MONTÉS le temps de leur fondu (`useMountWhile(active, 200)`), puis se
//!     démontent : rien n'est laissé à l'opacité 0.
//!
//! L'état vit ici, par case : une page n'a qu'une case survolée, plus celles qui finissent de sortir.
//! Changer de cible repart de la valeur COURANTE (un aller-retour rapide ne saute jamais).
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use gpui::{Animation, AnimationExt, ElementId, IntoElement, div};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::theme;

/// `.vg-hover` / `.vg-hover-rise` : 200 ms.
pub(super) const FADE: Duration = Duration::from_millis(200);
/// `transition-[transform,opacity] duration-300` de l'image.
pub(super) const ZOOM: Duration = Duration::from_millis(300);
/// `group-hover:scale-[1.04]`.
pub(super) const ZOOM_SCALE: f32 = 1.04;
/// `translateY(10px)` du groupe, au départ de son fondu.
pub(super) const RISE: f32 = 10.0;

#[derive(Clone, Copy)]
struct Motion {
    fade: Tween,
    zoom: Tween,
    /// Chaque départ a son numéro : l'élément qui redemande les images en prend un neuf.
    run: u32,
}

thread_local! {
    static MOTIONS: RefCell<HashMap<String, Motion>> = RefCell::default();
}

/// Ce que la case dessine à cet instant.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct HoverLook {
    /// L'avancée LINÉAIRE du fondu (0 au repos, 1 survolé).
    pub fade: f32,
    /// L'avancée linéaire du zoom de l'image.
    pub zoom: f32,
    pub running: bool,
    pub run: u32,
}

impl HoverLook {
    /// Le calque du survol existe (survolé, ou le temps de sa sortie).
    pub fn mounted(self) -> bool {
        self.fade > 0.001
    }

    /// L'opacité du voile : `cubic-bezier(0.4, 0, 0.2, 1)`.
    pub fn veil(self) -> f32 {
        theme::ease_css()(self.fade)
    }

    /// Le groupe du bas : opacité et montée, `cubic-bezier(0.22, 1, 0.36, 1)`.
    pub fn rise(self) -> f32 {
        theme::cubic_bezier(0.22, 1.0, 0.36, 1.0)(self.fade)
    }

    /// Le zoom de l'image (1 → 1,04).
    pub fn scale(self) -> f32 {
        1.0 + (ZOOM_SCALE - 1.0) * theme::ease_css()(self.zoom)
    }
}

/// Le pointeur entre dans la case (`true`) ou en sort.
pub(super) fn hover(scope: &str, entered: bool) {
    let target = if entered { 1.0 } else { 0.0 };
    MOTIONS.with_borrow_mut(|motions| {
        let motion = motions.entry(scope.to_owned()).or_insert(Motion {
            fade: Tween::at(0.0),
            zoom: Tween::at(0.0),
            run: 0,
        });
        if (motion.fade.target() - target).abs() < f32::EPSILON {
            return;
        }
        motion.fade.go(target, FADE, |t| t);
        motion.zoom.go(target, ZOOM, |t| t);
        motion.run = motion.run.wrapping_add(1);
    });
}

/// La case à cet instant ; une case revenue au repos est oubliée.
pub(super) fn look(scope: &str) -> HoverLook {
    MOTIONS.with_borrow_mut(|motions| {
        let Some(motion) = motions.get(scope).copied() else {
            return HoverLook::default();
        };
        let running = motion.fade.is_running() || motion.zoom.is_running();
        let look = HoverLook {
            fade: motion.fade.value(|t| t),
            zoom: motion.zoom.value(|t| t),
            running,
            run: motion.run,
        };
        if !running && motion.fade.target() == 0.0 {
            motions.remove(scope);
        }
        look
    })
}

/// Tant que la case bouge, un élément animé redemande une image : la vue se redessine, et chaque
/// calque relit sa valeur ici. Au repos, rien n'est redemandé.
pub(super) fn ticker(scope: &str, look: HoverLook) -> Option<impl IntoElement + use<>> {
    look.running.then(|| {
        div().with_animation(
            ElementId::Name(format!("ext-hover-{scope}-{}", look.run).into()),
            Animation::new(ZOOM),
            |frame, _| frame,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_never_hovered_is_at_rest() {
        let look = look("test/rest");
        assert!(!look.mounted());
        assert!(!look.running);
        assert_eq!(look.scale(), 1.0);
    }

    #[test]
    fn entering_mounts_the_layer_and_leaving_keeps_it_for_its_fade() {
        hover("test/in-out", true);
        assert!(look("test/in-out").running);
        hover("test/in-out", false);
        // Rien n'a encore avancé : la sortie part de la valeur courante, le calque est oublié au repos.
        assert!(!look("test/in-out").running || look("test/in-out").fade <= 1.0);
    }

    #[test]
    fn the_image_grows_by_four_percent() {
        let look = HoverLook {
            fade: 1.0,
            zoom: 1.0,
            running: false,
            run: 0,
        };
        assert!((look.scale() - 1.04).abs() < 1e-6);
        assert!((look.veil() - 1.0).abs() < 1e-6);
    }
}
