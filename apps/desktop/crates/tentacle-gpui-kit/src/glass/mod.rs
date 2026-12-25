//! LE VERRE — la primitive UNIQUE du Liquid Glass du bureau (session `verre`).
//!
//! Une zone ne peint jamais son verre : elle pose une SURFACE, `glass::surface(id, spec)`, à la place
//! de `div()` — mêmes styles, mêmes enfants, mêmes gestes. Ce que la surface peint (fond, liseré,
//! ombre) est son HABIT : le rendu sans verre, au pixel près, celui de la référence verre coupé.
//!
//! Verre allumé (macOS 26, réglage « Liquid Glass » d'Apparence, allumé d'office comme la 1.50.0),
//! la surface déclare son verre dans la scène (`sentinel`) ; le rendu de GPUI, retouché
//! (`apps/desktop/vendor/gpui-pre-apple`), découpe l'image : la page sous un VRAI `NSGlassEffectView`
//! (classe publique d'AppKit, posé par la coquille), le contenu de la surface net par-dessus. La
//! coquille choisit les verres vivants (budget de 8, jamais de verre sur du verre) ; une surface qui
//! n'est pas retenue garde son habit. Ailleurs (verre coupé, macOS < 26, Windows, Linux) : rien de
//! déclaré, la surface EST la `div` d'avant.
/// Un verre paraît en fondu.
mod appear;
mod habit;
/// Les encres du contenu posé sur le verre (menus, palette).
pub mod ink;
/// La preuve de lisibilité des surfaces (pire contraste sur tout dessous).
pub mod legibility;
#[cfg(test)]
mod parting_images_tests;
#[cfg(test)]
mod parting_tests;
mod registry;
mod sentinel;
pub mod setting;
mod surface;

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::Rgba;

pub use appear::{APPEARS, Appearing, leaves};
pub use registry::{note_frame, spec_of};
pub use sentinel::{SENTINEL_END, SENTINEL_HABIT, SENTINEL_HUE, SENTINEL_ID_SCALE, SENTINEL_START};
pub use surface::{GlassSurface, surface};

/// Le rang d'une surface dans le budget (la référence : surface > barre > contrôle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GlassRole {
    /// Un petit contrôle (bouton, pastille sur une image).
    Control,
    /// Une barre (barre du haut, dock d'Octave).
    Bar,
    /// Une surface : menu, palette, feuille, modale, avis, panneau.
    Surface,
}

/// La matière du verre natif (`NSGlassEffectViewStyle`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GlassStyle {
    /// `Regular` : le verre des barres et des menus.
    Regular,
    /// `Clear` : plus transparent, pour ce qui est posé sur une image ou la vidéo.
    Clear,
}

/// Ce qu'une surface demande au verre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassSpec {
    pub role: GlassRole,
    pub style: GlassStyle,
    /// La teinte posée DANS le verre (`tintColor`) ; `None` : le verre du système (la référence :
    /// `--lg-native-tint-regular` est transparent).
    pub tint: Option<Rgba>,
    /// Le rayon du VERRE quand il diffère de l'habit (la référence en verre : menu 16, feuille 28,
    /// avis 16 — `--lg-radius-*`) ; `None` : celui de l'habit.
    pub radius: Option<f32>,
    /// Un verre SOMBRE quel que soit le thème (les menus du lecteur sur la vidéo : `.pl-panel`).
    pub dark: bool,
    /// Un FLOU du système et non un verre (le voile des modales : `backdrop-filter: blur(20px)` de
    /// la référence, que GPUI ne sait pas faire) ; ce qu'il porte reste peint par-dessus.
    pub blur: bool,
    /// Jamais de verre : la surface se peint comme la `div` d'avant, même verre allumé.
    pub off: bool,
    /// Un panneau GIVRÉ posé sur une image (`.lg-content-frosted` : les outils d'une bibliothèque) :
    /// le ton du THÈME, jamais mesuré, et ses encres faibles relevées à `--lg-frost-glyph-secondary`.
    pub frosted: bool,
    /// Sa matière est peinte SOUS lui (`GlassSurface::plate`) : son style est celui qu'il dit, son ton
    /// celui du thème — ni mesuré, ni corrigé.
    pub plated: bool,
    /// La couleur de cette matière, telle qu'elle vient d'être peinte : la page ne la peint plus dès que la
    /// surface est partie, la coquille la garde sous le verre le temps qu'ils s'éteignent ensemble.
    pub backing: Option<Rgba>,
}

impl GlassSpec {
    pub const fn new(role: GlassRole) -> Self {
        Self {
            role,
            style: GlassStyle::Regular,
            tint: None,
            radius: None,
            dark: false,
            blur: false,
            off: false,
            frosted: false,
            plated: false,
            backing: None,
        }
    }

    /// Un menu, une palette, une feuille, un avis, un panneau.
    pub const fn surface() -> Self {
        Self::new(GlassRole::Surface)
    }

    /// Une barre (barre du haut, dock).
    pub const fn bar() -> Self {
        Self::new(GlassRole::Bar)
    }

    /// Le flou d'un voile (modale) : son contenu — la couleur du voile, la feuille — par-dessus.
    pub const fn blur() -> Self {
        let mut spec = Self::new(GlassRole::Surface);
        spec.blur = true;
        spec
    }

    pub const fn clear(mut self) -> Self {
        self.style = GlassStyle::Clear;
        self
    }

    pub const fn tint(mut self, tint: Rgba) -> Self {
        self.tint = Some(tint);
        self
    }

    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Jamais de verre (une variante qu'on compare : le voile des modales sans flou).
    pub const fn off(mut self) -> Self {
        self.off = true;
        self
    }

    /// Un panneau givré au ton du thème (`.lg-content-frosted`).
    pub const fn frosted(mut self) -> Self {
        self.frosted = true;
        self
    }

    /// Un verre sombre quel que soit le thème (ce qui flotte sur la vidéo).
    pub const fn dark(mut self) -> Self {
        self.dark = true;
        self
    }
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static HELD: AtomicBool = AtomicBool::new(false);

/// Le verre est-il allumé dans cette app (système capable ET réglage allumé) ? Posé par la
/// coquille ; une bascule redessine les fenêtres (`App::refresh_windows`).
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed) && !HELD.load(Ordering::Relaxed)
}

/// L'ouverture montre la page RÉDUITE dans l'écran de la mascotte : un verre natif, posé par-dessus la fenêtre à
/// l'échelle 1, n'y a pas sa place. Tant qu'il est retenu, chaque surface est son habit ; à appeler avec un
/// rafraîchissement de la fenêtre quand on le rend : il paraît alors en fondu.
pub fn hold(on: bool) {
    if HELD.swap(on, Ordering::Relaxed) && !on {
        appear::release();
    }
}

/// La coquille dit si le verre est allumé (au démarrage, puis à chaque bascule du réglage).
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}
