//! TENTACLE (retouche n° 4, M-10 de la vague 4M) — une page IDENTIQUE à celle de l'écran ne se redessine pas.
//!
//! GPUI ne compare pas ses scènes : toute vue qui se réveille (`cx.notify()`) fait rendre et présenter la
//! page entière, même quand rien n'a changé. Mesuré : pendant une lecture, commandes cachées, la page se
//! redessine 6,8 fois par seconde — sa couche garde deux images en réserve au lieu d'une (20 Mo de plus
//! pour 1440 × 900 points à l'échelle 2, `drawable_rest`) et le processeur graphique rend la même image
//! pendant tout le film.
//!
//! Ici : la page présentée est gardée (ses primitives VISIBLES, en octets — elles sont `repr(C)` sans
//! bourrage, GPUI les relit déjà ainsi pour ses tampons d'instances), avec la taille de la couche et
//! l'état de l'atlas. Une page demandée ensuite qui a les MÊMES primitives visibles, la même taille et le
//! même atlas ne se rend ni ne se présente : la couche montre déjà cette image. Une primitive d'opacité
//! NULLE ne laisse aucun pixel et ne compte pas : les commandes cachées du lecteur sont peintes à
//! l'opacité zéro (GPUI n'élague pas), avec une heure et une barre qui changent à chaque pas. Jamais
//! épargnées :
//! - une image qui porte un CHEMIN visible ou une SURFACE vidéo (leur contenu ne se lit pas dans la scène) ;
//! - une image d'une RAFALE (moins de `rule::BURST` après la précédente) : GPUI représente exprès la même
//!   image à la cadence de l'écran pendant une seconde après un geste ;
//! - une image avec du VERRE vivant (`glass_split`) : la page y sert aussi à mesurer le ton sous les verres ;
//! - après tout changement de l'atlas (une image ou un glyphe entré ou sorti : mêmes primitives, autres
//!   pixels), de taille ou de transparence.
//! `TENTACLE_SAME_PAGE=off` : tout se redessine (le témoin d'une mesure) ; `=trace` : le compte est dit.
pub(crate) mod rule;

use std::slice;
use std::sync::OnceLock;
use std::time::Instant;

use gpui::{MonochromeSprite, PolychromeSprite, Quad, Scene, Shadow, SubpixelSprite, Underline};
use objc2_core_foundation::CGSize;

use rule::bytes_of;

/// La page à l'écran : ses primitives, la taille de sa couche, l'état de l'atlas, son heure.
#[derive(Default)]
pub(super) struct SamePage {
    /// Ce qui suit décrit bien l'image à l'écran (faux : rien à comparer, la prochaine se dessine).
    valid: bool,
    at: Option<Instant>,
    size: (f64, f64),
    atlas: u64,
    shadows: Vec<Shadow>,
    quads: Vec<Quad>,
    underlines: Vec<Underline>,
    monochrome: Vec<MonochromeSprite>,
    subpixel: Vec<SubpixelSprite>,
    polychrome: Vec<PolychromeSprite>,
    /// Banc : les images épargnées, les images dessinées.
    spared: u64,
    drawn: u64,
}

/// `TENTACLE_SAME_PAGE`, lue une fois.
fn mode() -> Option<&'static str> {
    static MODE: OnceLock<Option<String>> = OnceLock::new();
    MODE.get_or_init(|| std::env::var("TENTACLE_SAME_PAGE").ok()).as_deref()
}

/// Une primitive laisse-t-elle un pixel ? (Opacité nulle : rien — le mélange garde le fond tel quel.)
fn quad_shows(quad: &Quad) -> bool {
    !(quad.background.is_transparent() && quad.border_color.is_transparent())
}
fn shadow_shows(shadow: &Shadow) -> bool {
    !shadow.color.is_transparent()
}
fn underline_shows(underline: &Underline) -> bool {
    !underline.color.is_transparent()
}
fn monochrome_shows(sprite: &MonochromeSprite) -> bool {
    !sprite.color.is_transparent()
}
fn subpixel_shows(sprite: &SubpixelSprite) -> bool {
    !sprite.color.is_transparent()
}
fn polychrome_shows(sprite: &PolychromeSprite) -> bool {
    sprite.opacity != 0.0
}

/// La scène porte-t-elle ce qui ne se compare pas : un chemin visible, une surface vidéo ?
fn opaque_to_us(scene: &Scene) -> bool {
    !scene.surfaces.is_empty() || scene.paths.iter().any(|path| !path.color.is_transparent())
}

/// Les primitives visibles de `list` sont-elles, dans l'ordre, celles de `kept` ?
fn same_visible<T: Copy>(kept: &[T], list: &[T], shows: fn(&T) -> bool) -> bool {
    let mut kept = kept.iter();
    for item in list.iter().filter(|item| shows(item)) {
        match kept.next() {
            Some(seen) if bytes_of(slice::from_ref(seen)) == bytes_of(slice::from_ref(item)) => {}
            _ => return false,
        }
    }
    kept.next().is_none()
}

/// Garde les primitives visibles de `list` ; leur poids en octets.
fn keep_visible<T: Copy>(kept: &mut Vec<T>, list: &[T], shows: fn(&T) -> bool) -> usize {
    kept.clear();
    kept.extend(list.iter().filter(|item| shows(item)).copied());
    bytes_of(kept).len()
}

impl SamePage {
    /// `scene` est-elle l'image que la couche montre déjà, hors rafale ? Alors rien n'est à dessiner.
    pub(super) fn spared(&mut self, scene: &Scene, size: CGSize, atlas: u64, now: Instant) -> bool {
        if !self.valid || mode() == Some("off") {
            return false;
        }
        let same = self.size == (size.width, size.height)
            && self.atlas == atlas
            && !opaque_to_us(scene)
            && same_visible(&self.shadows, &scene.shadows, shadow_shows)
            && same_visible(&self.quads, &scene.quads, quad_shows)
            && same_visible(&self.underlines, &scene.underlines, underline_shows)
            && same_visible(&self.monochrome, &scene.monochrome_sprites, monochrome_shows)
            && same_visible(&self.subpixel, &scene.subpixel_sprites, subpixel_shows)
            && same_visible(&self.polychrome, &scene.polychrome_sprites, polychrome_shows);
        let since = self.at.map_or_else(Default::default, |at| now.saturating_duration_since(at));
        let spared = rule::spared(same, since);
        if spared {
            self.spared += 1;
            if mode() == Some("trace") && self.spared.is_multiple_of(20) {
                eprintln!("[mémoire] page inchangée : {} images épargnées", self.spared);
            }
        }
        spared
    }

    /// `scene` vient d'être rendue pour l'écran : elle devient l'image à comparer.
    pub(super) fn shown(&mut self, scene: &Scene, size: CGSize, atlas: u64, now: Instant) {
        self.valid = false;
        self.at = Some(now);
        if opaque_to_us(scene) {
            return;
        }
        // Une page chargée change d'une image à l'autre : rien n'en est gardé (ni copié).
        let raw = bytes_of(&scene.shadows).len()
            + bytes_of(&scene.quads).len()
            + bytes_of(&scene.underlines).len()
            + bytes_of(&scene.monochrome_sprites).len()
            + bytes_of(&scene.subpixel_sprites).len()
            + bytes_of(&scene.polychrome_sprites).len();
        if raw > 4 * rule::MAX_BYTES {
            return;
        }
        let weight = keep_visible(&mut self.shadows, &scene.shadows, shadow_shows)
            + keep_visible(&mut self.quads, &scene.quads, quad_shows)
            + keep_visible(&mut self.underlines, &scene.underlines, underline_shows)
            + keep_visible(&mut self.monochrome, &scene.monochrome_sprites, monochrome_shows)
            + keep_visible(&mut self.subpixel, &scene.subpixel_sprites, subpixel_shows)
            + keep_visible(&mut self.polychrome, &scene.polychrome_sprites, polychrome_shows);
        if mode() == Some("trace") {
            self.drawn += 1;
            if self.drawn.is_multiple_of(100) {
                eprintln!(
                    "[mémoire] page dessinée {} fois : visibles — {} quads, {} glyphes, {} images, {} ombres ({} octets)",
                    self.drawn,
                    self.quads.len(),
                    self.monochrome.len() + self.subpixel.len(),
                    self.polychrome.len(),
                    self.shadows.len(),
                    weight
                );
            }
        }
        if weight > rule::MAX_BYTES {
            return;
        }
        self.size = (size.width, size.height);
        self.atlas = atlas;
        self.valid = true;
    }

    /// L'image à l'écran n'est plus connue (verre vivant, rendu manqué, transparence changée).
    pub(super) fn forget(&mut self) {
        self.valid = false;
    }
}
