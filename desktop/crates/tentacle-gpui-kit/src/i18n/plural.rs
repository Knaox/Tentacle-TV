//! Le pluriel d'i18next (`Intl.PluralRules`) pour nos deux langues : en
//! français, 0 et 1 (et tout ce qui est en dessous de 2) sont « one » ; en
//! anglais, 1 seulement.

use super::Lang;

pub fn plural_suffix(lang: Lang, count: f64) -> &'static str {
    let one = match lang {
        Lang::Fr => (0.0..2.0).contains(&count.abs()),
        Lang::En => count == 1.0,
    };
    if one { "one" } else { "other" }
}
