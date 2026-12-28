//! LES COULEURS TIRÉES D'UNE IMAGE : l'app donne ses pixels réduits, le moteur choisit et retient. Une même
//! image ne se lit qu'une fois, d'un lancement à l'autre (`memory.rs`).
//!
//! - `pick` : la PEAU d'un film — ce que l'œil retient de l'image ;
//! - `tone` : le TON d'une affiche — la couleur qui tient la place, pour ranger une bibliothèque ;
//! - `film_of` : de plusieurs images d'un même titre, la peau que sa page porte.
pub mod memory;
mod pack;
mod pick;
pub mod ribbon;
mod tints;
mod tone;

pub use pack::{SKIN_BYTES, TONE_BYTES, pack_skin, pack_tone, unpack_skin, unpack_tone};
pub use pick::skin_of;
pub use tints::{TINTS, lift, mean, tints};
pub use tone::{Tone, tone_of};

use super::skin::Skin;
use crate::jellyfin::fnv1a_64;

/// Le côté de la vignette lue.
pub const SIDE: usize = 64;

/// Le chemin d'une image de Jellyfin sans ce qui la précède : `/Items/42/Images/Primary`, qu'elle vienne de Jellyfin en
/// direct, d'un Jellyfin rangé sous `/jellyfin`, ou du relais du serveur (`/api/jellyfin`). La même affiche, vue par deux
/// routes, se relisait et une bibliothèque se rangeait à nouveau. PUR.
fn from_jellyfin(path: &str) -> Option<&str> {
    let images = path.find("/Images/")?;
    let id = path[..images].rfind('/')?;
    Some(&path[path[..id].rfind('/')?..])
}

/// Ce qui reconnaît une image quelle que soit la taille demandée, et par où qu'elle arrive : son chemin et son étiquette
/// (`tag`, qui change quand l'image est remplacée), sans son hôte ni son jeton. PUR.
pub fn identity(url: &str) -> String {
    let url = url.split('#').next().unwrap_or(url);
    let (address, query) = url.split_once('?').unwrap_or((url, ""));
    let path = address.split_once("://").map_or(address, |(scheme, rest)| {
        if scheme == "file" {
            rest
        } else {
            let path = rest.find('/').map_or("", |at| &rest[at..]);
            from_jellyfin(path).unwrap_or(path)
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

/// L'empreinte d'une image, la seule chose d'elle qui se garde.
pub fn key(url: &str) -> u64 {
    fnv1a_64(identity(url).as_bytes())
}

/// Réduit des pixels à `SIDE` × `SIDE` par moyenne de leurs cases ; `rgba` remet un pixel dans l'ordre.
pub fn reduce(pixels: &[[u8; 4]], width: usize, height: usize, rgba: impl Fn([u8; 4]) -> [u8; 4]) -> Vec<[u8; 4]> {
    let span = |i: usize, full: usize| {
        let from = i * full / SIDE;
        from..((i + 1) * full / SIDE).max(from + 1).min(full)
    };
    let mut out = Vec::with_capacity(SIDE * SIDE);
    for row in 0..SIDE {
        for column in 0..SIDE {
            let (mut sum, mut count) = ([0u32; 4], 0u32);
            for y in span(row, height) {
                for x in span(column, width) {
                    let pixel = rgba(pixels.get(y * width + x).copied().unwrap_or_default());
                    for (total, value) in sum.iter_mut().zip(pixel) {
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

/// Ce qu'on sait d'une image.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Seen {
    /// Jamais lue.
    #[default]
    Unread,
    /// Lue, et sans couleur à en tirer (illisible, vide) : on n'y revient pas.
    Blank,
    Skin(Skin),
}

/// La peau d'un titre d'après ses images (le décor, puis l'affiche) : la première qui donne une couleur
/// l'emporte ; presque sans couleur, elle garde son fond et la suivante lui prête la sienne
/// (`Skin::voiced_by`). Rend aussi le rang des images qu'il faut encore lire pour en être sûr. Une image
/// jamais lue cache celles d'après : jamais la couleur de l'affiche, puis celle du décor. PUR.
pub fn film_of(seen: &[Seen]) -> (Option<Skin>, Vec<usize>) {
    let unread = |from: usize| -> Vec<usize> {
        (from..seen.len())
            .find(|rank| seen[*rank] != Seen::Blank)
            .filter(|rank| seen[*rank] == Seen::Unread)
            .into_iter()
            .collect()
    };
    let first = unread(0);
    if !first.is_empty() {
        return (None, first);
    }
    let skins = |from: usize| {
        (seen.iter().enumerate().skip(from)).find_map(|(rank, one)| match one {
            Seen::Skin(skin) => Some((rank, *skin)),
            _ => None,
        })
    };
    let Some((rank, skin)) = skins(0) else {
        return (None, Vec::new());
    };
    let voice = skins(rank + 1).map(|(_, voice)| voice);
    let wants = if skin.is_pale() && voice.is_none() {
        unread(rank + 1)
    } else {
        Vec::new()
    };
    (Some(skin.voiced_by(voice)), wants)
}

#[cfg(test)]
mod tests;
