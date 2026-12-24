//! Ce qui PART (`glass_split/linger.rs` y repasse, même si l'app ne dessine plus rien). Deux cas, à ne pas confondre :
//!
//! - **le verre reprend son HABIT** (sa page va bouger, le budget est plein) : la page montre déjà la même chose. Sa couche
//!   « dessus » s'attarde en place le temps que cette page soit à l'écran, sinon son texte disparaît une ou deux trames
//!   avant qu'elle n'arrive. Pas le verre : il montrerait ce texte en double, grossi ;
//! - **la surface est PARTIE** (un menu refermé) : rien ne la remplace. Son contenu seul, attardé, restait posé sur la page
//!   nue : les lignes d'un menu sur le grand titre de l'accueil (24/12). Verre, matière et contenu s'éteignent ENSEMBLE.
use std::time::Instant;

use gpui_apple::metal_renderer::glass_split::LINGER;
use tentacle_gpui_kit::device;
use tentacle_gpui_kit::glass::{APPEARS, GlassRole, GlassSpec, leaves};

use super::native::{Overlay, Region};

/// Ce verre s'en va-t-il en fondu, son contenu avec lui ? Une SURFACE (un menu, un panneau, une feuille) que la scène
/// ne montre plus, et qu'on voyait encore : celui d'une page qui part s'est déjà éteint (`voyage`). PUR, testé.
pub(super) fn parts(declared: bool, spec: Option<GlassSpec>, opacity: f64) -> bool {
    !declared && opacity > 0.5 && spec.is_some_and(|spec| spec.role == GlassRole::Surface && !spec.blur)
}

/// Une surface qui s'éteint.
struct Parting {
    since: Instant,
    region: Region,
    content: Option<Overlay>,
}

/// Elles se retirent de la fenêtre en partant d'ici (`Drop`).
#[derive(Default)]
pub(super) struct Leaving {
    contents: Vec<(Instant, Overlay)>,
    surfaces: Vec<Parting>,
}

impl Leaving {
    /// Une couche dont la page reprend le contenu.
    pub fn content(&mut self, overlay: Overlay, now: Instant) {
        self.contents.push((now, overlay));
    }

    /// Une surface refermée, avec ce qu'elle portait. Mouvement réduit : d'un coup.
    pub fn surface(&mut self, region: Region, content: Option<Overlay>, now: Instant) {
        if !device::reduced_motion() {
            self.surfaces.push(Parting {
                since: now,
                region,
                content,
            });
        }
    }

    /// Retire ce qui s'est assez attardé, éteint un peu plus ce qui part.
    pub fn sweep(&mut self, now: Instant) {
        self.contents
            .retain(|(since, _)| now.saturating_duration_since(*since) < LINGER);
        self.surfaces.retain(|parting| {
            let elapsed = now.saturating_duration_since(parting.since);
            let seen = f64::from(leaves(elapsed, APPEARS));
            parting.region.fade(seen);
            if let Some(content) = &parting.content {
                content.fade(seen);
            }
            elapsed < APPEARS
        });
    }

    pub fn is_empty(&self) -> bool {
        self.contents.is_empty() && self.surfaces.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{GlassSpec, parts};

    #[test]
    fn only_a_closed_panel_leaves_with_what_it_carries() {
        let menu = Some(GlassSpec::surface());
        assert!(parts(false, menu, 1.0), "refermé : la page ne reprend rien de lui");
        assert!(
            !parts(true, menu, 1.0),
            "il retrouve son habit : son contenu l'attend dans la page"
        );
        assert!(!parts(false, menu, 0.1), "sa page partait, il s'était éteint avant");
        assert!(!parts(false, Some(GlassSpec::blur()), 1.0));
        assert!(!parts(false, Some(GlassSpec::bar()), 1.0));
        assert!(!parts(false, None, 1.0));
    }
}
