//! Le texte du maître HLS donné au LECTEUR — portage de `startVariant` et
//! `renderMaster` (`apps/backend/src/services/trailers/hlsPlaylists.ts`), les
//! adresses de YouTube gardées telles quelles (pas de relais en connexion
//! directe) — et sa remise au lecteur SANS serveur : le texte voyage DANS
//! l'adresse (`memory://…` pour mpv, qui lit ce qui suit comme le contenu du
//! flux). Module pur.

use super::trailer_master::{Master, MasterVariant, START_HEIGHT, attribute, height_of};

/// Le préfixe d'un maître donné dans l'adresse : mpv lit la suite comme le fichier lui-même.
pub const INLINE_PREFIX: &str = "memory://";

/// L'adresse qui PORTE ce maître (aucun serveur pour le servir).
pub fn inline_url(master_text: &str) -> String {
    format!("{INLINE_PREFIX}{master_text}")
}

/// Le texte d'un maître donné dans une adresse ; `None` : une adresse ordinaire.
pub fn inline_text(url: &str) -> Option<&str> {
    url.strip_prefix(INLINE_PREFIX)
        .filter(|text| text.starts_with("#EXTM3U"))
}

/// La variante de départ (`startVariant`) : la plus haute jusqu'à 720p, sinon la plus basse.
pub fn start_variant(variants: &[MasterVariant]) -> Option<&MasterVariant> {
    let mut by_bandwidth: Vec<&MasterVariant> = variants.iter().collect();
    by_bandwidth.sort_by(|a, b| a.bandwidth.total_cmp(&b.bandwidth));
    let fitting = by_bandwidth
        .iter()
        .rfind(|variant| variant.height > 0.0 && variant.height <= START_HEIGHT);
    fitting.or(by_bandwidth.first()).copied()
}

/// Les hauteurs du maître, de la plus haute à la plus basse, sans doublon.
pub fn heights_of(master: &Master) -> Vec<f64> {
    let mut heights: Vec<f64> = master.variants.iter().map(|variant| variant.height).collect();
    heights.sort_by(|a, b| b.total_cmp(a));
    heights.dedup();
    heights.retain(|height| *height > 0.0);
    heights
}

/// Le texte du maître donné au lecteur (`renderMaster`) : la variante de départ
/// en tête, les autres par débit croissant. Avec `height`, le maître RÉDUIT à
/// cette qualité — ses variantes de cette hauteur seules (la plus riche en
/// tête), et leur audio. Une hauteur absente rend le maître entier.
pub fn render_master(master: &Master, height: Option<f64>) -> String {
    let mut fixed: Vec<&MasterVariant> = height
        .filter(|height| *height != 0.0)
        .map(|height| {
            master
                .variants
                .iter()
                .filter(|variant| variant.height == height)
                .collect()
        })
        .unwrap_or_default();
    fixed.sort_by(|a, b| b.bandwidth.total_cmp(&a.bandwidth));
    let variants: Vec<&MasterVariant> = if fixed.is_empty() {
        let start = start_variant(&master.variants);
        let mut rest: Vec<&MasterVariant> = master
            .variants
            .iter()
            .filter(|variant| start.is_none_or(|start| !std::ptr::eq(*variant, start)))
            .collect();
        rest.sort_by(|a, b| a.bandwidth.total_cmp(&b.bandwidth));
        start.into_iter().chain(rest).collect()
    } else {
        fixed
    };
    let mut out = vec!["#EXTM3U".to_owned()];
    out.extend(master.header.iter().cloned());
    for track in &master.audio {
        if variants
            .iter()
            .any(|variant| variant.audio_group.as_deref() == Some(track.group.as_str()))
        {
            out.push(with_uri(&track.line, &track.upstream));
        }
    }
    for variant in variants {
        out.push(variant.inf.clone());
        out.push(variant.upstream.clone());
    }
    format!("{}\n", out.join("\n"))
}

/// La ligne, son premier `URI="…"` remplacé.
fn with_uri(line: &str, uri: &str) -> String {
    let Some(at) = line.find("URI=\"") else {
        return line.to_owned();
    };
    match line[at + 5..].find('"') {
        Some(end) => format!("{}URI=\"{uri}\"{}", &line[..at], &line[at + 5 + end + 1..]),
        None => line.to_owned(),
    }
}

/// Un maître DÉJÀ rendu, réduit à une hauteur : ses variantes de cette hauteur seules, et leur
/// audio — le lecteur n'ouvre qu'elles (mpv ouvrirait TOUTES les variantes d'un maître entier
/// avant la première image). Une hauteur que le maître n'a pas : le même texte.
pub fn at_height(master_text: &str, height: f64) -> String {
    let lines: Vec<&str> = master_text.lines().collect();
    let mut kept: Vec<(&str, &str)> = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        index += 1;
        if line.starts_with("#EXT-X-STREAM-INF:")
            && let Some(uri) = lines.get(index).filter(|uri| !uri.starts_with('#'))
        {
            index += 1;
            if height_of(line) == height {
                kept.push((line, *uri));
            }
        }
    }
    if kept.is_empty() {
        return master_text.to_owned();
    }
    let groups: Vec<String> = kept.iter().filter_map(|(inf, _)| attribute(inf, "AUDIO")).collect();
    let mut out: Vec<&str> = lines
        .iter()
        .copied()
        .take_while(|line| !line.starts_with("#EXT-X-STREAM-INF:"))
        .filter(|line| {
            !line.starts_with("#EXT-X-MEDIA:")
                || attribute(line, "GROUP-ID").is_some_and(|group| groups.contains(&group))
        })
        .collect();
    for (inf, uri) in kept {
        out.push(inf);
        out.push(uri);
    }
    format!("{}\n", out.join("\n"))
}
