//! Les FAMILLES de plateformes de « Pour vous » (`platforms.ts` de shared, `platformCatalog.ts`
//! d'api-client) : Crunchyroll et son canal Amazon ne font qu'un. Une famille a son id TMDB
//! principal (la valeur choisie et envoyée au serveur), ses frères, et des motifs de nom qui
//! rattrapent un canal ou un renommage de TMDB. Le menu montre les familles PRÉSENTES dans la
//! région (l'annuaire du serveur), chacune avec son logo ; sans annuaire, toutes.

use std::collections::BTreeMap;

use crate::library::search::nfd::nfd;

/// Une famille : clé stable, nom de marque (jamais traduit), ids TMDB (`ids[0]` principal), motifs.
pub struct PlatformFamily {
    pub key: &'static str,
    pub label: &'static str,
    pub ids: &'static [i64],
    pub patterns: &'static [&'static str],
}

/// Un nom qui porte l'un de ces mots est une boutique (location, achat), jamais un abonnement.
const NAME_EXCLUDES: [&str; 3] = ["store", "boutique", "vod"];

pub const PLATFORM_FAMILIES: [PlatformFamily; 11] = [
    family("netflix", "Netflix", &[8, 1796], &["netflix"]),
    family("disney", "Disney+", &[337], &["disney plus"]),
    family("prime", "Amazon Prime Video", &[119, 9, 2100], &["prime video"]),
    family("crunchyroll", "Crunchyroll", &[283, 1968], &["crunchyroll"]),
    family("appletv", "Apple TV", &[350, 2243], &["apple tv"]),
    family("paramount", "Paramount+", &[531, 582, 1853, 2303], &["paramount plus"]),
    family("max", "HBO Max", &[1899, 1825], &["hbo max", "max"]),
    family("adn", "ADN", &[415], &["animation digital network", "adn"]),
    family("ocs", "OCS", &[685, 56], &["ocs"]),
    family("canal", "Canal+", &[381, 345], &["canal plus"]),
    family("arte", "Arte", &[234, 236], &["arte"]),
];

const fn family(
    key: &'static str,
    label: &'static str,
    ids: &'static [i64],
    patterns: &'static [&'static str],
) -> PlatformFamily {
    PlatformFamily {
        key,
        label,
        ids,
        patterns,
    }
}

/// Le nom ramené à des mots comparables (`normalizePlatformName`) : sans accents ni casse, `+` lu
/// « plus », tout séparateur ramené à une espace.
pub fn normalize_platform_name(name: &str) -> String {
    let folded: String = nfd(name)
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect::<String>()
        .to_lowercase()
        .replace('+', " plus ");
    let spaced: String = folded
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                ' '
            }
        })
        .collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tokens(name: &str) -> Vec<String> {
    normalize_platform_name(name)
        .split(' ')
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

/// La meilleure occurrence (position, longueur en mots) d'un motif, en mots ENTIERS et CONTIGUS.
fn match_position(family: &PlatformFamily, tokens: &[String]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for pattern in family.patterns {
        let words = self::tokens(pattern);
        if words.is_empty() || words.len() > tokens.len() {
            continue;
        }
        let found = (0..=tokens.len() - words.len()).find(|at| tokens[*at..*at + words.len()] == words[..]);
        if let Some(at) = found
            && best.is_none_or(|(b_at, b_len)| at < b_at || (at == b_at && words.len() > b_len))
        {
            best = Some((at, words.len()));
        }
    }
    best
}

fn excluded(tokens: &[String]) -> bool {
    tokens.iter().any(|token| NAME_EXCLUDES.contains(&token.as_str()))
}

fn family_of_name(name: &str) -> Option<&'static PlatformFamily> {
    let tokens = tokens(name);
    if excluded(&tokens) {
        return None;
    }
    let mut best: Option<(&'static PlatformFamily, (usize, usize))> = None;
    for family in &PLATFORM_FAMILIES {
        let Some(found) = match_position(family, &tokens) else {
            continue;
        };
        if best.is_none_or(|(_, (at, len))| found.0 < at || (found.0 == at && found.1 > len)) {
            best = Some((family, found));
        }
    }
    best.map(|(family, _)| family)
}

/// La famille d'une plateforme de l'annuaire : l'id d'abord, le nom en repli (`familyOfProvider`).
pub fn family_of_provider(id: i64, name: &str) -> Option<&'static PlatformFamily> {
    PLATFORM_FAMILIES
        .iter()
        .find(|family| family.ids.contains(&id))
        .or_else(|| family_of_name(name))
}

/// Une plateforme de l'annuaire du serveur.
pub struct Provider<'a> {
    pub id: i64,
    pub name: &'a str,
    pub logo: Option<&'a str>,
}

/// Une entrée du menu : la famille, et son logo (chemin TMDB).
pub struct CatalogEntry {
    pub family: &'static PlatformFamily,
    pub logo: Option<String>,
}

/// Le catalogue du menu (`buildPlatformCatalog`) : les familles PRÉSENTES dans la région, dans
/// l'ordre des familles ; logo : celui de l'id principal, sinon d'un id régional, sinon celui que la
/// plateforme régionale porte. Sans annuaire, toutes les familles (logo de la carte s'il y en a).
pub fn platform_catalog(regional: &[Provider<'_>], logos: &BTreeMap<i64, String>) -> Vec<CatalogEntry> {
    if regional.is_empty() {
        return PLATFORM_FAMILIES
            .iter()
            .map(|family| CatalogEntry {
                family,
                logo: family.ids.iter().find_map(|id| logos.get(id).cloned()),
            })
            .collect();
    }
    PLATFORM_FAMILIES
        .iter()
        .filter_map(|family| {
            let found: Vec<&Provider<'_>> = regional
                .iter()
                .filter(|provider| family_of_provider(provider.id, provider.name).is_some_and(|f| f.key == family.key))
                .collect();
            if found.is_empty() {
                return None;
            }
            let ordered = family
                .ids
                .iter()
                .filter_map(|id| found.iter().find(|p| p.id == *id))
                .chain(found.iter().filter(|p| !family.ids.contains(&p.id)));
            let logo = logos.get(&family.ids[0]).cloned().or_else(|| {
                ordered
                    .map(|p| logos.get(&p.id).cloned().or(p.logo.map(str::to_owned)))
                    .find(Option::is_some)
                    .flatten()
            });
            Some(CatalogEntry { family, logo })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_compare_without_accents_case_or_plus() {
        assert_eq!(normalize_platform_name("Canal+ Séries"), "canal plus series");
        assert_eq!(normalize_platform_name("  Disney Plus "), "disney plus");
    }

    #[test]
    fn a_channel_belongs_to_the_brand_named_first_and_stores_to_none() {
        let key = |id: i64, name: &str| family_of_provider(id, name).map(|f| f.key);
        assert_eq!(key(1968, "Crunchyroll Amazon Channel"), Some("crunchyroll"));
        assert_eq!(key(9999, "Paramount Plus Apple TV Channel"), Some("paramount"));
        assert_eq!(key(9998, "Cinemax"), None, "« max » en mot entier seulement");
        assert_eq!(key(2, "Apple TV Store"), None, "une boutique n'est pas un abonnement");
    }

    #[test]
    fn the_catalog_keeps_the_families_present_in_the_region_with_a_logo() {
        let regional = [
            Provider {
                id: 8,
                name: "Netflix",
                logo: Some("/n.jpg"),
            },
            Provider {
                id: 1968,
                name: "Crunchyroll Amazon Channel",
                logo: Some("/c2.jpg"),
            },
        ];
        let logos = BTreeMap::from([(283, "/c.jpg".to_owned())]);
        let catalog = platform_catalog(&regional, &logos);
        let keys: Vec<&str> = catalog.iter().map(|e| e.family.key).collect();
        assert_eq!(keys, ["netflix", "crunchyroll"]);
        assert_eq!(catalog[0].logo.as_deref(), Some("/n.jpg"));
        assert_eq!(
            catalog[1].logo.as_deref(),
            Some("/c.jpg"),
            "le logo de l'id principal d'abord"
        );
        assert_eq!(platform_catalog(&[], &BTreeMap::new()).len(), PLATFORM_FAMILIES.len());
    }
}
