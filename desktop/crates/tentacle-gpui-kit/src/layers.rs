//! Les CALQUES DE RACINE : ce qui vit HORS des routes, au-dessus de la page, pour toute la fenêtre
//! — la scène du lecteur (elle survit à la navigation : PiP), puis les recouvrements (avis,
//! modales). Une crate pose son calque dans son `init` ; la coquille les rend après la page, dans
//! l'ordre de leur rang.
//!
//! ```ignore
//! layers::register(cx, layers::PLAYER, |window, cx| tentacle_gpui_player::stage(window, cx));
//! ```
use std::rc::Rc;

use gpui::{AnyElement, App, Global, Window};

/// Les rangs, du dessous au dessus.
pub const PLAYER: u16 = 100;
pub const OVERLAY: u16 = 200;
/// Les MODALES (et la palette de recherche) : au-dessus des panneaux flottants (chat de Watch
/// Together, cloche), comme le portail d'une `Modal` de la référence ; sous les avis.
pub const MODAL: u16 = 250;
pub const TOAST: u16 = 300;

type Layer = Rc<dyn Fn(&mut Window, &mut App) -> Option<AnyElement>>;

#[derive(Default)]
struct RootLayers(Vec<(u16, Layer)>);

impl Global for RootLayers {}

/// Pose un calque de racine ; `None` au rendu : rien à montrer (aucune lecture ouverte).
pub fn register(cx: &mut App, rank: u16, layer: impl Fn(&mut Window, &mut App) -> Option<AnyElement> + 'static) {
    let layers = cx.default_global::<RootLayers>();
    layers.0.push((rank, Rc::new(layer)));
    layers.0.sort_by_key(|(rank, _)| *rank);
}

/// Les calques à rendre, du dessous au dessus (la coquille seule l'appelle).
pub fn render(window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let layers: Vec<Layer> = cx
        .try_global::<RootLayers>()
        .map(|layers| layers.0.iter().map(|(_, layer)| layer.clone()).collect())
        .unwrap_or_default();
    layers.into_iter().filter_map(|layer| layer(window, cx)).collect()
}
