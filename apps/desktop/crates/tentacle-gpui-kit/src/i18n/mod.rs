//! Les TEXTES de l'interface — UNE source : les locales TypeScript de
//! `packages/shared/src/i18n/locales/{fr,en}/`, aplaties par `ui/tools/gen-i18n.mjs` en
//! `apps/desktop/crates/tentacle-gpui-kit/src/i18n/generated/{fr,en}.json` (une clé `espace:chemin.de.la.clé`
//! par ligne), que ce module EMBARQUE tel quel. Jamais une chaîne en dur : `t!("espace:clé")`,
//! `t!("espace:clé", count = n, name = nom)`. Les clés ne se renomment jamais.
//!
//! Repris de `tentacle-shell::i18n` (sans Dioxus) : même recherche, même pluriel, même repli.

mod catalog;
mod number;
mod pair_label;
mod plural;

use std::sync::atomic::{AtomicU8, Ordering};

pub use catalog::{keys_with_prefix, lookup};
pub use number::number;
pub use pair_label::pair_entry_key;
pub use plural::plural_suffix;

/// Les langues de l'interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    #[default]
    Fr,
    En,
}

impl Lang {
    /// D'après une étiquette BCP 47 (« fr-FR », « en-US ») : le français pour
    /// « fr… », l'anglais sinon — la règle de `detectLanguage` (shared).
    pub fn from_tag(tag: &str) -> Self {
        if tag.trim().to_ascii_lowercase().starts_with("fr") {
            Self::Fr
        } else {
            Self::En
        }
    }

    /// L'étiquette courte (`Accept-Language`, `<html lang>`).
    pub fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
    }

    fn fallback(self) -> Self {
        match self {
            Self::Fr => Self::En,
            Self::En => Self::Fr,
        }
    }
}

static LANG: AtomicU8 = AtomicU8::new(0);

/// La langue courante de l'interface.
pub fn current_lang() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::Fr
    }
}

/// Change la langue de toute l'interface, en direct : toutes les fenêtres se redessinent.
pub fn set_lang(lang: Lang, cx: &mut gpui::App) {
    LANG.store(u8::from(lang == Lang::En), Ordering::Relaxed);
    cx.refresh_windows();
}

/// Le texte d'une clé dans une langue — repli sur l'autre langue, puis la clé.
pub fn translate(lang: Lang, key: &str) -> String {
    translate_with(lang, key, &[])
}

/// Le texte d'une clé, ses `{{nom}}` remplacés ; `count` choisit le pluriel.
pub fn translate_with(lang: Lang, key: &str, params: &[(&str, String)]) -> String {
    let full = if key.contains(':') {
        key.to_owned()
    } else {
        format!("common:{key}")
    };
    let count = params
        .iter()
        .find(|(name, _)| *name == "count")
        .and_then(|(_, value)| value.parse::<f64>().ok());
    let text = [lang, lang.fallback()]
        .into_iter()
        .find_map(|candidate| {
            let plural = count.map(|count| format!("{full}_{}", plural_suffix(candidate, count)));
            // i18next : la forme du nombre (`_one`, `_other`), sinon la clé NUE — qui EST la forme
            // `one` de nos locales (`playingCount` / `playingCount_other`) —, et `_other` en dernier.
            plural
                .as_deref()
                .and_then(|plural| lookup(candidate, plural))
                .or_else(|| lookup(candidate, &full))
                .or_else(|| count.and_then(|_| lookup(candidate, &format!("{full}_other"))))
        })
        .unwrap_or(key);
    interpolate(text, params)
}

/// `{{nom}}` (ou `{{ nom }}`) → sa valeur ; un nom inconnu reste tel quel.
fn interpolate(text: &str, params: &[(&str, String)]) -> String {
    if params.is_empty() || !text.contains("{{") {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let name = after[..end].trim();
        match params.iter().find(|(candidate, _)| *candidate == name) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[start..start + 4 + end]),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Le texte dans la langue COURANTE.
pub fn tr(key: &str) -> String {
    translate(current_lang(), key)
}

/// Comme `tr`, avec des valeurs à poser (`count` : le pluriel).
pub fn tr_with(key: &str, params: &[(&str, String)]) -> String {
    translate_with(current_lang(), key, params)
}

/// `t!("espace:clé")`, `t!("espace:clé", count = n, name = nom)`.
#[macro_export]
macro_rules! t {
    ($key:expr $(,)?) => {
        $crate::i18n::tr($key)
    };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::tr_with($key, &[$((stringify!($name), ($value).to_string())),+])
    };
}
