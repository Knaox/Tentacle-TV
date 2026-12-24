//! LA PEAU D'UN FILM, d'après son image — sans requête de plus : toute affiche, tout décor que l'app
//! décode à l'écran donne la sienne au passage (`images::loader`), hors du fil de l'interface, et
//! elle est retenue en mémoire et sur le disque (`store.rs`).
//!
//! ```ignore
//! extract::known(&affiche)                        // tout de suite, si l'image a déjà été vue
//! let peau = extract::of(&decor, cx).await;       // sinon : depuis les octets gardés, ou le réseau
//! // Une bibliothèque entière, au fil de l'eau (la tâche lâchée, tout s'arrête) :
//! self.colors = extract::stream(affiches, cx, |lot, cx| { … });
//! ```
//! L'image est reconnue SANS sa taille, son hôte ni son jeton : l'affiche de 96 points demandée pour
//! une couleur est la même que celle de la carte. Pour un lot, demander de PETITES images.
mod pick;
mod store;
mod tone;

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, RenderImage, Task};

pub use pick::skin_of;
pub use tone::{TINTS, Tone};

use super::oklch::turn;
use super::skin::Skin;
use crate::disk_table::fingerprint;
use crate::{images, ribbon};

/// Le côté de la vignette lue.
const SIDE: u32 = 64;
/// Les images lues à la fois pour un lot : l'écran garde ses connexions.
const WORKERS: usize = 2;
/// Un lot rend compte au plus tous les… : la page ne se redessine pas à chaque affiche.
const REPORT: Duration = Duration::from_millis(200);

/// Ce qui reconnaît une image quelle que soit la taille demandée : son chemin et son étiquette
/// (`tag`, qui change quand l'image est remplacée). PUR.
fn identity(url: &str) -> String {
    let url = url.split('#').next().unwrap_or(url);
    let (address, query) = url.split_once('?').unwrap_or((url, ""));
    let path = address.split_once("://").map_or(address, |(scheme, rest)| {
        if scheme == "file" {
            rest
        } else {
            rest.find('/').map_or("", |at| &rest[at..])
        }
    });
    // Les tailles de TMDB sont dans le chemin (`/t/p/w342/…`).
    let path = match path.strip_prefix("/t/p/").and_then(|rest| rest.split_once('/')) {
        Some((_size, file)) => format!("/t/p/{file}"),
        None => path.to_owned(),
    };
    let tag = query
        .split('&')
        .find_map(|part| {
            part.split_once('=')
                .filter(|(name, _)| name.eq_ignore_ascii_case("tag"))
        })
        .map_or("", |(_, tag)| tag);
    format!("{path}|{tag}")
}

pub(crate) fn key(url: &str) -> u64 {
    fingerprint(&identity(url))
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

/// Les affiches d'un lot dont le ton manque se lisent, quatre à la fois, derrière l'écran ; `on_some` : combien
/// viennent d'arriver. Une image illisible compte aussi : le lot finit toujours. Tâche lâchée, tout s'arrête.
/// Demander de PETITES images.
pub fn tones(urls: Vec<String>, cx: &mut App, mut on_some: impl FnMut(usize, &mut App) + 'static) -> Task<()> {
    const TOGETHER: usize = 4;
    let missing: Vec<String> = urls.into_iter().filter(|url| !tone::contains(key(url))).collect();
    cx.spawn(async move |cx| {
        let (mut told, mut read) = (Instant::now(), 0);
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
                read += 1;
            }
            if told.elapsed() >= REPORT {
                told = Instant::now();
                cx.update(|cx| on_some(std::mem::take(&mut read), cx));
            }
        }
        if read > 0 {
            cx.update(|cx| on_some(read, cx));
        }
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
        .map(|bgra| reduce(bgra.as_chunks::<4>().0, width as usize, height as usize));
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

/// Réduit des pixels BGRA à `SIDE` × `SIDE` par moyenne de leurs cases ; rend du RGBA.
fn reduce(bgra: &[[u8; 4]], width: usize, height: usize) -> Vec<[u8; 4]> {
    let side = SIDE as usize;
    let span = |i: usize, full: usize| {
        let from = i * full / side;
        from..((i + 1) * full / side).max(from + 1).min(full)
    };
    let mut out = Vec::with_capacity(side * side);
    for row in 0..side {
        for column in 0..side {
            let (mut sum, mut count) = ([0u32; 4], 0u32);
            for y in span(row, height) {
                for x in span(column, width) {
                    let [b, g, r, a] = bgra.get(y * width + x).copied().unwrap_or_default();
                    for (total, value) in sum.iter_mut().zip([r, g, b, a]) {
                        *total += u32::from(value);
                    }
                    count += 1;
                }
            }
            out.push(sum.map(|total| (total / count.max(1)) as u8));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_is_the_same_at_any_size_and_from_any_host() {
        let card = "https://tele.exemple/Items/42/Images/Primary?tag=ab&maxWidth=356&quality=90#gpui-decode=178x267";
        let small = "http://192.168.1.2:8096/Items/42/Images/Primary?maxWidth=96&api_key=secret&tag=ab";
        assert_eq!(identity(card), "/Items/42/Images/Primary|ab");
        assert_eq!(key(card), key(small));
        // Une autre image du même titre, ou la même remplacée : une autre peau.
        assert_ne!(key(card), key("http://h/Items/42/Images/Backdrop/0?tag=ab"));
        assert_ne!(key(card), key("http://h/Items/42/Images/Primary?tag=cd"));
        assert_eq!(
            identity("https://image.tmdb.org/t/p/w342/x.jpg"),
            identity("https://image.tmdb.org/t/p/original/x.jpg")
        );
        assert!(!identity(small).contains("secret"));
    }

    #[test]
    fn recent_colors_are_all_different() {
        let skin = |hue| Skin { hue, ..Skin::BRAND };
        let seen = [10.0, 355.0, 30.0, 200.0, 40.0, 190.0].map(skin).to_vec();
        let hues = |count| distinct(seen.clone(), count).iter().map(|s| s.hue).collect::<Vec<_>>();
        assert_eq!(hues(9), [10.0, 200.0, 40.0]);
        assert_eq!(hues(2), [10.0, 200.0]);
        assert!(hues(0).is_empty());
    }

    #[test]
    fn a_reduced_picture_keeps_its_colors() {
        // Moitié gauche bleue, moitié droite rouge (BGRA).
        let (width, height) = (200, 130);
        let picture: Vec<[u8; 4]> = (0..width * height)
            .map(|i| {
                if i % width < width / 2 {
                    [90, 60, 10, 255]
                } else {
                    [30, 40, 210, 255]
                }
            })
            .collect();
        let sample = reduce(&picture, width, height);
        assert_eq!(sample.len(), (SIDE * SIDE) as usize);
        assert_eq!(
            (sample[0], sample[SIDE as usize - 1]),
            ([10, 60, 90, 255], [210, 40, 30, 255])
        );
    }
}
