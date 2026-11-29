//! LA RELECTURE des messages du cœur par un client Rust qui n'est pas dans
//! son processus (le web : le moteur dans un Worker ; le bureau : le moteur
//! sur son fil). Les réponses et les évènements portent des TEXTES FIXES
//! (`&'static str` : codes de refus, noms de fournisseurs, clés i18n — des
//! listes fermées du cœur) : relus depuis le JSON, ils repassent par une
//! table qui ne garde chaque texte qu'UNE fois.
//!
//! La table est bornée : un pair qui inventerait des textes sans fin (ce
//! n'est jamais le cœur) est refusé à la relecture, plutôt que de faire
//! grossir la mémoire.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::de::Error;
use serde::{Deserialize, Deserializer};

/// Un texte fixe du cœur, dans un type RELISIBLE. Écrit ainsi — et non
/// `&'static str` — parce que serde prend tout champ `&str` pour un emprunt
/// du JSON : le type ne se relirait plus que d'un texte éternel
/// (`Deserialize<'static>`), et aucun message qui le contient avec lui.
pub type FixedStr = &'static str;

/// Bien au-delà de ce que les listes fermées du cœur comptent de textes.
const MAX_TEXTS: usize = 8_192;
/// Un code, une clé : jamais un roman.
const MAX_TEXT_BYTES: usize = 256;
/// Bien au-delà de ce que le cœur compte de LISTES fixes (les appelants d'une route…).
const MAX_LISTS: usize = 1_024;

thread_local! {
    static TEXTS: RefCell<BTreeSet<&'static str>> = const { RefCell::new(BTreeSet::new()) };
    static LISTS: RefCell<BTreeMap<Vec<&'static str>, &'static [&'static str]>> = const { RefCell::new(BTreeMap::new()) };
}

/// Le texte fixe de ce texte : le même à chaque fois ; `None` : la table est pleine, ou le texte trop long.
pub fn fixed_text(text: &str) -> Option<&'static str> {
    TEXTS.with(|texts| {
        if let Some(known) = texts.borrow().get(text) {
            return Some(*known);
        }
        if text.len() > MAX_TEXT_BYTES || texts.borrow().len() >= MAX_TEXTS {
            return None;
        }
        let kept: &'static str = Box::leak(text.to_owned().into_boxed_str());
        texts.borrow_mut().insert(kept);
        Some(kept)
    })
}

/// La liste fixe de ces textes : gardée une fois par contenu.
fn fixed_list(texts: Vec<&'static str>) -> Option<&'static [&'static str]> {
    LISTS.with(|lists| {
        if let Some(known) = lists.borrow().get(&texts) {
            return Some(*known);
        }
        if lists.borrow().len() >= MAX_LISTS {
            return None;
        }
        let kept: &'static [&'static str] = Box::leak(texts.clone().into_boxed_slice());
        lists.borrow_mut().insert(texts, kept);
        Some(kept)
    })
}

/// Une forme qui porte des textes fixes — un texte, une option, une liste, un
/// tableau, un couple, une table — relue depuis sa jumelle POSSÉDÉE.
pub trait Fixed: Sized {
    type Owned: for<'de> Deserialize<'de>;
    /// `None` : un texte refusé (trop long, table pleine), ou une forme qui ne tient pas.
    fn fix(owned: Self::Owned) -> Option<Self>;
}

impl Fixed for &'static str {
    type Owned = String;
    fn fix(owned: String) -> Option<Self> {
        fixed_text(&owned)
    }
}

impl Fixed for String {
    type Owned = String;
    fn fix(owned: String) -> Option<Self> {
        Some(owned)
    }
}

impl<T: Fixed> Fixed for Option<T> {
    type Owned = Option<T::Owned>;
    fn fix(owned: Self::Owned) -> Option<Self> {
        match owned {
            None => Some(None),
            Some(value) => T::fix(value).map(Some),
        }
    }
}

impl<T: Fixed> Fixed for Vec<T> {
    type Owned = Vec<T::Owned>;
    fn fix(owned: Self::Owned) -> Option<Self> {
        owned.into_iter().map(T::fix).collect()
    }
}

impl<T: Fixed, const N: usize> Fixed for [T; N] {
    type Owned = Vec<T::Owned>;
    fn fix(owned: Self::Owned) -> Option<Self> {
        let values: Vec<T> = owned.into_iter().map(T::fix).collect::<Option<_>>()?;
        values.try_into().ok()
    }
}

impl<A: Fixed, B: Fixed> Fixed for (A, B) {
    type Owned = (A::Owned, B::Owned);
    fn fix((first, second): Self::Owned) -> Option<Self> {
        Some((A::fix(first)?, B::fix(second)?))
    }
}

impl<V: for<'de> Deserialize<'de>> Fixed for BTreeMap<&'static str, V> {
    type Owned = BTreeMap<String, V>;
    fn fix(owned: Self::Owned) -> Option<Self> {
        owned
            .into_iter()
            .map(|(key, value)| Some((fixed_text(&key)?, value)))
            .collect()
    }
}

impl Fixed for &'static [&'static str] {
    type Owned = Vec<String>;
    fn fix(owned: Vec<String>) -> Option<Self> {
        fixed_list(owned.iter().map(|text| fixed_text(text)).collect::<Option<_>>()?)
    }
}

/// `#[serde(deserialize_with = "crate::wire::fixed")]` — un champ à texte fixe, quelle que soit sa forme.
pub fn fixed<'de, D: Deserializer<'de>, T: Fixed>(deserializer: D) -> Result<T, D::Error> {
    T::fix(T::Owned::deserialize(deserializer)?).ok_or_else(|| D::Error::custom("texte fixe refusé"))
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::{FixedStr, fixed_text};

    #[derive(Deserialize)]
    struct Sample {
        #[serde(deserialize_with = "super::fixed")]
        code: FixedStr,
        #[serde(default, deserialize_with = "super::fixed")]
        hint: Option<FixedStr>,
        #[serde(deserialize_with = "super::fixed")]
        keys: Vec<&'static str>,
        #[serde(default, deserialize_with = "super::fixed")]
        pair: Option<[&'static str; 2]>,
        #[serde(default, deserialize_with = "super::fixed")]
        callers: Option<&'static [&'static str]>,
        #[serde(default, deserialize_with = "super::fixed")]
        writes: Vec<(&'static str, String)>,
    }

    /// Un message qui CONTIENT un type à texte fixe se relit de n'importe quel JSON (jamais `Deserialize<'static>`).
    #[derive(Deserialize)]
    struct Holder {
        sample: Sample,
    }

    #[test]
    fn a_fixed_text_is_kept_once_and_read_back_from_json() {
        let first = fixed_text("no_session");
        let second = fixed_text(&String::from("no_session"));
        assert_eq!(
            first.map(str::as_ptr),
            second.map(str::as_ptr),
            "le même texte, une seule fois"
        );
        let sample: Sample = serde_json::from_str(r#"{"code":"not_found","keys":["a","b"]}"#).expect("relu");
        assert_eq!(
            (sample.code, sample.hint, sample.keys),
            ("not_found", None, vec!["a", "b"])
        );
        let json = String::from(r#"{"sample":{"code":"x","hint":"player:retry","keys":[],"writes":[["k","v"]]}}"#);
        let held: Holder = serde_json::from_str(&json).expect("relu");
        assert_eq!(held.sample.hint, Some("player:retry"));
        assert_eq!(held.sample.writes, vec![("k", String::from("v"))]);
    }

    #[test]
    fn every_shape_of_fixed_text_is_read_back() {
        let shaped: Sample =
            serde_json::from_str(r#"{"code":"x","keys":[],"pair":["a","b"],"callers":["web","tv"]}"#).expect("relu");
        assert_eq!(shaped.pair, Some(["a", "b"]));
        let again: Sample = serde_json::from_str(r#"{"code":"x","keys":[],"callers":["web","tv"]}"#).expect("relu");
        // Une liste fixe de même contenu est la MÊME liste : rien ne grossit à chaque relecture.
        assert_eq!(shaped.callers.map(<[_]>::as_ptr), again.callers.map(<[_]>::as_ptr));
        let wrong_size: Result<Sample, _> = serde_json::from_str(r#"{"code":"x","keys":[],"pair":["a"]}"#);
        assert!(wrong_size.is_err());
    }

    /// LA GARDE : tout message de la porte s'écrit ET se relit, de n'importe quel JSON
    /// (`DeserializeOwned` : jamais d'un texte éternel seulement). Un type arrivé sans sa
    /// jumelle se répare par l'outil : `node core/tools/wire-derives.mjs --write`.
    #[test]
    fn every_door_message_crosses_both_ways() {
        fn crosses<T: serde::Serialize + serde::de::DeserializeOwned>() {}
        crosses::<crate::door::Intent>();
        crosses::<crate::door::Answer>();
        crosses::<crate::door::Reply>();
        crosses::<crate::door::Event>();
        let refused = crate::door::Reply::Refused { code: "no_session" };
        let json = serde_json::to_string(&refused).expect("écrit");
        let read: crate::door::Reply = serde_json::from_str(&json).expect("relu");
        assert_eq!(serde_json::to_string(&read).ok(), Some(json));
    }

    #[test]
    fn a_text_that_is_not_a_code_is_refused() {
        let long = "x".repeat(300);
        assert_eq!(fixed_text(&long), None);
        let refused: Result<Sample, _> = serde_json::from_str(&format!(r#"{{"code":"{long}","keys":[]}}"#));
        assert!(refused.is_err());
    }
}
