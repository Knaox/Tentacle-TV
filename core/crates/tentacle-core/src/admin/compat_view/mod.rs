//! ADMIN › JELLYFIN › COMPATIBILITÉ (`JellyfinCompatSection.tsx`, `CompatColumns.tsx`,
//! `CompatFeatureTable.tsx`, `compatPresentation.ts`) : le rapport du serveur
//! (`GET /api/admin/jellyfin/compat`, `POST …/compat/refresh` pour « Revérifier ») mis en
//! mots — le verdict de la version installée et de la dernière publiée (ton, mot,
//! explication, manques, sondes), le tableau des fonctionnalités par zone (« À surveiller »
//! d'abord) et la ligne du référentiel. Les clés de l'espace `adminJellyfin` sont choisies
//! ICI, pluriel compris.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::call::{CallMethod, admin_call};
use super::users_list::medium_date;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::iso_date::js_date_parse;

mod table;
#[cfg(test)]
mod tests;
mod verdicts;

use table::{table, worrying};
pub use verdicts::compare_versions;
use verdicts::{installed_column, latest_column};

const GAPS_SHOWN: usize = 3;

/// Une phrase : une clé et ce qu'elle cite. Une valeur qui commence par `@` est elle-même une
/// clé de l'espace (`@basisOk`, `@manifestSourceRemote`) : l'écran la traduit avant de la citer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminCompatText")]
pub struct Text {
    pub key: String,
    pub values: Vec<(String, String)>,
}

pub(super) fn text(key: &str, values: &[(&str, String)]) -> Text {
    Text {
        key: key.into(),
        values: values.iter().map(|(k, v)| ((*k).into(), v.clone())).collect(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCompatGap")]
pub struct Gap {
    pub label: String,
    pub note: Option<String>,
}

/// Le verdict d'une version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCompatVerdict")]
pub struct Verdict {
    pub version: String,
    /// `success`, `warning`, `info`, `neutral`, `error`.
    pub tone: String,
    pub label_key: String,
    pub explain: Text,
    pub gaps: Vec<Gap>,
    pub gaps_more: Option<Text>,
    /// « mettez d'abord Tentacle à jour » : la version de Tentacle exigée.
    pub tentacle_too_old: Option<String>,
}

/// La colonne « Installée ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCompatInstalled")]
pub struct Installed {
    /// `null` : Jellyfin n'a pas répondu (`failure` dit pourquoi).
    pub verdict: Option<Verdict>,
    pub failure_key: Option<String>,
    pub probes_unavailable: bool,
    /// « Sur votre serveur : 4 capacités sur 4 confirmées. » ; `warn` quand il en manque.
    pub probes: Option<Text>,
    pub probes_warn: bool,
    pub probes_missing: Option<String>,
}

/// La colonne « Dernière publiée ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCompatLatest")]
pub struct Latest {
    /// `null` : GitHub n'a pas répondu (`unknown_key`).
    pub verdict: Option<Verdict>,
    pub unknown_key: Option<String>,
    /// `update`, `current`, `ahead`, `unknown`.
    pub situation: String,
    pub published: Option<String>,
    pub url: Option<String>,
}

/// Une cellule du tableau : clé du mot et ton (`ok`, `partial`, `fail`, `unsupported`, `untested`, `n/a`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCompatRow")]
pub struct Row {
    pub id: String,
    pub label: String,
    pub since: Option<String>,
    pub note: Option<String>,
    pub installed: String,
    /// `present`, `missing`, `none` (rien à sonder), `n/a`.
    pub probe: String,
    pub probe_missing: Vec<String>,
    pub latest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCompatGroup")]
pub struct Group {
    pub area: String,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCompatView")]
pub struct CompatView {
    pub installed: Installed,
    pub latest: Latest,
    pub show_latest: bool,
    pub head_installed: Text,
    pub head_latest: Text,
    pub flagged: Vec<Group>,
    pub groups: Vec<Group>,
    /// « Voir les 29 fonctionnalités ».
    pub show_all: Text,
    pub footer: Text,
    pub footer_remote_error: bool,
}

pub(super) fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
}

pub(super) fn localized(v: &Value, french: bool) -> String {
    let lang = if french { "fr" } else { "en" };
    v.get(lang).and_then(Value::as_str).unwrap_or("").to_owned()
}

/// La vue, d'après le rapport. Règle PURE.
pub fn compat_view(report: &Value, locale: &str, tz: i32) -> CompatView {
    let french = locale.to_ascii_lowercase().starts_with("fr");
    let show_latest = report.pointer("/latest/newer") == Some(&Value::Bool(true));
    let mut groups = table(report, show_latest, french);
    let areas = report.pointer("/manifest/areas");
    for group in &mut groups {
        if let Some(name) = areas.and_then(|a| a.get(&group.area)) {
            group.area = localized(name, french);
        }
    }
    let flagged: Vec<Group> = groups
        .iter()
        .map(|g| Group {
            area: g.area.clone(),
            rows: g.rows.iter().filter(|r| worrying(r, show_latest)).cloned().collect(),
        })
        .filter(|g| !g.rows.is_empty())
        .collect();
    let total: usize = groups.iter().map(|g| g.rows.len()).sum();
    let head = |side: &str, fallback: &str| match report.get(side).and_then(|v| s(v, "version")) {
        Some(version) => text("compatVersion", &[("version", version)]),
        None => text(fallback, &[]),
    };
    let manifest = report.get("manifest").filter(|m| !m.is_null());
    let source = if manifest.and_then(|m| s(m, "source")).as_deref() == Some("remote") {
        "manifestSourceRemote"
    } else {
        "manifestSourceEmbedded"
    };
    let tested = manifest
        .and_then(|m| m.get("testedVersions"))
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let revision = manifest
        .and_then(|m| m.get("revision"))
        .map(|r| r.to_string())
        .unwrap_or_default();
    let footer = match manifest
        .and_then(|m| s(m, "generatedAt"))
        .and_then(|d| js_date_parse(&d))
    {
        _ if manifest.is_none() || tested == 0 => text("manifestEmpty", &[]),
        Some(at) => text(
            "manifestLine",
            &[
                ("revision", revision),
                ("date", medium_date(at, locale, tz)),
                ("source", format!("@{source}")),
            ],
        ),
        None => text(
            "manifestLineNoDate",
            &[("revision", revision), ("source", format!("@{source}"))],
        ),
    };
    CompatView {
        installed: installed_column(report, french, locale, tz),
        latest: latest_column(report, french, locale, tz),
        show_latest,
        head_installed: head("installed", "compatInstalled"),
        head_latest: head("latest", "compatLatest"),
        flagged,
        groups,
        show_all: text(
            if total == 1 {
                "featuresShowAll_one"
            } else {
                "featuresShowAll_other"
            },
            &[("count", total.to_string())],
        ),
        footer,
        footer_remote_error: manifest.and_then(|m| s(m, "remoteError")).is_some(),
    }
}

/// `admin.compatView` — `refresh` : « Revérifier » (le serveur relit le référentiel et GitHub).
pub async fn read_compat_view(
    context: &CoreContext,
    refresh: bool,
    locale: &str,
    tz: i32,
) -> Result<CompatView, Refusal> {
    let report = if refresh {
        admin_call(context, CallMethod::Post, "/api/admin/jellyfin/compat/refresh", None).await?
    } else {
        admin_call(context, CallMethod::Get, "/api/admin/jellyfin/compat", None).await?
    };
    Ok(compat_view(&report, locale, tz))
}
