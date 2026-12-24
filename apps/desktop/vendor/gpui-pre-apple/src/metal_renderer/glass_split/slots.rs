//! TENTACLE (retouche n° 1, « Mue ») — QUELLE COUCHE pour quoi, d'une image à l'autre.
//!
//! Un niveau n'avait qu'UNE couche, à l'enveloppe de tous ses contenus. Quand la barre de filtres retrouvait son verre,
//! celle qui montrait la colonne s'étendait à toute la fenêtre, avec dedans, le temps d'une trame, l'image d'avant : la
//! colonne étirée, écrasée, ou remontée. Chaque verre a maintenant SA couche, reconnue à son identifiant : la colonne
//! garde la sienne, à la même place, quoi qu'il arrive autour. Une couche vide ne se crée pas.
use gpui::{Bounds, ScaledPixels, Scene};
use objc2_quartz_core::CAMetalLayer;

use super::super::MetalRenderer;
use super::assign::FREE;
use super::sample::Texture;
use super::{LiveGlass, OverlayLayer, layer, local};

/// Ce que montre une couche : sa dernière image présentée, à quelle place, et cette image.
pub(super) type Shown = Option<(Scene, Bounds<ScaledPixels>, Texture)>;

/// La clé d'une couche libre ; celle d'un verre tient dans 24 bits.
const FREE_KEY: u32 = 0xFF00_0000;

/// Les codes de `assign` à remplir, dans l'ordre : le contenu de chaque verre, puis la couche libre de chaque niveau.
pub(super) fn codes(live: &[LiveGlass], top: u8, out: &mut Vec<u8>) {
    out.clear();
    out.extend(1..=live.len() as u8);
    out.extend((1..=top).map(|level| FREE + level));
}

fn empty(scene: &Scene) -> bool {
    super::assign::lengths(scene).iter().all(|length| *length == 0)
}

/// Les couches de cette image : `scenes[i]` est ce qui va dans `layers[i]`, décalé à son origine. Une couche connue garde
/// son image ; une nouvelle naît sans.
#[allow(clippy::too_many_arguments)]
pub(super) fn settle(
    renderer: &MetalRenderer,
    page_layer: &CAMetalLayer,
    live: &[LiveGlass],
    codes: &[u8],
    scenes: &mut [Scene],
    layers: &mut Vec<OverlayLayer>,
    shown: &mut Vec<Shown>,
) {
    let page = page_layer.drawableSize();
    let page = (page.width as f32, page.height as f32);
    let (mut old_layers, mut old_shown) = (std::mem::take(layers), std::mem::take(shown));
    for (index, code) in codes.iter().enumerate() {
        if empty(&scenes[index]) {
            continue;
        }
        let glass = (*code < FREE).then(|| &live[*code as usize - 1]);
        let (key, level) = match glass {
            Some(glass) => (glass.region.id, glass.level),
            None => (FREE_KEY | u32::from(*code - FREE), *code - FREE),
        };
        // Les scènes pleines passent devant : `scenes[i]` reste celle de `layers[i]`.
        let at = layers.len();
        scenes.swap(at, index);
        let scene = &mut scenes[at];
        let frame = match glass {
            Some(glass) => local::frame_in(scene, page, &glass.region.clip),
            None => local::frame_of(scene, page),
        }
        .unwrap_or_default();
        local::shift(scene, frame.origin.x.0, frame.origin.y.0);
        let (known, image) = match old_layers.iter().position(|layer| layer.key == key) {
            Some(at) => (old_layers.swap_remove(at).layer, old_shown.swap_remove(at)),
            None => (layer::new_overlay(renderer, page_layer), None),
        };
        layer::fit(&known, page_layer, frame);
        layers.push(OverlayLayer { layer: known, frame, key, level, free: glass.is_none() });
        shown.push(image);
    }
}
