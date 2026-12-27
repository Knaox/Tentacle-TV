//! Le nom d'une saison quand il dit PLUS que son numéro. Jellyfin rend « Season 3 », « Staffel 3 » ou « Specials » selon la
//! langue du fichier : l'app écrit alors « Saison 3 » dans la sienne. Un vrai nom (« Livre un : L'Eau ») s'ajoute.
//!
//! Portage à l'identique de `distinctSeasonName` (`titles/seasonTitle.ts`, tv-core).

const SEASON_WORDS: [&str; 15] = [
    // Rien : le numéro seul.
    "",
    "s",
    "season",
    "saison",
    "staffel",
    "temporada",
    "stagione",
    "seizoen",
    "sezon",
    "saeson",
    "sasong",
    "sesong",
    "kausi",
    "serie",
    "series",
];
const SPECIALS: [&str; 10] = [
    "special",
    "specials",
    "speciaux",
    "speciales",
    "especiales",
    "speciali",
    "sonderfolgen",
    "extra",
    "extras",
    "bonus",
];
const EPISODES: [&str; 4] = ["episode ", "episodes ", "episodio ", "episodios "];

/// Une lettre sans son accent ; `None` : un signe que la comparaison remplace par une espace.
fn plain_letter(letter: char) -> Option<char> {
    Some(match letter {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        '.' | ':' | '·' | '-' => return None,
        other if other.is_whitespace() => return None,
        other => other,
    })
}

fn plain(name: &str) -> String {
    let letters: String = name
        .to_lowercase()
        .chars()
        .map(|letter| plain_letter(letter).unwrap_or(' '))
        .collect();
    letters.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// « season 3 » : ce qui précède le numéro final, et lui.
fn trailing_number(words: &str) -> Option<(&str, f64)> {
    let head = words.trim_end_matches(|digit: char| digit.is_ascii_digit());
    let number = words[head.len()..].parse::<f64>().ok()?;
    Some((head.strip_suffix(' ').unwrap_or(head), number))
}

/// Le nom à ajouter après « Saison 3 » ou « Spéciaux » ; `None` : il n'en dit pas plus.
pub fn distinct_season_name(number: f64, name: Option<&str>) -> Option<String> {
    let trimmed = name.map(str::trim).filter(|name| !name.is_empty())?;
    let words = plain(trimmed);
    // « 3 » seul compris (rien avant le numéro).
    if let Some((head, told)) = trailing_number(&words)
        && told == number
        && SEASON_WORDS.contains(&head)
    {
        return None;
    }
    let bare = EPISODES
        .iter()
        .find_map(|word| words.strip_prefix(word))
        .unwrap_or(&words);
    (number != 0.0 || !SPECIALS.contains(&bare)).then(|| trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_generic_name_adds_nothing_whatever_its_language() {
        for name in [
            "Season 3",
            "Saison 3",
            "saison 03",
            "Staffel 3",
            "Temporada 3",
            "S3",
            "3",
            "  Season 3  ",
        ] {
            assert_eq!(distinct_season_name(3.0, Some(name)), None, "{name}");
        }
        for name in [
            "Specials",
            "Special",
            "Épisodes spéciaux",
            "Spéciaux",
            "Episodios especiales",
            "Extras",
            "Season 0",
        ] {
            assert_eq!(distinct_season_name(0.0, Some(name)), None, "{name}");
        }
        assert_eq!(distinct_season_name(12.0, None), None);
    }

    #[test]
    fn a_real_name_is_kept_and_so_is_another_number() {
        for (number, name) in [
            (1.0, "Book One: Water"),
            (2.0, "Le Retour"),
            (0.0, "OAV"),
            (2.0, "Season 1"),
            (4.0, "Part 2"),
        ] {
            assert_eq!(distinct_season_name(number, Some(name)).as_deref(), Some(name));
        }
    }
}
