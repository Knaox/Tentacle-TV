//! LA LICENCE d'un titre — portage à l'identique de `useMediaLicense` (`apps/web/src/hooks`) : d'abord
//! la table des films ouverts connus (titre et année), sinon une licence Creative Commons nommée par une
//! ÉTIQUETTE de Jellyfin, l'attribution tirée alors de ses métadonnées (réalisation, production,
//! scénario, musique ; studio ; lien externe qui n'est ni IMDb ni TMDB). Aucune : rien (le panneau
//! « Licence » de la fiche ne paraît pas).
mod data;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use data::{CC_LICENSES, KNOWN, License};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "MediaLicenseInfo")]
pub struct LicenseInfo {
    /// L'identifiant SPDX (`CC-BY-4.0`).
    pub r#type: String,
    pub full_name: String,
    /// Le texte de la licence.
    pub url: String,
    pub badge_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "MediaLicenseCreator")]
pub struct LicenseCreator {
    pub name: String,
    /// `Director`, `Producer`, `Executive Producer`, `Concept Art`, `Writer`, `Composer`…
    pub role: String,
    pub url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "MediaLicenseAttribution")]
pub struct LicenseAttribution {
    pub copyright_notice: String,
    pub creators: Vec<LicenseCreator>,
    /// Le lien de la source officielle ; vide : aucune.
    pub source_url: String,
    pub source_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "MediaResolvedLicense")]
pub struct ResolvedLicense {
    pub license: LicenseInfo,
    pub attribution: LicenseAttribution,
    pub modifications: Option<String>,
}

/// Les rôles de l'équipe repris dans une attribution construite (`ATTRIBUTION_CREW_TYPES`).
const CREW: [&str; 4] = ["Director", "Producer", "Writer", "Composer"];

fn info(license: &License) -> LicenseInfo {
    LicenseInfo {
        r#type: license.kind.to_owned(),
        full_name: license.full_name.to_owned(),
        url: license.url.to_owned(),
        badge_url: Some(license.badge.to_owned()),
    }
}

fn text<'a>(item: &'a Value, pointer: &str) -> Option<&'a str> {
    item.pointer(pointer).and_then(Value::as_str)
}

fn known(item: &Value) -> Option<ResolvedLicense> {
    let name = text(item, "/Name")?.to_lowercase();
    let year = item.get("ProductionYear").and_then(Value::as_i64);
    let entry = KNOWN
        .iter()
        .find(|entry| entry.title.to_lowercase() == name && year == Some(entry.year))?;
    let creators = entry
        .creators
        .iter()
        .map(|(name, role)| LicenseCreator {
            name: (*name).to_owned(),
            role: (*role).to_owned(),
            url: None,
        })
        .collect();
    Some(ResolvedLicense {
        license: info(&CC_LICENSES[0]),
        attribution: LicenseAttribution {
            copyright_notice: entry.notice.to_owned(),
            creators,
            source_url: entry.source_url.to_owned(),
            source_name: entry.source_name.to_owned(),
        },
        modifications: None,
    })
}

/// `detectLicenseFromTags` : la première étiquette qui nomme (ou contient) une licence connue.
fn from_tags(item: &Value) -> Option<LicenseInfo> {
    let tags = item.get("Tags")?.as_array()?;
    tags.iter().filter_map(Value::as_str).find_map(|tag| {
        let upper = tag.trim().to_uppercase();
        CC_LICENSES
            .iter()
            .find(|license| upper.contains(&license.kind.to_uppercase()))
            .map(info)
    })
}

pub fn resolve_license(item: &Value) -> Option<ResolvedLicense> {
    if let Some(resolved) = known(item) {
        return Some(resolved);
    }
    let license = from_tags(item)?;
    let creators: Vec<LicenseCreator> = item
        .get("People")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|person| text(person, "/Type").is_some_and(|kind| CREW.contains(&kind)))
        .map(|person| LicenseCreator {
            name: text(person, "/Name").unwrap_or_default().to_owned(),
            role: text(person, "/Type").unwrap_or_default().to_owned(),
            url: None,
        })
        .collect();
    let studio = text(item, "/Studios/0/Name");
    let source = item.get("ExternalUrls").and_then(Value::as_array).and_then(|links| {
        links.iter().find(|link| {
            text(link, "/Url").is_some_and(|url| !url.contains("imdb.com") && !url.contains("themoviedb.org"))
        })
    });
    let source_url = source
        .and_then(|link| text(link, "/Url"))
        .unwrap_or_default()
        .to_owned();
    let source_name = source
        .and_then(|link| text(link, "/Name"))
        .or(studio)
        .unwrap_or_default()
        .to_owned();
    let holder = studio
        .or_else(|| creators.first().map(|creator| creator.name.as_str()))
        .or_else(|| text(item, "/Name"))
        .unwrap_or_default();
    Some(ResolvedLicense {
        license,
        attribution: LicenseAttribution {
            copyright_notice: format!("\u{a9} {holder}"),
            creators,
            source_url,
            source_name,
        },
        modifications: None,
    })
}
