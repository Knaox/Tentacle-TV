//! Le verdict d'une version (`CompatColumns.tsx`, `explainVerdict`) : ton, mot, explication,
//! manques, sondes de VOTRE serveur ; la situation de la dernière publiée.

use serde_json::Value;

use super::{GAPS_SHOWN, Gap, Installed, Latest, Verdict, localized, s, text};
use crate::admin::users_list::medium_date;
use crate::family::iso_date::js_date_parse;

pub(super) fn plural(base: &str, count: usize) -> String {
    if count == 1 {
        base.to_owned()
    } else {
        format!("{base}_other")
    }
}

/// `compareJellyfinVersions` : par composantes numériques ; une version illisible perd.
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |v: &str| -> Option<Vec<u64>> {
        let v = v.trim().trim_start_matches(['v', 'V']);
        v.split('.')
            .map(|p| p.parse().ok())
            .collect::<Option<Vec<u64>>>()
            .filter(|p| !p.is_empty())
    };
    match (parse(a), parse(b)) {
        (Some(x), Some(y)) => {
            let len = x.len().max(y.len());
            (0..len)
                .map(|i| x.get(i).unwrap_or(&0).cmp(y.get(i).unwrap_or(&0)))
                .find(|o| o.is_ne())
                .unwrap_or(std::cmp::Ordering::Equal)
        }
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

pub(super) fn features(view: &Value) -> Vec<Value> {
    view.get("features")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn is_gap(f: &Value) -> bool {
    matches!(
        f.get("state").and_then(Value::as_str),
        Some("partial" | "fail" | "unsupported")
    )
}

fn verdict(view: &Value, french: bool, locale: &str, tz: i32) -> Verdict {
    let status = s(view, "status").unwrap_or_else(|| "untested".into());
    let (tone, label) = match status.as_str() {
        "compatible" => ("success", "statusCompatible"),
        "partial" => ("warning", "statusPartial"),
        "presumed" => ("info", "statusPresumed"),
        "incompatible" => ("error", "statusIncompatible"),
        _ => ("neutral", "statusUntested"),
    };
    let gaps: Vec<Value> = features(view).into_iter().filter(is_gap).collect();
    let basis = view.get("basis").filter(|b| !b.is_null());
    let explain = if s(view, "reason").as_deref() == Some("below-minimum") {
        text("explainBelowMinimum", &[])
    } else {
        match status.as_str() {
            "compatible" => match basis.and_then(|b| s(b, "ranAt")).and_then(|d| js_date_parse(&d)) {
                Some(at) => text("explainCompatible", &[("date", medium_date(at, locale, tz))]),
                None => text("explainCompatibleNoDate", &[]),
            },
            "partial" => text(
                &plural("explainPartial", gaps.len()),
                &[("count", gaps.len().to_string())],
            ),
            "incompatible" => text("explainIncompatible", &[]),
            "presumed" => {
                let partial = basis.and_then(|b| s(b, "verdict")).as_deref() == Some("partial");
                let basis_status = if partial { "basisPartial" } else { "basisOk" };
                text(
                    "explainPresumed",
                    &[
                        ("basis", basis.and_then(|b| s(b, "version")).unwrap_or_default()),
                        ("basisStatus", format!("@{basis_status}")),
                    ],
                )
            }
            _ => match basis.and_then(|b| s(b, "version")) {
                Some(version) => text("explainUntestedSibling", &[("basis", version)]),
                None => text("explainUntested", &[]),
            },
        }
    };
    let more = gaps.len().saturating_sub(GAPS_SHOWN);
    Verdict {
        version: s(view, "version").unwrap_or_default(),
        tone: tone.into(),
        label_key: label.into(),
        explain,
        gaps: gaps
            .iter()
            .take(GAPS_SHOWN)
            .map(|g| Gap {
                label: localized(&g["label"], french),
                note: g.get("note").filter(|n| !n.is_null()).map(|n| localized(n, french)),
            })
            .collect(),
        gaps_more: (more > 0).then(|| text(&plural("gapsMore", more), &[("count", more.to_string())])),
        tentacle_too_old: (view.get("tentacleTooOld") == Some(&Value::Bool(true)))
            .then(|| s(view, "minTentacle"))
            .flatten(),
    }
}

pub(super) fn installed_column(report: &Value, french: bool, locale: &str, tz: i32) -> Installed {
    let Some(view) = report.get("installed").filter(|v| !v.is_null()) else {
        let key = match s(report, "installedError").as_deref() {
            Some("not-configured") => "installedNotConfigured",
            Some("rejected") => "installedRejected",
            Some("invalid") => "installedInvalid",
            _ => "installedUnreachable",
        };
        return Installed {
            verdict: None,
            failure_key: Some(key.into()),
            probes_unavailable: false,
            probes: None,
            probes_warn: false,
            probes_missing: None,
        };
    };
    let unavailable = s(view, "probes").as_deref() == Some("unavailable");
    let probed: Vec<Value> = features(view)
        .into_iter()
        .filter(|f| f.get("probe").is_some_and(|p| !p.is_null()))
        .collect();
    let missing: Vec<String> = probed
        .iter()
        .filter(|f| f.pointer("/probe/state").and_then(Value::as_str) == Some("missing"))
        .map(|f| localized(&f["label"], french))
        .collect();
    let checked = probed.len();
    let probes = (!unavailable && checked > 0).then(|| {
        let present = (checked - missing.len()).to_string();
        text(
            &plural("probesSummary", checked),
            &[
                ("count", checked.to_string()),
                ("present", present),
                ("checked", checked.to_string()),
            ],
        )
    });
    Installed {
        verdict: Some(verdict(view, french, locale, tz)),
        failure_key: None,
        probes_unavailable: unavailable,
        probes_warn: !missing.is_empty(),
        probes_missing: (!unavailable && !missing.is_empty()).then(|| missing.join(", ")),
        probes,
    }
}

pub(super) fn latest_column(report: &Value, french: bool, locale: &str, tz: i32) -> Latest {
    let Some(view) = report.get("latest").filter(|v| !v.is_null()) else {
        let rate = s(report, "latestError").as_deref() == Some("rate-limited");
        return Latest {
            verdict: None,
            unknown_key: Some(if rate { "latestRateLimited" } else { "latestUnknown" }.into()),
            situation: "unknown".into(),
            published: None,
            url: None,
        };
    };
    let situation = match report.get("installed").and_then(|i| s(i, "version")) {
        None => "unknown",
        Some(_) if view.get("newer") == Some(&Value::Bool(true)) => "update",
        Some(installed) if compare_versions(&installed, &s(view, "version").unwrap_or_default()).is_gt() => "ahead",
        Some(_) => "current",
    };
    Latest {
        verdict: Some(verdict(view, french, locale, tz)),
        unknown_key: None,
        situation: situation.into(),
        published: s(view, "publishedAt")
            .and_then(|d| js_date_parse(&d))
            .map(|at| medium_date(at, locale, tz)),
        url: s(view, "url"),
    }
}
