//! QUELLE AMBIANCE une recherche NOMME (`moodModel.ts`) : comparée aux mots que l'extension donne, sans requête de plus.
//!
//! Une fois les mots de remplissage ôtés (« musique », « pour »…), elle EST l'un de ses mots (« chill »), ou elle en contient un
//! en entier et reste courte (trois mots au plus) ; un seul mot de quatre lettres peut aussi en être le début (« détent »).
//! Un titre de chanson plus long ne fait pas sortir « Sport ».

use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

use crate::context::CoreContext;
use crate::octave::extension::MusicProvider;
use crate::octave::extension::moods::moods;
use crate::octave::js;

const SHOWN: usize = 2;
/// L'extension sert sa liste sans rien demander à personne : une demi-heure.
const KEPT_MS: i64 = 30 * 60_000;
const FILLERS: [&str; 27] = [
    "musique",
    "musiques",
    "music",
    "playlist",
    "playlists",
    "mix",
    "pour",
    "for",
    "de",
    "du",
    "des",
    "la",
    "le",
    "les",
    "une",
    "un",
    "a",
    "an",
    "the",
    "to",
    "songs",
    "chansons",
    "titres",
    "ambiance",
    "mood",
    "vibe",
    "vibes",
];

fn words(text: &str) -> Vec<String> {
    let folded: String = text
        .nfkd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect::<String>()
        .to_lowercase();
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// 3 : exact ; 2 : contenu ; 1 : début de mot ; 0 : rien.
fn score(query: &[String], keyword: &str) -> u8 {
    let (query_text, keyword) = (query.join(" "), words(keyword).join(" "));
    if keyword.is_empty() || query.is_empty() {
        return 0;
    }
    if query_text == keyword {
        3
    } else if query.len() <= 3 && format!(" {query_text} ").contains(&format!(" {keyword} ")) {
        2
    } else if query.len() == 1 && js::utf16_len(&query_text) >= 4 && keyword.starts_with(&query_text) {
        1
    } else {
        0
    }
}

/// Les ambiances que la recherche nomme, la meilleure d'abord. PUR.
pub(super) fn named_by(query: &str, moods: &[Value]) -> Vec<Value> {
    let all = words(query);
    let meant: Vec<String> = all
        .iter()
        .filter(|word| !FILLERS.contains(&word.as_str()))
        .cloned()
        .collect();
    let query = if meant.is_empty() { all } else { meant };
    let mut found: Vec<(u8, &Value)> = moods
        .iter()
        .filter_map(|mood| {
            let keywords = mood["keywords"].as_array()?.iter().filter_map(Value::as_str);
            let best = keywords.map(|keyword| score(&query, keyword)).max().unwrap_or(0);
            (best > 0).then_some((best, mood))
        })
        .collect();
    // Tri stable : à égalité, l'ordre de l'extension.
    found.sort_by(|(a, _), (b, _)| b.cmp(a));
    found.into_iter().take(SHOWN).map(|(_, mood)| mood.clone()).collect()
}

#[derive(Default)]
struct Kept {
    of: String,
    at: i64,
    moods: Vec<Value>,
}

/// Les ambiances de l'extension, gardées un moment.
pub(super) async fn known(context: &CoreContext, provider: &MusicProvider, lang: &str) -> Vec<Value> {
    let lang = js::utf16_prefix(lang, 2);
    let of = format!("{}|{lang}", provider.plugin_id);
    let now = context.now_ms();
    let kept = context.read_state(|kept: &Kept| {
        (kept.of == of && (0..KEPT_MS).contains(&(now - kept.at))).then(|| kept.moods.clone())
    });
    if let Some(moods) = kept {
        return moods;
    }
    let Value::Array(moods) = moods(context, provider, lang).await else {
        return Vec::new();
    };
    // Une panne rend une liste vide : elle ne se garde pas.
    if !moods.is_empty() {
        let moods = moods.clone();
        context.with_state(|kept: &mut Kept| *kept = Kept { of, at: now, moods });
    }
    moods
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn named(query: &str) -> Vec<String> {
        let moods = [
            json!({ "id": "chill", "keywords": ["détente", "chill"] }),
            json!({ "id": "sleep", "keywords": ["dormir", "sommeil"] }),
            json!({ "id": "sport", "keywords": ["sport", "running"] }),
        ];
        let found = named_by(query, &moods);
        found
            .iter()
            .map(|mood| mood["id"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn a_search_names_a_mood_without_stealing_a_title() {
        assert_eq!(named("Chill"), ["chill"]);
        assert_eq!(named("musique pour dormir"), ["sleep"]);
        assert_eq!(named("chill vibes"), ["chill"]);
        assert_eq!(named("detent"), ["chill"]);
        assert!(named("running up that hill").is_empty());
        assert!(named("spo").is_empty());
        assert!(named("").is_empty());
    }
}
