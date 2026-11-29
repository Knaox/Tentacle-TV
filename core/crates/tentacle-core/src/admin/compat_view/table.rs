//! Le tableau de la compatibilité (`CompatFeatureTable.tsx`) : chaque fonctionnalité, par
//! zone, sur la version installée, sur VOTRE serveur (les sondes) et sur la dernière publiée.

use serde_json::Value;

use super::verdicts::features;
use super::{Group, Row, localized, s};

fn cell(feature: Option<&Value>) -> String {
    feature.and_then(|f| s(f, "state")).unwrap_or_else(|| "n/a".into())
}

pub(super) fn table(report: &Value, show_latest: bool, french: bool) -> Vec<Group> {
    let installed = report.get("installed").map(features).unwrap_or_default();
    let latest = if show_latest {
        report.get("latest").map(features).unwrap_or_default()
    } else {
        Vec::new()
    };
    // L'ordre : celui de l'installée, puis les nouveautés de la dernière.
    let mut ids: Vec<(String, Value)> = installed
        .iter()
        .filter_map(|f| Some((s(f, "id")?, f.clone())))
        .collect();
    for f in &latest {
        if let Some(id) = s(f, "id")
            && !ids.iter().any(|(known, _)| *known == id)
        {
            ids.push((id, f.clone()));
        }
    }
    let mut groups: Vec<Group> = Vec::new();
    for (id, feature) in ids {
        let here = installed.iter().find(|f| s(f, "id").as_deref() == Some(id.as_str()));
        let there = latest.iter().find(|f| s(f, "id").as_deref() == Some(id.as_str()));
        let note = here
            .or(there)
            .and_then(|f| f.get("note"))
            .filter(|n| !n.is_null())
            .map(|n| localized(n, french));
        let probe = match here.map(|f| f.get("probe").filter(|p| !p.is_null())) {
            None => "n/a".to_owned(),
            Some(None) => "none".to_owned(),
            Some(Some(p)) => s(p, "state").unwrap_or_else(|| "none".into()),
        };
        let row = Row {
            label: localized(&feature["label"], french),
            since: if here.is_none() { s(&feature, "since") } else { None },
            note,
            installed: cell(here),
            probe_missing: here
                .and_then(|f| f.pointer("/probe/missing"))
                .and_then(Value::as_array)
                .map(|m| m.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                .unwrap_or_default(),
            probe,
            latest: cell(there),
            id,
        };
        let area = s(&feature, "area").unwrap_or_default();
        match groups.iter_mut().find(|g| g.area == area) {
            Some(group) => group.rows.push(row),
            None => groups.push(Group { area, rows: vec![row] }),
        }
    }
    groups
}

/// À surveiller : incomplète ou en échec ici ou sur la dernière, ou absente de VOTRE serveur.
pub(super) fn worrying(row: &Row, show_latest: bool) -> bool {
    let bad = |c: &str| matches!(c, "partial" | "fail" | "unsupported");
    (row.installed != "n/a" && (bad(&row.installed) || row.probe == "missing")) || (show_latest && bad(&row.latest))
}
