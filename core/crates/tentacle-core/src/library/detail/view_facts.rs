//! LES FAITS du bloc « Informations » de la fiche (`DetailFacts.tsx`, `utils/mediaFacts.ts`
//! `releaseLabel`, `streamLanguages`) que la fiche ne tire pas d'un champ nu : la sortie écrite
//! (« 10 janvier 1927 », « January 10, 1927 » ; une série : « 2008 – 2013 », « 2019 – »), et les
//! langues des pistes audio et des sous-titres, nommées dans la langue de l'interface (la table de
//! `Intl.DisplayNames` du moteur), dans l'ordre du fichier, sans doublon.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::{MediaItem, MediaStream};
use crate::library::cards::quality::default_media_streams;
use crate::offline::rules::local_playback::language_display_name;
use crate::playback::tracks::normalize_language_code;

use super::view_tech::{FicheTech, fiche_tech};

const FR_MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];
const EN_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheFacts")]
pub struct FicheFacts {
    /// « 10 janvier 1927 » ; une série, ses années ; rien sans date ni année.
    pub released: Option<String>,
    /// « Anglais, Français » : les langues des pistes audio.
    pub audio: Vec<String>,
    /// Celles des sous-titres.
    pub subtitles: Vec<String>,
    /// « Infos techniques » (`TechInfo`) ; `None` : le bouton ne paraît pas.
    #[serde(default)]
    pub tech: Option<FicheTech>,
}

/// `readJellyfinDate` : la date du CALENDRIER d'une date de Jellyfin (« 1927-01-10T00:00:00Z »),
/// sans décalage horaire — `(année, mois, jour)`.
fn calendar_date(text: &str) -> Option<(i32, usize, u32)> {
    let date = text.get(..10)?;
    let mut parts = date.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: usize = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    ((1..=12).contains(&month) && (1..=31).contains(&day)).then_some((year, month, day))
}

/// `formatCalendarDate(date, locale)` : `{ day: "numeric", month: "long", year: "numeric" }`.
fn long_date((year, month, day): (i32, usize, u32), locale: &str) -> String {
    if locale.to_ascii_lowercase().starts_with("fr") {
        format!("{day} {} {year}", FR_MONTHS[month - 1])
    } else {
        format!("{} {day}, {year}", EN_MONTHS[month - 1])
    }
}

/// `releaseLabel(item, locale)`.
pub fn release_label(item: &MediaItem, locale: &str) -> Option<String> {
    let year = item.production_year.filter(|year| *year > 0);
    if item.r#type == "Series" {
        let start = year?;
        let end = item.end_date.as_deref().and_then(calendar_date).map(|date| date.0);
        return Some(match (item.status.as_deref(), end) {
            (Some("Ended"), Some(end)) if end != start => format!("{start} – {end}"),
            (Some("Continuing"), _) => format!("{start} –"),
            _ => start.to_string(),
        });
    }
    match item.premiere_date.as_deref().and_then(calendar_date) {
        Some(date) => Some(long_date(date, locale)),
        None => year.map(|year| year.to_string()),
    }
}

/// `streamLanguages(streams, kind, locale)` : les langues distinctes d'un genre de piste, nommées.
pub fn stream_language_names(streams: &[MediaStream], kind: &str, locale: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for stream in streams.iter().filter(|stream| stream.r#type.as_deref() == Some(kind)) {
        let Some(code) = normalize_language_code(stream.language.as_deref()) else {
            continue;
        };
        let name = language_display_name(Some(&code), locale).map_or_else(|| code.to_uppercase(), str::to_owned);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

pub fn fiche_facts(item: &MediaItem, locale: &str) -> FicheFacts {
    let streams = default_media_streams(item).unwrap_or(&[]);
    FicheFacts {
        released: release_label(item, locale),
        audio: stream_language_names(streams, "Audio", locale),
        subtitles: stream_language_names(streams, "Subtitle", locale),
        tech: fiche_tech(streams),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("un titre")
    }

    #[test]
    fn la_sortie_d_un_film_s_ecrit_en_toutes_lettres_sans_decalage() {
        let film = item(
            json!({ "Id": "i", "Name": "n", "Type": "Movie", "PremiereDate": "1927-01-10T00:00:00.0000000Z", "ProductionYear": 1927 }),
        );
        assert_eq!(release_label(&film, "fr").as_deref(), Some("10 janvier 1927"));
        assert_eq!(release_label(&film, "en").as_deref(), Some("January 10, 1927"));
        let only_year = item(json!({ "Id": "i", "Name": "n", "Type": "Movie", "ProductionYear": 1957 }));
        assert_eq!(release_label(&only_year, "fr").as_deref(), Some("1957"));
        assert_eq!(
            release_label(&item(json!({ "Id": "i", "Name": "n", "Type": "Movie" })), "fr"),
            None
        );
    }

    #[test]
    fn une_serie_dit_ses_annees() {
        let ended = item(
            json!({ "Id": "i", "Name": "n", "Type": "Series", "ProductionYear": 2008, "EndDate": "2013-09-29T00:00:00Z", "Status": "Ended" }),
        );
        assert_eq!(release_label(&ended, "fr").as_deref(), Some("2008 – 2013"));
        let running =
            item(json!({ "Id": "i", "Name": "n", "Type": "Series", "ProductionYear": 2019, "Status": "Continuing" }));
        assert_eq!(release_label(&running, "fr").as_deref(), Some("2019 –"));
    }

    #[test]
    fn les_langues_sont_nommees_dans_l_ordre_du_fichier_sans_doublon() {
        let film = item(
            json!({ "Id": "i", "Name": "n", "Type": "Movie", "MediaSources": [{ "MediaStreams": [
            { "Type": "Video" },
            { "Type": "Audio", "Language": "eng" },
            { "Type": "Audio", "Language": "fre" },
            { "Type": "Audio", "Language": "en" },
            { "Type": "Subtitle", "Language": "fre" },
            { "Type": "Subtitle", "Language": "und" },
        ] }] }),
        );
        let facts = fiche_facts(&film, "fr");
        assert_eq!(facts.audio, vec!["Anglais", "Français"]);
        assert_eq!(facts.subtitles, vec!["Français"]);
        assert_eq!(fiche_facts(&film, "en").audio, vec!["English", "French"]);
    }
}
