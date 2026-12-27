//! LE SPECTRE d'une bibliothèque rangée par couleur : chaque titre y a son trait, dans l'ordre de la grille.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::appearance::Srgb;
use crate::appearance::picture::{TINTS, Tone};

/// Ce qu'on rend d'éclat à la couleur moyenne d'une affiche.
const VIVID: f32 = 1.5;
/// En dessous de tant de titres, il n'y a pas d'arc-en-ciel à montrer.
pub const FEWEST: usize = 5;
/// Jusqu'à tant de titres, un trait est assez large pour montrer les couleurs de son affiche.
const DETAILED: usize = 120;

/// La couleur d'une affiche en un trait : la moyenne de ses teintes (0 à 1), ravivée — une moyenne est toujours
/// boueuse. Tout ce qu'il reste d'un titre quand mille se partagent la largeur. PUR.
pub fn whole(tints: &[[u8; 3]; TINTS]) -> [f32; 3] {
    let part = |at: usize| tints.iter().map(|tint| f32::from(tint[at]) / 255.0).sum::<f32>() / TINTS as f32;
    let rgb = [part(0), part(1), part(2)];
    let mean = (rgb[0] + rgb[1] + rgb[2]) / 3.0;
    rgb.map(|v| (mean + (v - mean) * VIVID).clamp(0.0, 1.0))
}

/// Le spectre tel qu'il traverse la porte : les titres lus, dans l'ordre de la grille (ils y sont les premiers).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WallRibbon {
    /// Les couleurs, bout à bout ; `per_title` à la suite pour chaque titre.
    pub colors: Vec<Srgb>,
    /// Une seule couleur par titre, à la suite : un ruban étroit (un téléphone) n'a pas la place des autres.
    pub whole: Vec<Srgb>,
    /// 16 dans une petite bibliothèque, 1 dans une grande.
    pub per_title: usize,
    /// Les titres déjà lus : autant de traits, dans l'ordre de la grille.
    pub read: usize,
    /// Les titres à montrer en tout : ce qui manque se remplit au fil de l'eau.
    pub total: usize,
}

fn srgb([r, g, b]: [u8; 3]) -> Srgb {
    Srgb::hex(u32::from_be_bytes([0, r, g, b]))
}

/// PUR. `None` : trop peu de titres.
pub fn ribbon_of(tones: &[Tone], total: usize) -> Option<WallRibbon> {
    if total < FEWEST {
        return None;
    }
    let detailed = total <= DETAILED;
    let whole: Vec<Srgb> = tones
        .iter()
        .map(|tone| srgb(whole(&tone.tints).map(|v| (v * 255.0).round() as u8)))
        .collect();
    let colors = if detailed {
        tones.iter().flat_map(|tone| tone.tints).map(srgb).collect()
    } else {
        whole.clone()
    };
    Some(WallRibbon {
        colors,
        whole,
        per_title: if detailed { TINTS } else { 1 },
        read: tones.len(),
        total: total.max(tones.len()),
    })
}
