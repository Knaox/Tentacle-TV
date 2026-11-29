//! LA PAGE D'UNE PERSONNE — ses règles PURES, à l'identique de
//! `packages/shared/src/person/personProfile.ts` (la vie, la biographie) et
//! `filmography.ts` (les facettes, le décor) : ce que l'écran affiche sans rien
//! calculer. Le pli de la biographie est celui de `PersonBiography.tsx`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::playback::tracking::js_date_parse;

const DAY_MS: f64 = 86_400_000.0;
/// Repliée, la biographie montre ses premiers paragraphes tant qu'ils tiennent en autant de signes.
const FOLDED_CHARS: usize = 500;
/// Les rôles nommés, dans l'ordre où ils se rangent à égalité ; tout autre vaut `Other`.
const CREDIT_ROLES: [&str; 6] = ["Actor", "Director", "Writer", "Creator", "Producer", "Composer"];

/// Un jour du calendrier, sans heure ni fuseau.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryCalendarDate")]
pub struct CalendarDate {
    pub year: f64,
    pub month: f64,
    pub day: f64,
}

/// Naissance, décès, âge (au décès, sinon aujourd'hui), lieu de naissance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryPersonLife")]
pub struct PersonLife {
    pub born: Option<CalendarDate>,
    pub died: Option<CalendarDate>,
    pub age: Option<f64>,
    pub birth_place: Option<String>,
}

/// La vie et la biographie d'une personne, prêtes à afficher.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryPersonProfile")]
pub struct PersonProfile {
    pub life: PersonLife,
    /// La biographie, un paragraphe par entrée.
    pub biography: Vec<String>,
    /// Repliée : combien de paragraphes se montrent (le dernier coupé à cinq lignes).
    pub folded: f64,
    /// Y a-t-il plus à lire que la version repliée ?
    pub foldable: bool,
}

/// Un rôle et le nombre de titres où la personne le tient.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryPersonRoleCount")]
pub struct RoleCount {
    pub role: String,
    pub count: f64,
}

/// Ce que la filmographie contient : films, séries, rôles (du plus tenu au moins tenu).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryFilmographyFacets")]
pub struct FilmographyFacets {
    pub total: f64,
    pub movies: f64,
    pub series: f64,
    pub roles: Vec<RoleCount>,
}

/// Les facettes de la filmographie et le titre qui prête son décor à l'en-tête.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryPersonFacets")]
pub struct PersonFacets {
    pub facets: FilmographyFacets,
    /// Le titre le mieux noté qui a un décor ; `null` : aucun.
    pub backdrop_id: Option<String>,
}

/// Le jour civil (UTC) d'un nombre de jours depuis 1970 — l'algorithme de Hinnant.
fn civil_from_days(days: f64) -> CalendarDate {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    CalendarDate {
        year: year as f64,
        month: month as f64,
        day: day as f64,
    }
}

/// Le jour (UTC) d'une heure en millisecondes : « aujourd'hui » pour l'âge d'un vivant.
pub fn today_of(now_ms: f64) -> CalendarDate {
    civil_from_days((now_ms / DAY_MS).floor())
}

/// Une date de Jellyfin (`1904-01-18T00:00:00.0000000Z`) lue comme un JOUR : arrondie au
/// jour le plus proche (un fuseau de saisie ne la décale pas), rien avant 1800.
fn read_jellyfin_date(iso: Option<&Value>) -> Option<CalendarDate> {
    let text = iso?.as_str()?;
    if text.trim().is_empty() {
        return None;
    }
    let ms = js_date_parse(text);
    if !ms.is_finite() {
        return None;
    }
    let date = civil_from_days(((ms + DAY_MS / 2.0) / DAY_MS).floor());
    (date.year >= 1800.0).then_some(date)
}

fn age_between(from: CalendarDate, to: CalendarDate) -> f64 {
    let before_birthday = to.month < from.month || (to.month == from.month && to.day < from.day);
    to.year - from.year - if before_birthday { 1.0 } else { 0.0 }
}

/// `personLife` : la vie d'une personne d'après sa fiche Jellyfin.
pub fn person_life(details: &Value, today: CalendarDate) -> PersonLife {
    let born = read_jellyfin_date(details.get("PremiereDate"));
    let died = read_jellyfin_date(details.get("EndDate"));
    let age = born.map(|born| age_between(born, died.unwrap_or(today)));
    let birth_place = details
        .get("ProductionLocations")
        .and_then(Value::as_array)
        .and_then(|places| {
            places
                .iter()
                .filter_map(Value::as_str)
                .map(js_trim)
                .find(|place| !place.is_empty())
        })
        .map(str::to_owned);
    PersonLife {
        born,
        died,
        age: age.filter(|age| (0.0..130.0).contains(age)),
        birth_place,
    }
}

/// Le blanc de JavaScript (`\s`, `trim`) : celui d'Unicode, plus la marque d'ordre d'octets.
fn is_js_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// `biographyParagraphs` : une ligne vide sépare deux paragraphes, un retour seul vaut une espace.
pub fn biography_paragraphs(overview: Option<&str>) -> Vec<String> {
    let Some(overview) = overview else {
        return Vec::new();
    };
    let text = overview.replace("\r\n", "\n").replace('\r', "\n");
    let chars: Vec<char> = text.chars().collect();
    let (mut paragraphs, mut current) = (Vec::new(), String::new());
    let mut at = 0;
    while at < chars.len() {
        if !is_js_space(chars[at]) {
            current.push(chars[at]);
            at += 1;
            continue;
        }
        // Une plage de blancs : deux retours ou plus coupent, un seul devient une espace, aucun reste tel quel.
        let start = at;
        while at < chars.len() && is_js_space(chars[at]) {
            at += 1;
        }
        let run = &chars[start..at];
        match run.iter().filter(|c| **c == '\n').count() {
            0 => current.extend(run),
            1 => current.push(' '),
            _ => paragraphs.push(std::mem::take(&mut current)),
        }
    }
    paragraphs.push(current);
    paragraphs
        .iter()
        .map(|paragraph| js_trim(paragraph).to_owned())
        .filter(|paragraph| !paragraph.is_empty())
        .collect()
}

/// La longueur d'un texte comme la compte JavaScript (unités UTF-16).
fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// La vie et la biographie, avec son pli (`PersonBiography.tsx`).
pub fn person_profile(details: &Value, today: CalendarDate) -> PersonProfile {
    let biography = biography_paragraphs(details.get("Overview").and_then(Value::as_str));
    let mut folded = usize::from(!biography.is_empty());
    let mut length = biography.first().map_or(0, |first| js_length(first));
    while folded < biography.len() && length + js_length(&biography[folded]) <= FOLDED_CHARS {
        length += js_length(&biography[folded]);
        folded += 1;
    }
    let foldable = folded < biography.len() || biography.first().is_some_and(|first| js_length(first) > FOLDED_CHARS);
    PersonProfile {
        life: person_life(details, today),
        folded: folded as f64,
        foldable,
        biography,
    }
}

/// `normalizeCreditRole` : un invité est un interprète, un rôle inconnu vaut `Other`.
pub(super) fn normalize_credit_role(role: Option<&Value>) -> Option<&'static str> {
    let role = role?.as_str().filter(|role| !role.is_empty())?;
    if role == "GuestStar" {
        return Some("Actor");
    }
    Some(
        CREDIT_ROLES
            .iter()
            .copied()
            .find(|known| *known == role)
            .unwrap_or("Other"),
    )
}

fn role_rank(role: &str) -> usize {
    CREDIT_ROLES
        .iter()
        .position(|known| *known == role)
        .unwrap_or(CREDIT_ROLES.len())
}

/// `filmographyFacets` et `backdropSource` : ce que la filmographie contient, et son décor.
pub fn person_facets(entries: &[Value]) -> PersonFacets {
    let (mut movies, mut series) = (0.0, 0.0);
    let mut roles: Vec<RoleCount> = Vec::new();
    let mut best: Option<(&Value, f64)> = None;
    for entry in entries {
        let item = &entry["item"];
        match item.get("Type").and_then(Value::as_str) {
            Some("Movie") => movies += 1.0,
            Some("Series") => series += 1.0,
            _ => {}
        }
        if let Some(role) = normalize_credit_role(entry.get("role")) {
            match roles.iter_mut().find(|known| known.role == role) {
                Some(known) => known.count += 1.0,
                None => roles.push(RoleCount {
                    role: role.to_owned(),
                    count: 1.0,
                }),
            }
        }
        let has_backdrop = item
            .get("BackdropImageTags")
            .and_then(Value::as_array)
            .is_some_and(|tags| !tags.is_empty());
        let rating = item.get("CommunityRating").and_then(Value::as_f64).unwrap_or(0.0);
        if has_backdrop && best.is_none_or(|(_, top)| rating > top) {
            best = Some((item, rating));
        }
    }
    roles.sort_by(|a, b| {
        b.count
            .total_cmp(&a.count)
            .then(role_rank(&a.role).cmp(&role_rank(&b.role)))
    });
    PersonFacets {
        facets: FilmographyFacets {
            total: entries.len() as f64,
            movies,
            series,
            roles,
        },
        backdrop_id: best
            .and_then(|(item, _)| item.get("Id").and_then(Value::as_str))
            .map(str::to_owned),
    }
}
