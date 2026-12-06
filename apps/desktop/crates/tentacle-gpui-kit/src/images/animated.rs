//! Les images ANIMÉES (GIF, WebP animé) — demande 2 du 05/12 : un GIF envoyé dans le chat de Watch
//! Together se JOUE dans sa bulle. Le pipeline du kit ne garde qu'une trame (affiches, fonds : `loader.rs`) ;
//! ici, TOUTES les trames, réduites à la boîte affichée, bornées en nombre et en octets, rendues à
//! `gpui::img`, qui les fait défiler à leur rythme (gpui-pre 0.3.11, `elements/img.rs` : plus d'une trame
//! → `delay(i)` puis la suivante, image demandée tant que la fenêtre est ACTIVE ; mouvement réduit du
//! système : la première trame, immobile).
//!
//! Un petit cache à part : quatre images au plus (une bulle de GIF vit quelques secondes, quatre à
//! l'écran au plus), oubliées une minute après leur dernier rendu ; une image qui part est rendue à la
//! carte graphique (`App::drop_image`). Les octets passent par le chargeur du kit (même client, même
//! cache des octets encodés, fichiers locaux compris).
use std::io::Cursor;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use gpui::{App, Global, Pixels, RenderImage, Size, Window};
use image::codecs::gif::GifDecoder;
use image::codecs::webp::WebPDecoder;
use image::imageops::FilterType;
use image::{AnimationDecoder, Delay, Frame, ImageFormat};

/// Trames gardées au plus : au-delà, l'animation boucle plus tôt.
pub const MAX_FRAMES: usize = 120;
/// Octets de pixels d'une image, toutes trames comprises.
pub const MAX_BYTES: usize = 16 << 20;
/// Images gardées à la fois.
const KEPT: usize = 4;
/// Oubliée ce temps après son dernier rendu.
const IDLE: Duration = Duration::from_secs(60);
/// Une trame plus brève que 20 ms dure 100 ms (la règle des navigateurs : un GIF à délai nul).
const MIN_DELAY_MS: u32 = 20;
const DEFAULT_DELAY_MS: u32 = 100;

/// Où en est une image animée.
#[derive(Clone)]
pub enum AnimatedStatus {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

enum Slot {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

struct Entry {
    key: String,
    slot: Slot,
    used: Instant,
}

#[derive(Default)]
struct Animated {
    entries: Vec<Entry>,
}

impl Global for Animated {}

/// L'image animée de cette adresse, décodée pour cette taille d'affichage : prête, en chargement (le
/// premier appel la lance), ou en échec. À rappeler à chaque rendu (c'est ce qui la garde).
pub fn animated(url: &str, display: Size<Pixels>, window: &Window, cx: &mut App) -> AnimatedStatus {
    let scale = window.scale_factor();
    let cap = (
        (f32::from(display.width) * scale).ceil().max(1.0) as u32,
        (f32::from(display.height) * scale).ceil().max(1.0) as u32,
    );
    let key = format!("{url}#{}x{}", cap.0, cap.1);
    let now = Instant::now();
    let mut released = Vec::new();
    let status = {
        let store = cx.default_global::<Animated>();
        // Les images restées sans rendu une minute s'en vont.
        let (kept, idle): (Vec<Entry>, Vec<Entry>) = std::mem::take(&mut store.entries)
            .into_iter()
            .partition(|entry| entry.key == key || now.duration_since(entry.used) < IDLE);
        store.entries = kept;
        released.extend(idle);
        if let Some(entry) = store.entries.iter_mut().find(|entry| entry.key == key) {
            entry.used = now;
            Some(match &entry.slot {
                Slot::Loading => AnimatedStatus::Loading,
                Slot::Ready(image) => AnimatedStatus::Ready(image.clone()),
                Slot::Failed => AnimatedStatus::Failed,
            })
        } else {
            store.entries.push(Entry {
                key: key.clone(),
                slot: Slot::Loading,
                used: now,
            });
            // La plus anciennement servie laisse sa place.
            while store.entries.len() > KEPT {
                let oldest = (0..store.entries.len())
                    .min_by_key(|&i| store.entries[i].used)
                    .unwrap_or(0);
                released.push(store.entries.remove(oldest));
            }
            None
        }
    };
    release(released, cx);
    if let Some(status) = status {
        return status;
    }
    let loader = super::pipeline(cx).read(cx).loader.clone();
    let address = url.to_owned();
    cx.spawn(async move |cx| {
        let decoded = match loader.bytes(address).await {
            Ok(bytes) => smol::unblock(move || decode_frames(&bytes, cap)).await,
            Err(err) => Err(err),
        };
        cx.update(|cx| {
            let store = cx.default_global::<Animated>();
            let Some(entry) = store.entries.iter_mut().find(|entry| entry.key == key) else {
                // Évincée pendant son chargement : elle ne prend pas de place.
                if let Ok(image) = decoded {
                    cx.drop_image(image, None);
                }
                return;
            };
            entry.slot = match decoded {
                Ok(image) => Slot::Ready(image),
                Err(err) => {
                    log::warn!("[images] GIF animé non décodé : {err:#}");
                    Slot::Failed
                }
            };
            cx.refresh_windows();
        });
    })
    .detach();
    AnimatedStatus::Loading
}

/// Les images qui partent quittent la carte graphique.
fn release(entries: Vec<Entry>, cx: &mut App) {
    for entry in entries {
        if let Slot::Ready(image) = entry.slot {
            cx.drop_image(image, None);
        }
    }
}

/// PUR : la taille où tient l'image (`contain`), jamais agrandie.
pub fn fit_within(width: u32, height: u32, cap: (u32, u32)) -> (u32, u32) {
    let scale = (cap.0 as f32 / width.max(1) as f32)
        .min(cap.1 as f32 / height.max(1) as f32)
        .min(1.0);
    (
        ((width as f32 * scale).round() as u32).max(1),
        ((height as f32 * scale).round() as u32).max(1),
    )
}

/// PUR : la durée d'une trame, en millisecondes ; trop brève, celle des navigateurs.
pub fn frame_delay_ms(numer: u32, denom: u32) -> u32 {
    let ms = numer.checked_div(denom.max(1)).unwrap_or(0);
    if ms < MIN_DELAY_MS { DEFAULT_DELAY_MS } else { ms }
}

/// Toutes les trames (bornées), réduites à `cap`, en BGRA (le format des textures de GPUI). Une image
/// fixe donne une seule trame : elle s'affiche, immobile.
pub fn decode_frames(bytes: &[u8], cap: (u32, u32)) -> Result<Arc<RenderImage>> {
    let frames: Vec<Frame> = match image::guess_format(bytes).context("format")? {
        ImageFormat::Gif => GifDecoder::new(Cursor::new(bytes))?.into_frames().collect_frames()?,
        ImageFormat::WebP => {
            let decoder = WebPDecoder::new(Cursor::new(bytes))?;
            if decoder.has_animation() {
                decoder.into_frames().collect_frames()?
            } else {
                vec![Frame::new(image::load_from_memory(bytes)?.into_rgba8())]
            }
        }
        _ => vec![Frame::new(image::load_from_memory(bytes)?.into_rgba8())],
    };
    let mut kept = Vec::new();
    let mut total = 0_usize;
    for frame in frames.into_iter().take(MAX_FRAMES) {
        let (numer, denom) = frame.delay().numer_denom_ms();
        let mut buffer = frame.into_buffer();
        let (w, h) = buffer.dimensions();
        let (nw, nh) = fit_within(w, h, cap);
        if (nw, nh) != (w, h) {
            buffer = image::imageops::resize(&buffer, nw, nh, FilterType::Triangle);
        }
        total += buffer.len();
        if total > MAX_BYTES && !kept.is_empty() {
            break;
        }
        for pixel in buffer.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let delay = Delay::from_numer_denom_ms(frame_delay_ms(numer, denom), 1);
        kept.push(Frame::from_parts(buffer, 0, 0, delay));
    }
    anyhow::ensure!(!kept.is_empty(), "aucune trame");
    Ok(Arc::new(RenderImage::new(kept)))
}

#[cfg(test)]
#[path = "animated_tests.rs"]
mod tests;
