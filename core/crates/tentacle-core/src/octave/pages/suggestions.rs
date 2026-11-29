//! Les SUGGESTIONS de la barre de recherche d'Octave, pendant la frappe — `shared/octave/pages/suggestionModel.ts`.
//! Trois sources sans coût réseau vers l'extérieur — les recherches récentes, la bibliothèque (quelques artistes,
//! titres, albums de l'index local), les suggestions locales d'une extension — en UNE liste, dans l'ordre que
//! parcourent les flèches : récentes, artistes, titres, albums ; la bibliothèque avant l'extension ; un même texte
//! cherché une fois. Barre vide : aucune liste (les récentes sont dans la page). Une suggestion n'est qu'un TEXTE à
//! chercher.

use serde_json::{Value, json};

use crate::octave::lists::list_view::search_tokens;

pub const SUGGESTIONS_MAX: usize = 8;
const KINDS: [&str; 4] = ["recent", "artist", "track", "album"];

fn per_kind(kind: &str) -> usize {
    match kind {
        "track" => 4,
        "album" => 2,
        _ => 3,
    }
}

/// Chaque mot tapé commence un mot de la suggestion (le dernier peut être inachevé).
pub fn matches_draft(draft_words: &[String], text: &str) -> bool {
    let words = search_tokens(text);
    draft_words
        .iter()
        .all(|word| words.iter().any(|candidate| candidate.starts_with(word.as_str())))
}

fn text_of(input: &Value) -> Option<String> {
    if let Some(text) = input["text"].as_str().filter(|text| !text.is_empty()) {
        return Some(text.to_owned());
    }
    let title = input["title"].as_str()?;
    Some(match (input["kind"].as_str(), input["subtitle"].as_str()) {
        (Some("artist"), _) | (_, None) => title.to_owned(),
        (_, Some(subtitle)) => format!("{title} {subtitle}"),
    })
}

/// `library` : la bibliothèque PUIS l'extension, chacune `{ kind, title, subtitle, text?, unplayable? }`.
pub fn build_suggestions(draft: &str, recents: &[String], library: &[Value]) -> Vec<Value> {
    let words = search_tokens(draft);
    if words.is_empty() {
        return Vec::new();
    }
    let mut seen: Vec<String> = Vec::new();
    let mut buckets: Vec<Vec<Value>> = KINDS.iter().map(|_| Vec::new()).collect();
    let mut add = |kind: &str, title: &str, subtitle: Option<&str>, text: &str, unplayable: Option<&Value>| {
        let folded = search_tokens(text).join(" ");
        let Some(at) = KINDS.iter().position(|known| *known == kind) else {
            return;
        };
        if folded.is_empty() || seen.contains(&folded) || buckets[at].len() >= per_kind(kind) {
            return;
        }
        seen.push(folded.clone());
        let mut suggestion = json!({ "id": format!("{kind}:{folded}"), "kind": kind, "text": text,
            "title": title, "subtitle": subtitle });
        if let Some(reason) = unplayable.filter(|_| kind == "track") {
            suggestion["unplayable"] = reason.clone();
        }
        buckets[at].push(suggestion);
    };
    for recent in recents {
        if matches_draft(&words, recent) {
            add("recent", recent, None, recent, None);
        }
    }
    for input in library {
        let (Some(kind), Some(title)) = (input["kind"].as_str(), input["title"].as_str()) else {
            continue;
        };
        let subtitle = input["subtitle"].as_str();
        let haystack = format!("{title} {}", subtitle.unwrap_or(""));
        if matches_draft(&words, &haystack)
            && let Some(text) = text_of(input)
        {
            add(
                kind,
                title,
                subtitle,
                &text,
                input.get("unplayable").filter(|value| !value.is_null()),
            );
        }
    }
    buckets.into_iter().flatten().take(SUGGESTIONS_MAX).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn texts(out: &[Value]) -> Vec<(String, String)> {
        out.iter()
            .map(|s| {
                (
                    s["kind"].as_str().unwrap().to_owned(),
                    s["text"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn une_barre_vide_ne_propose_rien() {
        let recents = ["radiohead".to_owned()];
        assert!(build_suggestions("   ", &recents, &[json!({ "kind": "artist", "title": "Queen" })]).is_empty());
    }

    #[test]
    fn les_recentes_qui_commencent_comme_la_frappe_restent_en_tete() {
        let recents = ["radiohead", "queen", "rammstein"].map(str::to_owned);
        let out = build_suggestions("ra", &recents, &[]);
        assert_eq!(
            texts(&out),
            [
                ("recent".to_owned(), "radiohead".to_owned()),
                ("recent".to_owned(), "rammstein".to_owned())
            ]
        );
    }

    #[test]
    fn la_frappe_filtre_par_debut_de_mot_accents_et_casse_confondus() {
        assert!(matches_draft(&search_tokens("tame im"), "Tame Impala"));
        assert!(matches_draft(&search_tokens("mane"), "Måneskin"));
        assert!(!matches_draft(&search_tokens("pala"), "Tame Impala"));
    }

    #[test]
    fn recentes_puis_artistes_titres_albums_un_meme_texte_une_fois() {
        let library = [
            json!({ "kind": "track", "title": "Radioactive", "subtitle": "Imagine Dragons" }),
            json!({ "kind": "artist", "title": "Imagine Dragons", "subtitle": null }),
            json!({ "kind": "artist", "title": "Imagine Dragons", "subtitle": null }),
            json!({ "kind": "track", "title": "Imagine", "subtitle": "John Lennon" }),
            json!({ "kind": "album", "title": "Imagine", "subtitle": "John Lennon" }),
            json!({ "kind": "album", "title": "Night Visions", "subtitle": "Imagine Dragons" }),
        ];
        let out = build_suggestions(
            "imag",
            &["imagine dragons thunder".to_owned(), "queen".to_owned()],
            &library,
        );
        assert_eq!(
            texts(&out),
            [
                ("recent", "imagine dragons thunder"),
                ("artist", "Imagine Dragons"),
                ("track", "Radioactive Imagine Dragons"),
                ("track", "Imagine John Lennon"),
                ("album", "Night Visions Imagine Dragons"),
            ]
            .map(|(kind, text)| (kind.to_owned(), text.to_owned()))
        );
    }

    #[test]
    fn jamais_plus_que_le_maximum_et_des_identifiants_stables() {
        let many: Vec<Value> = (0..20)
            .map(|i| json!({ "kind": "track", "title": format!("Song {i}"), "subtitle": "Band" }))
            .collect();
        let a = build_suggestions("so", &[], &many);
        let b = build_suggestions("son", &[], &many);
        assert!(a.len() <= SUGGESTIONS_MAX);
        assert_eq!(a[0]["id"], b[0]["id"]);
    }
}
