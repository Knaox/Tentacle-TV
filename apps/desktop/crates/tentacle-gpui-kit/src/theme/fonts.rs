//! Les POLICES embarquées : les instances statiques de Figtree et Bricolage Grotesque
//! (`typography.rs`, `apps/desktop/tools/font_instances.py`), enregistrées avant toute fenêtre.
//!
//! Windows : telles quelles, DirectWrite les range mal (relevé du 17/11 par une sonde
//! `IDWriteFontSet`) — il nomme chaque instance d'après la table `STAT` héritée de la police
//! variable : Bricolage devient « Bricolage Grotesque 14pt » (son axe de taille optique), qu'une
//! demande « Bricolage Grotesque » ne trouve à AUCUNE graisse (titres en police de repli), et les
//! graisses que `STAT` ne nomme pas (650, 740, 780) y valent 1 (Figtree 650 rendue en 600 ou 700).
//! La copie donnée à DirectWrite (`for_direct_write`) est donc retouchée en place : `STAT` ignorée,
//! sous-nom typographique ramené à « Regular » — il lit alors la famille et la graisse (OS/2)
//! comme Core Text, et chaque graisse embarquée est servie exactement.
//!
//! Il lit aussi les noms de famille (25/12, sonde sous Wine, qui suit la même règle : c'est elle qui range « Arial Narrow »
//! dans « Arial ») : « Bricolage Condensed » y devient la famille « Bricolage », largeur étroite. Demandée par son nom, elle
//! n'existe pas, et tous les grands titres de la 1.60 tombaient en police de repli. Sa copie s'appelle donc
//! « Bricolage Kondensed », de largeur ordinaire (`typography::TITLE_FAMILIES`).
use std::borrow::Cow;

use gpui::App;

/// ~860 Ko, embarqués dans l'exécutable comme le web les embarque dans son paquet.
const FONTS: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/Figtree-W400.ttf"),
    include_bytes!("../../assets/fonts/Figtree-W500.ttf"),
    include_bytes!("../../assets/fonts/Figtree-W600.ttf"),
    include_bytes!("../../assets/fonts/Figtree-W650.ttf"),
    include_bytes!("../../assets/fonts/Figtree-W700.ttf"),
    include_bytes!("../../assets/fonts/Figtree-W800.ttf"),
    include_bytes!("../../assets/fonts/BricolageGrotesque-W500.ttf"),
    include_bytes!("../../assets/fonts/BricolageGrotesque-W600.ttf"),
    include_bytes!("../../assets/fonts/BricolageGrotesque-W650.ttf"),
    include_bytes!("../../assets/fonts/BricolageGrotesque-W700.ttf"),
    include_bytes!("../../assets/fonts/BricolageGrotesque-W740.ttf"),
    include_bytes!("../../assets/fonts/BricolageGrotesque-W780.ttf"),
    include_bytes!("../../assets/fonts/BricolageGrotesque-W800.ttf"),
    // Les titres de la « Mue » : la même police, largeur 75 (sans table `STAT`).
    include_bytes!("../../assets/fonts/BricolageCondensed-W300.ttf"),
    include_bytes!("../../assets/fonts/BricolageCondensed-W700.ttf"),
    include_bytes!("../../assets/fonts/BricolageCondensed-W800.ttf"),
    include_bytes!("../../assets/fonts/BricolageCondensedMid-W300.ttf"),
    include_bytes!("../../assets/fonts/BricolageCondensedMid-W700.ttf"),
    include_bytes!("../../assets/fonts/BricolageCondensedMid-W800.ttf"),
    include_bytes!("../../assets/fonts/BricolageCondensedText-W300.ttf"),
    include_bytes!("../../assets/fonts/BricolageCondensedText-W700.ttf"),
];

/// Enregistre les polices embarquées (avant toute fenêtre).
pub fn install(cx: &mut App) {
    #[allow(unused_mut)]
    let mut fonts: Vec<Cow<'static, [u8]>> = FONTS.iter().map(|bytes| platform_font(bytes)).collect();
    // Les emoji en couleur, que le système ne garantit pas sous Linux (`emoji.rs`).
    #[cfg(target_os = "linux")]
    fonts.push(Cow::Borrowed(super::emoji::EMOJI_FONT));
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        log::error!("polices embarquées : {err:#}");
    }
}

/// ⚠️ La copie retouchée est GARDÉE pour toute la vie du processus (`Box::leak`, ~480 Ko, une fois) :
/// GPUI la donne à DirectWrite sans copie ni propriétaire (`CreateInMemoryFontFileReference(…,
/// None)`) — passée en `Cow::Owned`, elle serait libérée aussitôt.
#[cfg(windows)]
fn platform_font(bytes: &'static [u8]) -> Cow<'static, [u8]> {
    Cow::Borrowed(Box::leak(for_direct_write(bytes).into_boxed_slice()))
}

#[cfg(not(windows))]
fn platform_font(bytes: &'static [u8]) -> Cow<'static, [u8]> {
    Cow::Borrowed(bytes)
}

#[cfg(any(windows, test))]
fn be16(bytes: &[u8], at: usize) -> Option<usize> {
    bytes
        .get(at..at + 2)
        .map(|b| usize::from(u16::from_be_bytes([b[0], b[1]])))
}

#[cfg(any(windows, test))]
fn be32(bytes: &[u8], at: usize) -> Option<usize> {
    bytes
        .get(at..at + 4)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize)
}

/// La copie pour DirectWrite, même taille, mêmes décalages :
/// 1. l'étiquette `STAT` devient `STAS` — une table inconnue que tout lecteur ignore, et un
///    répertoire qui reste TRIÉ (on y cherche par dichotomie) ;
/// 2. chaque sous-nom typographique (nameID 17, « W650 ») pointe sur la chaîne du sous-nom de la
///    même plateforme (nameID 2, « Regular ») — une chaîne PARTAGÉE, permis par la table `name` ;
/// 3. dans la table `name`, « Condensed » devient « Kondensed » ; dans `OS/2`, la largeur redevient ordinaire ;
/// 4. les sommes de contrôle de ces deux tables et du fichier (`head.checkSumAdjustment`) sont recalculées.
#[cfg(any(windows, test))]
fn for_direct_write(bytes: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    let mut tables = Vec::new();
    for record in 0..be16(bytes, 4).unwrap_or(0) {
        let at = 12 + 16 * record;
        let (Some(offset), Some(length)) = (be32(bytes, at + 8), be32(bytes, at + 12)) else {
            continue;
        };
        if out.get(at..at + 4) == Some(b"STAT".as_slice()) {
            out[at + 3] = b'S';
        }
        tables.push((at, out[at..at + 4].to_vec(), offset, length));
    }
    let find = |tag: &[u8]| tables.iter().find(|(_, t, ..)| t == tag).cloned();
    if let Some((_, _, name, length)) = find(b"name") {
        share_regular_subfamily(&mut out, name);
        if let Some(names) = out.get_mut(name..name + length) {
            hide_the_width(names);
        }
    }
    if let Some(width) = find(b"OS/2").and_then(|(_, _, os2, _)| out.get_mut(os2 + 6..os2 + 8)) {
        width.copy_from_slice(&ORDINARY_WIDTH.to_be_bytes());
    }
    for (record_at, _, offset, length) in [b"name", b"OS/2"].into_iter().filter_map(|tag| find(tag)) {
        let sum = table_checksum(out.get(offset..offset + length).unwrap_or_default());
        out[record_at + 4..record_at + 8].copy_from_slice(&sum.to_be_bytes());
    }
    // `checkSumAdjustment` (décalage 8 de `head`) = 0xB1B0AFBA − la somme du fichier, champ à zéro.
    if let Some(field) = find(b"head")
        .map(|(_, _, head, _)| head + 8)
        .filter(|f| f + 4 <= out.len())
    {
        out[field..field + 4].fill(0);
        let adjust = 0xB1B0_AFBA_u32.wrapping_sub(table_checksum(&out));
        out[field..field + 4].copy_from_slice(&adjust.to_be_bytes());
    }
    out
}

/// `OS/2.usWidthClass` d'une police ni étroite, ni large.
#[cfg(any(windows, test))]
const ORDINARY_WIDTH: u16 = 5;

/// Le mot que DirectWrite prendrait pour une largeur change d'initiale, en UTF-16 comme en ASCII : même longueur, rien
/// d'autre ne bouge.
#[cfg(any(windows, test))]
fn hide_the_width(names: &mut [u8]) {
    let wide: Vec<u8> = "Condensed".encode_utf16().flat_map(u16::to_be_bytes).collect();
    for (word, initial) in [(wide.as_slice(), 1), (b"Condensed".as_slice(), 0)] {
        for at in 0..names.len().saturating_sub(word.len() - 1) {
            if names[at..].starts_with(word) {
                names[at + initial] = b'K';
            }
        }
    }
}

/// Dans la table `name` (à `name`) : chaque enregistrement 17 prend la chaîne de l'enregistrement 2
/// de même plateforme, encodage et langue (longueur, décalage).
#[cfg(any(windows, test))]
fn share_regular_subfamily(out: &mut [u8], name: usize) {
    let count = be16(out, name + 2).unwrap_or(0);
    let record = |i: usize| name + 6 + 12 * i;
    let key = |out: &[u8], at: usize| out.get(at..at + 6).map(<[u8]>::to_vec);
    for i in 0..count {
        let at = record(i);
        if be16(out, at + 6) != Some(17) {
            continue;
        }
        let regular = (0..count).map(record).find(|&other| {
            be16(out, other + 6) == Some(2) && key(out, other).is_some() && key(out, other) == key(out, at)
        });
        if let Some(regular) = regular
            && let Some(string) = out.get(regular + 8..regular + 12).map(<[u8]>::to_vec)
        {
            out[at + 8..at + 12].copy_from_slice(&string);
        }
    }
}

/// La somme des mots de 32 bits (gros-boutistes) d'une table ou d'un fichier, complétés de zéros.
#[cfg(any(windows, test))]
fn table_checksum(bytes: &[u8]) -> u32 {
    bytes.chunks(4).fold(0_u32, |sum, word| {
        let mut padded = [0_u8; 4];
        padded[..word.len()].copy_from_slice(word);
        sum.wrapping_add(u32::from_be_bytes(padded))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(bytes: &[u8]) -> Vec<[u8; 4]> {
        (0..be16(bytes, 4).unwrap_or(0))
            .map(|i| bytes[12 + 16 * i..16 + 16 * i].try_into().expect("4 octets"))
            .collect()
    }

    /// Les chaînes UTF-16 (plateforme Windows) des enregistrements `id` de la table `name`.
    fn names(bytes: &[u8], id: usize) -> Vec<String> {
        let at = tags(bytes).iter().position(|t| t == b"name").expect("table name");
        let name = be32(bytes, 12 + 16 * at + 8).expect("décalage");
        let storage = name + be16(bytes, name + 4).expect("stockage");
        (0..be16(bytes, name + 2).expect("nombre"))
            .map(|i| name + 6 + 12 * i)
            .filter(|&r| be16(bytes, r) == Some(3) && be16(bytes, r + 6) == Some(id))
            .map(|r| {
                let (len, off) = (be16(bytes, r + 8).unwrap(), be16(bytes, r + 10).unwrap());
                let units: Vec<u16> = bytes[storage + off..storage + off + len]
                    .chunks(2)
                    .map(|c| u16::from_be_bytes([c[0], c[1]]))
                    .collect();
                String::from_utf16_lossy(&units)
            })
            .collect()
    }

    #[test]
    fn la_copie_pour_directwrite_ignore_stat_et_ramene_le_sous_nom_a_regular() {
        for font in FONTS {
            let patched = for_direct_write(font);
            assert_eq!(patched.len(), font.len());
            // Les étroites n'en ont pas : rien à taire.
            let had_stat = tags(font).contains(b"STAT");
            assert!(!tags(&patched).contains(b"STAT") && tags(&patched).contains(b"STAS") == had_stat);
            let mut sorted = tags(&patched);
            sorted.sort();
            assert_eq!(sorted, tags(&patched), "le répertoire reste trié");
            assert!(
                names(font, 17).iter().all(|n| n.starts_with('W')),
                "{:?}",
                names(font, 17)
            );
            assert!(
                names(&patched, 17).iter().all(|n| n == "Regular"),
                "{:?}",
                names(&patched, 17)
            );
            assert_eq!(table_checksum(font), 0xB1B0_AFBA, "l'original est cohérent");
            assert_eq!(table_checksum(&patched), 0xB1B0_AFBA, "la copie aussi");
        }
    }

    /// Les mots que DirectWrite retire d'un nom de famille : une largeur, une graisse, une pente.
    const READ_AS_A_STYLE: [&str; 16] = [
        "Condensed",
        "Compressed",
        "Narrow",
        "Expanded",
        "Extended",
        "Wide",
        "Thin",
        "Light",
        "Book",
        "Regular",
        "Medium",
        "Bold",
        "Black",
        "Heavy",
        "Italic",
        "Oblique",
    ];

    #[test]
    fn windows_finds_every_family_under_the_name_we_ask_for() {
        use crate::theme::typography::{FONT_DISPLAY, FONT_TEXT, TITLE_FAMILIES};
        let mut asked: Vec<[&str; 2]> = vec![[FONT_TEXT; 2], [FONT_DISPLAY; 2]];
        asked.extend(TITLE_FAMILIES);
        let mut served = Vec::new();
        for font in FONTS {
            let patched = for_direct_write(font);
            let (elsewhere, windows) = (names(font, 16).remove(0), names(&patched, 16).remove(0));
            assert!(
                asked.contains(&[elsewhere.as_str(), windows.as_str()]),
                "{elsewhere} : {windows}"
            );
            assert_eq!(names(&patched, 1), [windows.as_str()]);
            for word in windows.split(' ') {
                assert!(!READ_AS_A_STYLE.contains(&word), "« {word} » de {windows}");
            }
            let at = tags(&patched).iter().position(|tag| tag == b"OS/2").expect("OS/2");
            let os2 = be32(&patched, 12 + 16 * at + 8).expect("décalage");
            assert_eq!(be16(&patched, os2 + 6), Some(usize::from(ORDINARY_WIDTH)));
            served.push(windows);
        }
        assert!(
            asked
                .iter()
                .all(|[_, windows]| served.iter().any(|name| name == windows))
        );
    }
}
