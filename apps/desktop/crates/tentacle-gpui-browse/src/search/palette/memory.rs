//! CE QUE LA PALETTE SAIT DÉJÀ : ses dernières réponses, et chaque titre, personne ou genre qu'elles ont
//! montré. À la frappe, elle répond avec eux à l'image SUIVANTE (`guess`) ; la réponse du serveur prend
//! ensuite la place. Rien ne se demande pour cela, rien ne sort de l'appareil ; un changement de compte
//! l'oublie (elle vit dans le cache des réponses du moteur).
use std::cell::RefCell;
use std::rc::Rc;

use tentacle_client::search_highlight::{highlight_ranges, query_terms};
use tentacle_client::{OmniboxLine, OmniboxOption, OmniboxPalette, OmniboxSection, OmniboxTarget};
use tentacle_gpui_kit::engine::{self, QueryKey};
use tentacle_gpui_kit::i18n;

/// Les réponses gardées, et les lignes connues.
const ANSWERS: usize = 32;
const LINES: usize = 800;
/// Ce qu'une réponse d'ici montre au plus : le meilleur, puis de quoi remplir la feuille.
const SHOWN: usize = 7;

type Known = (OmniboxOption, OmniboxLine);

#[derive(Default)]
pub(super) struct Memory {
    answers: Vec<OmniboxPalette>,
    lines: Vec<Known>,
}

/// La mémoire de ce compte, dans cette langue.
pub(super) fn memory() -> Rc<RefCell<Memory>> {
    let key = QueryKey::new("search.palette.memory", &i18n::current_lang().code());
    engine::recall(&key).unwrap_or_else(|| {
        let fresh = Rc::<RefCell<Memory>>::default();
        engine::keep(&key, fresh.clone());
        fresh
    })
}

/// La place d'une ligne de cette sorte hors du meilleur résultat ; `None` : elle ne se devine pas.
fn home_of(target: &OmniboxTarget) -> Option<OmniboxSection> {
    Some(match target {
        OmniboxTarget::Item { hit } => match hit.pointer("/item/Type").and_then(|kind| kind.as_str()) {
            Some("Movie") => OmniboxSection::Movies,
            Some("Series") => OmniboxSection::Series,
            Some("BoxSet") => OmniboxSection::Collections,
            _ => return None,
        },
        OmniboxTarget::Person { .. } => OmniboxSection::People,
        OmniboxTarget::Facet { .. } => OmniboxSection::Facets,
        _ => return None,
    })
}

/// Le titre répond-il à la saisie : `None` non ; sinon son rang (0 : il commence par elle). PUR.
fn rank(title: &str, terms: &[String]) -> Option<u8> {
    let hits: Vec<_> = terms
        .iter()
        .map(|term| highlight_ranges(title, std::slice::from_ref(term)))
        .collect();
    if hits.is_empty() || hits.iter().any(Vec::is_empty) {
        return None;
    }
    Some(u8::from(hits[0][0].0 != 0))
}

impl Memory {
    pub(super) fn learn(&mut self, answer: &OmniboxPalette) {
        self.answers.retain(|known| known.query != answer.query);
        if self.answers.len() >= ANSWERS {
            self.answers.remove(0);
        }
        self.answers.push(answer.clone());
        for (option, line) in answer.options.iter().zip(&answer.lines) {
            let Some(section) = home_of(&option.target).filter(|_| line.path.is_some()) else {
                continue;
            };
            let mut line = line.clone();
            // « Avec Cary Grant », « Lire » : la raison et le bouton d'une autre saisie.
            (line.reason, line.play_id) = (None, None);
            let known = OmniboxOption {
                section,
                ..option.clone()
            };
            self.lines.retain(|(_, seen)| seen.path != line.path);
            if self.lines.len() >= LINES {
                self.lines.remove(0);
            }
            self.lines.push((known, line));
        }
    }

    /// La réponse déjà reçue à cette saisie.
    pub(super) fn answer(&self, query: &str) -> Option<OmniboxPalette> {
        self.answers.iter().find(|known| known.query == query).cloned()
    }

    /// Une réponse tirée de ce qu'on a déjà vu ; `None` : rien n'y ressemble.
    pub(super) fn guess(&self, query: &str) -> Option<OmniboxPalette> {
        let terms = query_terms(query);
        let mut found: Vec<(u8, usize, &Known)> = self
            .lines
            .iter()
            .enumerate()
            .filter_map(|(at, known)| {
                let title = rank(&known.1.title, &terms)?;
                let kind = match known.0.section {
                    OmniboxSection::Facets => 6,
                    OmniboxSection::People => 2,
                    _ => 0,
                };
                // Les derniers vus d'abord, à rang égal.
                Some((title + kind, self.lines.len() - at, known))
            })
            .collect();
        found.sort_by_key(|(rank, age, _)| (*rank, *age));
        found.truncate(SHOWN);
        let mut found: Vec<Known> = found.into_iter().map(|(_, _, known)| known.clone()).collect();
        let (first, line) = found.first_mut()?;
        if first.section != OmniboxSection::Facets {
            if let OmniboxTarget::Item { hit } = &first.target
                && first.section == OmniboxSection::Movies
            {
                line.play_id = hit.pointer("/item/Id").and_then(|id| id.as_str()).map(str::to_owned);
            }
            first.section = OmniboxSection::Top;
        }
        // Les mêmes sections, dans le même ordre, que la réponse qui va suivre.
        found.sort_by_key(|(option, _)| section_rank(option.section));
        let (options, lines) = found.into_iter().unzip();
        Some(OmniboxPalette {
            query: query.to_owned(),
            options,
            lines,
            completion: None,
            totals: [None; 4],
            took_ms: None,
            terms,
        })
    }
}

fn section_rank(section: OmniboxSection) -> u8 {
    match section {
        OmniboxSection::Top => 0,
        OmniboxSection::Movies => 1,
        OmniboxSection::Series => 2,
        OmniboxSection::Collections => 3,
        OmniboxSection::People => 4,
        _ => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn title(name: &str, kind: &str) -> (OmniboxOption, OmniboxLine) {
        let line = json!({
            "title": name, "meta": [], "metaTail": null, "reason": null, "imageUrl": null, "image": "poster",
            "initials": null, "progress": null, "played": false, "count": null,
            "path": format!("/media/{name}"), "playId": null,
        });
        let option = json!({
            "key": name, "section": "movies",
            "target": { "type": "item", "hit": { "item": { "Id": name, "Name": name, "Type": kind } } },
        });
        (
            serde_json::from_value(option).expect("option"),
            serde_json::from_value(line).expect("ligne"),
        )
    }

    fn known(titles: &[(&str, &str)]) -> Memory {
        let (options, lines) = titles.iter().map(|(name, kind)| title(name, kind)).unzip();
        let mut memory = Memory::default();
        memory.learn(&OmniboxPalette {
            query: "tout".into(),
            options,
            lines,
            completion: None,
            totals: [None; 4],
            took_ms: None,
            terms: Vec::new(),
        });
        memory
    }

    #[test]
    fn a_letter_more_is_answered_from_what_was_already_shown() {
        let memory = known(&[
            ("Spring", "Movie"),
            ("Sprite Fright", "Movie"),
            ("Le Printemps", "Movie"),
        ]);
        let guess = memory.guess("spri").expect("une réponse");
        assert_eq!(guess.query, "spri");
        assert_eq!(guess.lines.len(), 2);
        assert_eq!(guess.options[0].section, OmniboxSection::Top);
        assert!(guess.lines[0].play_id.is_some(), "un film se lit d'ici");
        assert!(memory.guess("zzz").is_none());
        assert!(memory.guess("  ").is_none());
    }

    #[test]
    fn a_title_that_starts_with_it_comes_before_one_that_contains_it_and_accents_do_not_count() {
        let memory = known(&[("Le Château ambulant", "Movie"), ("Châteaux de sable", "Series")]);
        let guess = memory.guess("chateau").expect("une réponse");
        assert_eq!(guess.lines[0].title, "Châteaux de sable");
        assert!(guess.lines[0].play_id.is_none(), "une série ouvre sa fiche");
        assert_eq!(guess.lines[1].title, "Le Château ambulant");
    }

    #[test]
    fn the_same_title_is_known_once_and_the_answer_comes_back_whole() {
        let mut memory = known(&[("Spring", "Movie")]);
        let again = memory.answer("tout").expect("gardée");
        memory.learn(&again);
        assert_eq!(memory.lines.len(), 1);
        assert!(memory.answer("autre").is_none());
    }
}
