//! La taille de DÉCODAGE, en fragment d'adresse : ce qu'une boîte demande de son image. Sorti de `loader.rs`.

/// Marqueur de la taille de décodage, en fragment d'adresse (jamais envoyé).
pub const DECODE_FRAGMENT: &str = "#gpui-decode=";

/// Ce que le marqueur de décodage demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeCap {
    pub width: u32,
    pub height: u32,
    /// `object-fit: contain` : l'image entière tient dans la boîte ; sinon
    /// `cover` : elle la couvre, recadrée au centre à ses proportions.
    pub contain: bool,
    /// Un FLOU gaussien (écart type, en pixels décodés) : l'image est posée sur un fond
    /// transparent élargi de trois rayons de chaque côté, puis floutée — alpha compris : ses bords
    /// deviennent une lueur (`filter: blur()` de la référence, que GPUI n'a pas).
    pub blur: u32,
    /// Une SATURATION en pour cent (`saturate()` × 100 ; 100 : l'image telle quelle, 0 : en gris), après le flou.
    pub saturate: u32,
    /// Une seule CASE d'une planche (colonnes, rangées, colonne, rangée), découpée AVANT tout le
    /// reste : seule elle est gardée (`ImageBox::tile`, I-7).
    pub tile: Option<[u32; 4]>,
}

/// L'adresse sans son marqueur, et la taille de décodage qu'il porte
/// (`#gpui-decode=LxH` ou `#gpui-decode=LxH,contain`).
pub fn split_decode_cap(uri: &str) -> (&str, Option<DecodeCap>) {
    let Some(at) = uri.find(DECODE_FRAGMENT) else {
        return (uri, None);
    };
    let mut parts = uri[at + DECODE_FRAGMENT.len()..].split(',');
    let dims = parts.next().unwrap_or("");
    let (mut contain, mut blur, mut saturate, mut tile) = (false, 0, 100, None);
    for part in parts {
        if let Some(cell) = part.strip_prefix("tile=") {
            let numbers: Vec<u32> = cell.split(':').filter_map(|n| n.parse().ok()).collect();
            tile = <[u32; 4]>::try_from(numbers).ok();
        } else if let Some(radius) = part.strip_prefix("blur=") {
            blur = radius.parse().unwrap_or(0);
        } else if let Some(amount) = part.strip_prefix("sat=") {
            saturate = amount.parse().unwrap_or(100);
        } else {
            contain |= part == "contain";
        }
    }
    let cap = dims.split_once('x').and_then(|(w, h)| {
        let (width, height) = (w.parse().ok()?, h.parse().ok()?);
        (width > 0 && height > 0).then_some(DecodeCap {
            width,
            height,
            contain,
            blur,
            saturate,
            tile,
        })
    });
    (&uri[..at], cap)
}
