//! Les réglages que le catalogue du moteur ne connaît PAS : ceux de la « Mue » (thème, film, ruban,
//! carte, ouverture), les mises à jour du bureau et « Se déconnecter ». Même forme que les siens, donc
//! mêmes lignes et même recherche.
use tentacle_client::WideSettingEntry;
use tentacle_client::search_text::normalize_search;
use tentacle_gpui_kit::i18n;

use super::placement::{Section, text_ref};

/// `(identifiant, portée, libellé, phrase)`.
const EXTRAS: [(&str, Option<&str>, &str, &str); 10] = [
    (
        "colorTheme",
        Some("device"),
        "mueSettings:entries.colorTheme.label",
        "mueSettings:entries.colorTheme.description",
    ),
    (
        "filmColors",
        Some("device"),
        "mueSettings:entries.filmColors.label",
        "mueSettings:entries.filmColors.description",
    ),
    (
        "colorRibbon",
        Some("device"),
        "mueSettings:entries.colorRibbon.label",
        "mueSettings:entries.colorRibbon.description",
    ),
    (
        "bootIntro",
        Some("device"),
        "mueSettings:entries.bootIntro.label",
        "mueSettings:entries.bootIntro.description",
    ),
    (
        "bootSound",
        Some("device"),
        "mueSettings:entries.bootSound.label",
        "mueSettings:entries.bootSound.description",
    ),
    (
        "animations",
        Some("device"),
        "mueSettings:entries.animations.label",
        "mueSettings:entries.animations.description",
    ),
    (
        "cardOpen",
        Some("device"),
        "mueSettings:entries.cardOpen.label",
        "mueSettings:entries.cardOpen.description",
    ),
    (
        "appUpdateQuiet",
        Some("device"),
        "appUpdate:quietLabel",
        "appUpdate:quietDescription",
    ),
    (
        "appUpdateBeta",
        Some("device"),
        "about:updatesBetaLabel",
        "about:updatesBetaDescription",
    ),
    (
        "performanceMode",
        Some("device"),
        "mueSettings:entries.performanceMode.label",
        "mueSettings:entries.performanceMode.description",
    ),
    (
        "signOut",
        None,
        "mueSettings:entries.signOut.label",
        "mueSettings:entries.signOut.description",
    ),
];

pub fn entries() -> Vec<WideSettingEntry> {
    EXTRAS
        .iter()
        .map(|(id, scope, label, description)| WideSettingEntry {
            id: (*id).to_owned(),
            scope: scope.map(str::to_owned),
            label: text_ref(label),
            description: text_ref(description),
            keywords: Some(text_ref(&format!("mueSettings:entries.{id}.keywords"))),
            requires: None,
            capability: None,
            advanced: None,
        })
        .collect()
}

fn words(text: &str) -> Vec<String> {
    normalize_search(text).split_whitespace().map(str::to_owned).collect()
}

/// Le poids d'une ligne face aux mots tapés, à la règle du moteur (`search_wide_settings`) : chaque mot
/// se trouve en préfixe quelque part, le libellé pèse le plus ; 0 : pas trouvée. PUR.
fn weight(query: &str, fields: &[(String, u32)]) -> u32 {
    let fields: Vec<(Vec<String>, u32)> = fields.iter().map(|(text, weight)| (words(text), *weight)).collect();
    let mut total = 0;
    for word in words(query) {
        let found = fields
            .iter()
            .filter(|(texts, _)| texts.iter().any(|text| text.starts_with(&word)));
        match found.map(|(_, weight)| *weight).max() {
            Some(best) => total += best,
            None => return 0,
        }
    }
    total
}

/// Ce que la recherche trouve parmi MES lignes : l'identifiant et son poids.
pub fn search(query: &str, sections: &[Section]) -> Vec<(String, u32)> {
    let tr = |text: &tentacle_client::SettingsI18nRef| i18n::tr(&format!("{}:{}", text.ns, text.key));
    let mut hits = Vec::new();
    for section in sections {
        for panel in &section.panels {
            for entry in &panel.entries {
                if !EXTRAS.iter().any(|(id, ..)| *id == entry.id) {
                    continue;
                }
                let fields = [
                    (tr(&entry.label), 8),
                    (entry.keywords.as_ref().map(tr).unwrap_or_default(), 4),
                    (tr(&panel.title), 2),
                    (i18n::tr(&format!("settingsWeb:sections.{}.label", section.id)), 2),
                    (tr(&entry.description), 1),
                ];
                let score = weight(query, &fields);
                if score > 0 {
                    hits.push((entry.id.clone(), score));
                }
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_found_by_its_start_without_accents() {
        let fields = [("Éclat du thème".to_owned(), 8), ("couleur, palette".to_owned(), 4)];
        assert_eq!(weight("eclat", &fields), 8);
        assert_eq!(weight("THÈME pal", &fields), 12);
        assert_eq!(weight("thème bleu", &fields), 0);
        assert_eq!(weight("", &fields), 0);
    }
}
