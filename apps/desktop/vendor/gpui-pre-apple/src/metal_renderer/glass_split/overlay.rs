//! TENTACLE (retouche n° 1) — l'image découpée : la page dans la couche de GPUI, les verres posés
//! par l'hôte, le contenu de chaque niveau dans sa couche « dessus ».
//!
//! Les couches « dessus » ont la taille de ce qu'elles montrent (`local`), la configuration de la
//! page (appareil, format, espace de couleur), mais ne sont pas opaques. Elles n'existent que tant
//! qu'un verre vit : la dernière image avec du verre les rend, la suivante sans verre les retire.
use std::mem;

use gpui::{Bounds, ScaledPixels, Scene};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_metal::{MTLCommandBuffer, MTLDrawable, MTLPixelFormat, MTLTexture};
use objc2_core_foundation::CGSize;
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer};

use super::super::MetalRenderer;
use super::assign::{self, KINDS};
use super::ink::{InkMap, Inks};
use super::sample::{self, Below, Measures, Request, Texture};
use super::{GlassRegion, LiveGlass, OverlayLayer, local, regions, same, sync, trace, with_host};

/// Ce que la découpe garde d'une image à l'autre (aucune allocation au fil des images).
#[derive(Default)]
pub(crate) struct GlassState {
    regions: Vec<GlassRegion>,
    chosen: Vec<u32>,
    live: Vec<LiveGlass>,
    targets: [Vec<u8>; KINDS],
    page: Scene,
    overlays: Vec<Scene>,
    layers: Vec<OverlayLayer>,
    /// Ce que montre chaque couche « dessus » (sa dernière image présentée), à quelle place, et
    /// cette image (le ton d'un verre posé au-dessus s'y mesure).
    shown: Vec<Option<(Scene, Bounds<ScaledPixels>, Texture)>>,
    /// Les tons mesurés, en route depuis le processeur graphique.
    measures: Measures,
    /// L'image d'avant avait des verres posés (ou des couches « dessus ») à retirer.
    placed: bool,
    /// Banc de D-29 (`trace`) : le numéro de l'image, et ce qui était posé à l'image d'avant.
    frame: u64,
    last_geometry: Vec<(u32, Bounds<ScaledPixels>, Bounds<ScaledPixels>)>,
}

/// Dessine `scene` découpée si elle déclare des verres ; `false` : le chemin de GPUI, tel quel.
pub(crate) fn draw_split(renderer: &mut MetalRenderer, scene: &Scene) -> bool {
    let mut state = mem::take(&mut renderer.glass);
    regions(&scene.quads, &mut state.regions);
    let drew = if state.regions.is_empty() && !state.placed {
        false
    } else {
        draw(renderer, scene, &mut state);
        true
    };
    renderer.glass = state;
    drew
}

fn draw(renderer: &mut MetalRenderer, scene: &Scene, state: &mut GlassState) {
    let Some(page_layer) = renderer.layer.clone() else {
        return;
    };
    let done = state.measures.take();
    if !done.is_empty() {
        with_host(|host| host.measured(&done));
    }
    state.chosen.clear();
    if !state.regions.is_empty() {
        let (regions, chosen) = (&state.regions, &mut state.chosen);
        with_host(|host| host.select(&page_layer, regions, chosen));
    }
    state.live.clear();
    state.live.extend(
        state
            .regions
            .iter()
            .filter(|region| state.chosen.contains(&region.id))
            .map(|region| LiveGlass {
                region: *region,
                level: 0,
            }),
    );
    let top = assign::assign(scene, &mut state.live, &mut state.targets);
    state.live.retain(|glass| glass.level > 0);
    let wanted = if state.live.is_empty() { 0 } else { top as usize };
    while state.layers.len() < wanted {
        state.layers.push(OverlayLayer {
            layer: new_overlay(renderer, &page_layer),
            frame: Bounds::default(),
        });
    }
    state.layers.truncate(wanted);
    state.shown.resize_with(wanted, || None);
    state.overlays.resize_with(wanted, Scene::default);
    let maps: Vec<Option<InkMap>> = state
        .live
        .iter()
        .map(|glass| with_host(|host| host.inks(glass.region.id)).flatten())
        .collect();
    let inks = Inks {
        live: &state.live,
        maps: &maps,
    };
    assign::split_into(scene, &state.targets, &mut state.page, &mut state.overlays, Some(&inks));
    // Chaque couche prend l'enveloppe de son contenu ; son contenu est décalé d'autant.
    let page = page_layer.drawableSize();
    let page = (page.width as f32, page.height as f32);
    for (overlay, scene) in state.layers.iter_mut().zip(&mut state.overlays) {
        overlay.frame = local::frame_of(scene, page).unwrap_or_default();
        local::shift(scene, overlay.frame.origin.x.0, overlay.frame.origin.y.0);
        fit(&overlay.layer, &page_layer, overlay.frame);
    }
    // D-29 : la pose des verres, la page et les couches « dessus » dans UNE transaction (`sync`).
    renderer.glass_sync = sync::enabled();
    state.frame += 1;
    if trace::on() {
        let geometry: Vec<_> = state
            .live
            .iter()
            .map(|g| (g.region.id, g.region.bounds, g.region.clip))
            .chain(state.layers.iter().enumerate().map(|(i, l)| (u32::MAX - i as u32, l.frame, l.frame)))
            .collect();
        trace::frame(state.frame, geometry != state.last_geometry, renderer.glass_sync);
        trace::detail(describe(state.frame, state));
        state.last_geometry = geometry;
        renderer.glass_frame = Some(state.frame);
    }
    if renderer.glass_sync {
        sync::quiet_transaction();
    }
    if wanted > 0 || state.placed {
        with_host(|host| host.place(&page_layer, &state.live, &state.layers));
    }
    state.placed = wanted > 0;
    renderer.draw_page(&state.page);
    let n = state.frame;
    for (level, ((overlay, scene), shown)) in state.layers.iter().zip(&mut state.overlays).zip(&mut state.shown).enumerate() {
        let frame = overlay.frame;
        if frame.is_empty() || shown.as_ref().is_some_and(|(seen, at, _)| *at == frame && same::same(seen, scene)) {
            if trace::on() {
                trace::detail(format!("R {n} o{} kept", level + 1));
            }
            continue;
        }
        if trace::on() {
            trace::detail(format!("R {n} o{} drawn", level + 1));
        }
        if let Some(texture) = draw_overlay(renderer, &overlay.layer, scene, (n, level + 1)) {
            // L'image présentée est gardée (échangée : aucune allocation).
            let mut kept = shown.take().map(|(seen, _, _)| seen).unwrap_or_default();
            mem::swap(&mut kept, scene);
            *shown = Some((kept, frame, texture));
        } else {
            *shown = None;
        }
    }
    measure(renderer, state);
}

/// Banc : verres déclarés (ordres, boîte), retenus (niveau), couches « dessus », glyphes de la page.
fn describe(n: u64, state: &GlassState) -> String {
    let b = |r: &Bounds<ScaledPixels>| {
        format!("{:.0},{:.0},{:.0}x{:.0}", r.origin.x.0, r.origin.y.0, r.size.width.0, r.size.height.0)
    };
    let mut line = format!("D {n} regions");
    for r in &state.regions {
        line += &format!(" {:06x}:{}/{}/{}@{}", r.id, r.start, r.habit, r.end, b(&r.clip));
    }
    line += " live";
    for g in &state.live {
        line += &format!(" {:06x}:L{}", g.region.id, g.level);
    }
    for (i, (layer, scene)) in state.layers.iter().zip(&state.overlays).enumerate() {
        let (q, m, sp) = (scene.quads.len(), scene.monochrome_sprites.len(), scene.subpixel_sprites.len());
        line += &format!(" o{}@{} q{q} m{m} s{sp} p{}", i + 1, b(&layer.frame), scene.polychrome_sprites.len());
    }
    line += &format!(" page m{} s{}", state.page.monochrome_sprites.len(), state.page.subpixel_sprites.len());
    line
}

/// Mesure le ton sous les verres que l'hôte demande : la page de cette image et les couches
/// « dessus » des niveaux inférieurs.
fn measure(renderer: &mut MetalRenderer, state: &GlassState) {
    let Some(page) = renderer.glass_page.take() else {
        return;
    };
    let ids = with_host(|host| host.measure(&state.live)).unwrap_or_default();
    if ids.is_empty() {
        return;
    }
    let below: Vec<Below> = state
        .shown
        .iter()
        .enumerate()
        .filter_map(|(index, shown)| {
            shown.as_ref().map(|(_, frame, texture)| Below {
                texture: texture.clone(),
                frame: *frame,
                level: index as u8 + 1,
            })
        })
        .collect();
    let requests: Vec<Request> = state
        .live
        .iter()
        .filter(|glass| ids.contains(&glass.region.id))
        .map(|glass| Request {
            id: glass.region.id,
            bounds: glass.region.bounds,
            level: glass.level,
        })
        .collect();
    sample::sample(renderer, &page, &below, &requests, &state.measures);
}

/// Une capture (banc, essais) : le verre natif est composé par le serveur de fenêtres, il n'y entre
/// jamais — la scène sans ses sentinelles, chaque surface dans son habit. `None` : rien à retirer.
#[cfg_attr(not(any(test, feature = "bench-support", feature = "test-support")), allow(dead_code))]
pub(crate) fn without_glass(scene: &Scene) -> Option<Scene> {
    if !scene.quads.iter().any(|quad| super::sentinel_of(quad).is_some()) {
        return None;
    }
    let mut targets: [Vec<u8>; KINDS] = Default::default();
    assign::assign(scene, &mut [], &mut targets);
    let mut page = Scene::default();
    assign::split_into(scene, &targets, &mut page, &mut [], None);
    Some(page)
}

/// Une couche « dessus » configurée comme la page, transparente.
fn new_overlay(renderer: &MetalRenderer, page: &CAMetalLayer) -> Retained<CAMetalLayer> {
    let layer = CAMetalLayer::new();
    layer.setDevice(Some(&renderer.device));
    layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
    layer.setColorspace(page.colorspace().as_deref());
    layer.setOpaque(false);
    layer.setMaximumDrawableCount(3);
    // Lisible : le ton d'un verre posé au-dessus s'y mesure.
    layer.setFramebufferOnly(false);
    // Une couche « dessus » ne doit jamais tenir le fil principal : sans image libre, on passe.
    layer.setAllowsNextDrawableTimeout(true);
    layer
}

/// L'image de la couche à la taille de sa place (pixels), l'échelle de la page.
fn fit(layer: &CAMetalLayer, page: &CAMetalLayer, frame: Bounds<ScaledPixels>) {
    let size = CGSize::new(f64::from(frame.size.width.0), f64::from(frame.size.height.0));
    if !frame.is_empty() && layer.drawableSize() != size {
        layer.setDrawableSize(size);
    }
    let scale = page.contentsScale();
    if layer.contentsScale() != scale {
        layer.setContentsScale(scale);
    }
}

/// Rend et présente une couche « dessus » ; son image, ou `None` si rien n'a pu être présenté.
fn draw_overlay(renderer: &mut MetalRenderer, layer: &CAMetalLayer, scene: &Scene, (n, level): (u64, usize)) -> Option<Texture> {
    let Some(drawable) = layer.nextDrawable() else {
        log::error!("verre natif : aucune image libre pour une couche « dessus »");
        return None;
    };
    if trace::on() {
        trace::watch(n, &format!("o{level}"), ProtocolObject::from_ref(&*drawable));
    }
    let texture = drawable.texture();
    let viewport = gpui::size(
        (texture.width() as i32).into(),
        (texture.height() as i32).into(),
    );
    // Pendant un redimensionnement, GPUI présente la page DANS la transaction de la fenêtre : la
    // couche « dessus » fait de même, sinon elle décroche de la page et des verres. Verre vivant :
    // toujours (D-29, `sync`) — son cadre change dans la transaction, son image avec lui.
    let in_transaction = renderer.presents_with_transaction || renderer.glass_sync;
    if layer.presentsWithTransaction() != in_transaction {
        layer.setPresentsWithTransaction(in_transaction);
    }
    match renderer.render_frame(scene, &texture, viewport) {
        Ok(command_buffer) => {
            if in_transaction {
                command_buffer.commit();
                command_buffer.waitUntilScheduled();
                drawable.present();
            } else {
                command_buffer.presentDrawable(ProtocolObject::from_ref(&*drawable));
                command_buffer.commit();
            }
            Some(texture)
        }
        Err(error) => {
            log::error!("verre natif : couche « dessus » non rendue : {error:#}");
            None
        }
    }
}
