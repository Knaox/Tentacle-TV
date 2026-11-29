//! TENTACLE (retouche n° 1) — le TON sous une surface de verre : la luminance de ce qui est dessous.
//!
//! La référence lit les pixels sous chaque surface (`liquidGlass.sample`, médiane de la luminance
//! relative) pour choisir la polarité de ses glyphes et de sa matière. Ici : une grille de points
//! dans la boîte de la surface, chacun copié (1 × 1) de l'image de la page, puis des couches
//! « dessus » des niveaux inférieurs (un voile de modale), composées comme à l'écran ; la médiane
//! de leur luminance relative est rendue à la fin du travail du processeur graphique, sans jamais
//! attendre. Le flou du système (`NSVisualEffectView`) n'est pas lu : il ne change que le détail.
use std::ptr::NonNull;
use std::sync::{Arc, Mutex};

use block2::RcBlock;
use gpui::{Bounds, ScaledPixels};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_metal::{
    MTLBlitCommandEncoder, MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLDevice, MTLOrigin,
    MTLResourceOptions, MTLSize, MTLTexture,
};

use super::super::MetalRenderer;

pub(crate) type Texture = Retained<ProtocolObject<dyn MTLTexture>>;

/// Une couche « dessus » déjà présentée : son image, sa place dans la page, son niveau.
pub(crate) struct Below {
    pub texture: Texture,
    pub frame: Bounds<ScaledPixels>,
    pub level: u8,
}

/// Une surface à mesurer : sa boîte et son niveau (ne compte que ce qui est SOUS elle).
pub(crate) struct Request {
    pub id: u32,
    pub bounds: Bounds<ScaledPixels>,
    pub level: u8,
}

/// Les mesures arrivées (identifiant, luminance relative 0..1), relevées à l'image suivante.
#[derive(Clone, Default)]
pub(crate) struct Measures(Arc<Mutex<Vec<(u32, f32)>>>);

impl Measures {
    pub(crate) fn take(&self) -> Vec<(u32, f32)> {
        self.0.lock().map(|mut done| std::mem::take(&mut *done)).unwrap_or_default()
    }
}

/// Points par côté de la grille.
const GRID: usize = 5;

/// Un point mesuré : la requête, puis les octets copiés (la page d'abord, les couches ensuite).
struct Point {
    request: usize,
    offsets: Vec<usize>,
}

fn contains(frame: &Bounds<ScaledPixels>, x: f32, y: f32) -> bool {
    x >= frame.origin.x.0
        && y >= frame.origin.y.0
        && x < frame.origin.x.0 + frame.size.width.0
        && y < frame.origin.y.0 + frame.size.height.0
}

/// Une composante encodée (0..1) → linéaire.
fn linear(c: f32) -> f32 {
    if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// Lance la mesure (asynchrone) ; les résultats arrivent dans `out`.
pub(crate) fn sample(renderer: &MetalRenderer, page: &Texture, below: &[Below], requests: &[Request], out: &Measures) {
    let (width, height) = (page.width() as f32, page.height() as f32);
    let mut points: Vec<Point> = Vec::new();
    let mut copies: Vec<(&Texture, f32, f32)> = Vec::new();
    for (index, request) in requests.iter().enumerate() {
        let b = request.bounds;
        for i in 0..GRID {
            for j in 0..GRID {
                let fx = 0.15 + 0.7 * (i as f32 + 0.5) / GRID as f32;
                let fy = 0.15 + 0.7 * (j as f32 + 0.5) / GRID as f32;
                let x = (b.origin.x.0 + fx * b.size.width.0).clamp(0.0, width - 1.0);
                let y = (b.origin.y.0 + fy * b.size.height.0).clamp(0.0, height - 1.0);
                let mut offsets = vec![copies.len() * 4];
                copies.push((page, x, y));
                for layer in below.iter().filter(|layer| layer.level < request.level) {
                    if contains(&layer.frame, x, y) {
                        offsets.push(copies.len() * 4);
                        copies.push((&layer.texture, x - layer.frame.origin.x.0, y - layer.frame.origin.y.0));
                    }
                }
                points.push(Point { request: index, offsets });
            }
        }
    }
    if copies.is_empty() {
        return;
    }
    let Some(buffer) = renderer
        .device
        .newBufferWithLength_options(copies.len() * 4, MTLResourceOptions::StorageModeShared)
    else {
        return;
    };
    let Some(command_buffer) = renderer.command_queue.commandBuffer() else {
        return;
    };
    let Some(blit) = command_buffer.blitCommandEncoder() else {
        return;
    };
    for (index, (texture, x, y)) in copies.iter().enumerate() {
        let (tw, th) = (texture.width() as f32, texture.height() as f32);
        let origin = MTLOrigin {
            x: x.clamp(0.0, tw - 1.0) as usize,
            y: y.clamp(0.0, th - 1.0) as usize,
            z: 0,
        };
        // SAFETY : un pixel de la texture (borné à sa taille) vers 4 octets du tampon (taille vérifiée).
        unsafe {
            blit.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(
                texture,
                0,
                0,
                origin,
                MTLSize { width: 1, height: 1, depth: 1 },
                &buffer,
                index * 4,
                4,
                4,
            );
        }
    }
    blit.endEncoding();
    let ids: Vec<u32> = requests.iter().map(|request| request.id).collect();
    let out = out.clone();
    let kept = buffer.clone();
    let block = RcBlock::new(move |_: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
        let bytes = kept.contents().as_ptr().cast::<u8>();
        let mut per_request: Vec<Vec<f32>> = vec![Vec::new(); ids.len()];
        for point in &points {
            // Composée comme à l'écran (prémultipliée) : la page, puis chaque couche par-dessus.
            let mut rgb = [0.0f32; 3];
            for offset in &point.offsets {
                // SAFETY : chaque décalage est dans le tampon (`copies.len() * 4` octets), écrit par
                // la copie que ce travail vient d'achever ; BGRA.
                let px = unsafe { std::slice::from_raw_parts(bytes.add(*offset), 4) };
                let alpha = f32::from(px[3]) / 255.0;
                if alpha <= 0.0 {
                    continue;
                }
                // Prémultipliée : on retire l'alpha, on linéarise, on compose.
                let straight = |v: u8| linear((f32::from(v) / 255.0 / alpha).min(1.0));
                let color = [straight(px[2]), straight(px[1]), straight(px[0])];
                for c in 0..3 {
                    rgb[c] = color[c] * alpha + rgb[c] * (1.0 - alpha);
                }
            }
            per_request[point.request].push(0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]);
        }
        if let Ok(mut done) = out.0.lock() {
            for (id, mut values) in ids.iter().zip(per_request) {
                if values.is_empty() {
                    continue;
                }
                values.sort_by(f32::total_cmp);
                done.push((*id, values[values.len() / 2]));
            }
        }
    });
    // SAFETY : Metal copie le bloc vivant et l'appelle une fois, le travail achevé ; il retient le
    // tampon qu'il lit.
    unsafe {
        command_buffer.addCompletedHandler(RcBlock::as_ptr(&block));
    }
    command_buffer.commit();
}
