//! LA PEAU D'UN FILM, d'après son image — sans requête de plus : toute affiche, tout décor que l'app
//! décode à l'écran donne la sienne au passage (`images::loader`), hors du fil de l'interface, et
//! elle est retenue en mémoire et sur le disque (`store.rs`). Ce qu'une image donne est une règle du moteur
//! (`appearance::picture`) ; ici, on trouve ses pixels et on garde le résultat.
//!
//! ```ignore
//! extract::known(&affiche)                        // tout de suite, si l'image a déjà été vue
//! let peau = extract::of(&decor, cx).await;       // sinon : depuis les octets gardés, ou le réseau
//! // Une bibliothèque entière, au fil de l'eau (la tâche lâchée, tout s'arrête) :
//! self.colors = extract::stream(affiches, cx, |lot, cx| { … });
//! ```
//! L'image est reconnue SANS sa taille, son hôte ni son jeton : l'affiche de 96 points demandée pour
//! une couleur est la même que celle de la carte. Pour un lot, demander de PETITES images.
mod store;
mod tone;

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, RenderImage, Task};

use tentacle_client::appearance::picture;
pub use tentacle_client::appearance::picture::{TINTS, Tone, skin_of};

use super::oklch::turn;
use super::skin::Skin;
use crate::{images, ribbon};

/// Le côté de la vignette lue.
const SIDE: u32 = picture::SIDE as u32;
/// Les images lues à la fois pour un lot : l'écran garde ses connexions.
const WORKERS: usize = 2;
/// Un lot rend compte au plus tous les… : la page ne se redessine pas à chaque affiche.
const REPORT: Duration = Duration::from_millis(200);

/// L'empreinte d'une image, reconnue quelle que soit la taille demandée.
pub(crate) fn key(url: &str) -> u64 {
    picture::key(url)
}

/// Le fichier des peaux (la coquille, une fois, au lancement).
pub fn set_file(path: std::path::PathBuf) {
    tone::set_file(path.with_file_name("poster-tones.bin"));
    store::set_file(path);
}

/// Le ton d'une affiche déjà vue : bon au rendu, il ne lit que la mémoire.
pub fn tone_of(url: &str) -> Option<Tone> {
    tone::get(key(url))
}

/// Les affiches d'un lot dont le ton manque se lisent, quatre à la fois, derrière l'écran ; `on_some` : il en est
/// venu ; `true` : c'était la fin (dite une fois, même si rien ne manquait). Une image illisible compte aussi : le
/// lot finit toujours. Tâche lâchée, tout s'arrête. Demander de PETITES images.
pub fn tones(urls: Vec<String>, cx: &mut App, mut on_some: impl FnMut(bool, &mut App) + 'static) -> Task<()> {
    const TOGETHER: usize = 4;
    let missing: Vec<String> = urls.into_iter().filter(|url| !tone::contains(key(url))).collect();
    cx.spawn(async move |cx| {
        let mut told = Instant::now();
        for lot in missing.chunks(TOGETHER) {
            let reading: Vec<_> = (lot.iter())
                .map(|url| {
                    let (key, pixels) = (key(url), cx.update(|cx| images::pixels_aside(url, SIDE, cx)));
                    cx.background_executor().spawn(async move {
                        if let Some(pixels) = pixels.await {
                            tone::learn(key, pixels.as_chunks::<4>().0, SIDE as usize);
                        }
                    })
                })
                .collect();
            for one in reading {
                one.await;
            }
            if told.elapsed() >= REPORT {
                told = Instant::now();
                cx.update(|cx| on_some(false, cx));
            }
        }
        cx.update(|cx| on_some(true, cx));
    })
}

/// La peau d'une image déjà vue ; `None` : pas encore (elle viendra avec l'image).
pub fn known(url: &str) -> Option<Skin> {
    store::get(key(url))
}

/// Les dernières peaux DÉCOUVERTES sur cet appareil, la plus récente d'abord, sans deux teintes voisines :
/// ce qui est relu du disque à cet instant (rien tant que ce n'est pas fini). Ni attente, ni requête.
/// L'ordre est celui où une image a été vue pour la première fois, pas celui des titres regardés.
pub fn recent(count: usize) -> Vec<Skin> {
    /// Une bibliothèque parcourue en laisse des centaines : on ne remonte pas plus loin.
    const LOOKED_AT: usize = 400;
    distinct(store::latest(LOOKED_AT), count)
}

/// Les `count` premières, sans deux teintes voisines. PUR.
fn distinct(skins: Vec<Skin>, count: usize) -> Vec<Skin> {
    /// En deçà, l'œil voit la même couleur (degrés).
    const APART: f32 = 24.0;
    let mut kept: Vec<Skin> = Vec::with_capacity(count);
    for skin in skins {
        if kept.len() == count {
            break;
        }
        if kept.iter().all(|other| turn(other.hue, skin.hue).abs() >= APART) {
            kept.push(skin);
        }
    }
    kept
}

/// La peau d'une image, tirée au besoin.
pub fn of(url: &str, cx: &App) -> Task<Option<Skin>> {
    match known(url) {
        Some(skin) => Task::ready(Some(skin)),
        None => read(url, cx),
    }
}

/// La peau d'une image ET sa matière (`ribbon`), relues de ses pixels.
pub(crate) fn read(url: &str, cx: &App) -> Task<Option<Skin>> {
    let (url, pixels) = (url.to_owned(), images::pixels(url, SIDE, cx));
    cx.background_executor().spawn(async move {
        let pixels = pixels.await?;
        let sample = pixels.as_chunks::<4>().0;
        if !ribbon::knows_picture(&url) {
            ribbon::learn_picture(&url, sample, SIDE as usize);
        }
        let skin = skin_of(sample)?;
        store::put(key(&url), skin);
        Some(skin)
    })
}

/// Les peaux d'un lot, au fil de l'eau : `(rang dans le lot, peau)`, celles qu'on connaît d'abord,
/// d'un coup. Une image illisible n'est pas rendue. La tâche lâchée, le reste ne se lit pas.
pub fn stream(
    urls: Vec<String>,
    cx: &mut App,
    mut on_some: impl FnMut(Vec<(usize, Skin)>, &mut App) + 'static,
) -> Task<()> {
    let (mut found, mut missing) = (Vec::new(), Vec::new());
    for (rank, url) in urls.into_iter().enumerate() {
        match known(&url) {
            Some(skin) => found.push((rank, skin)),
            None => missing.push((rank, url)),
        }
    }
    if !found.is_empty() {
        on_some(std::mem::take(&mut found), cx);
    }
    cx.spawn(async move |cx| {
        let mut told = Instant::now();
        for pair in missing.chunks(WORKERS) {
            let reading: Vec<_> = pair
                .iter()
                .map(|(rank, url)| {
                    let key = key(url);
                    let pixels = cx.update(|cx| images::pixels_aside(url, SIDE, cx));
                    let rank = *rank;
                    cx.background_executor().spawn(async move {
                        let skin = skin_of(pixels.await?.as_chunks::<4>().0)?;
                        store::put(key, skin);
                        Some((rank, skin))
                    })
                })
                .collect();
            for one in reading {
                found.extend(one.await);
            }
            if told.elapsed() >= REPORT && !found.is_empty() {
                told = Instant::now();
                cx.update(|cx| on_some(std::mem::take(&mut found), cx));
            }
        }
        if !found.is_empty() {
            cx.update(|cx| on_some(found, cx));
        }
    })
}

/// Une image vient d'être décodée pour l'écran : sa peau et la matière de son ruban au passage, si
/// elles manquent. Hors du fil de
/// l'interface. Un pictogramme, une bannière étirée, une planche n'en ont pas.
pub(crate) fn learn(url: &str, image: &Arc<RenderImage>) {
    let size = image.size(0);
    let (width, height) = (size.width.0 as f32, size.height.0 as f32);
    if width.min(height) < 60.0 || !(0.55..2.6).contains(&(width / height)) {
        return;
    }
    let key = key(url);
    let (skin_known, ribbon_known) = (store::get(key).is_some(), ribbon::knows_picture(url));
    // Le ton ne range que des affiches ; un décor n'en a pas l'usage.
    let tone_known = width > height || tone::contains(key);
    if skin_known && ribbon_known && tone_known {
        return;
    }
    let sample = image
        .as_bytes(0)
        .map(|bgra| reduced(bgra.as_chunks::<4>().0, width as usize, height as usize));
    let Some(sample) = sample else { return };
    // La même vignette sert à la peau du film et au ruban de repli du titre.
    if !ribbon_known {
        ribbon::learn_picture(url, &sample, SIDE as usize);
    }
    if !tone_known {
        tone::learn(key, &sample, SIDE as usize);
    }
    if !skin_known && let Some(skin) = skin_of(&sample) {
        store::put(key, skin);
    }
}

/// La vignette d'une image décodée pour l'écran (BGRA), en RGBA.
fn reduced(bgra: &[[u8; 4]], width: usize, height: usize) -> Vec<[u8; 4]> {
    picture::reduce(bgra, width, height, |[b, g, r, a]| [r, g, b, a])
}

#[cfg(test)]
#[path = "extract_tests.rs"]
mod tests;
