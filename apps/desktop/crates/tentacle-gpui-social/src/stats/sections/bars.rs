//! LES RÉPARTITIONS, un panneau chacune : films, séries et animés ; les décennies ; les écrans ; l'origine
//! des titres ; les langues entendues. Ce qui n'est pas nommé (« autres », « inconnue ») est en neutre.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_gpui_kit::t;

use super::super::look::{Line, bars, small, titled_pan};
use super::super::words::{day, duration, percent};

const LABEL: f32 = 104.0;
/// Sous 1 %, « autres » ou « inconnue » ne valent pas une ligne.
const REMAINDER_MIN: f64 = 0.01;

fn seconds(value: &Value) -> f64 {
    value.as_f64().unwrap_or(0.0)
}

fn line(label: String, fill: f64, value: String) -> Line {
    Line {
        label,
        fill: fill as f32,
        value,
        muted: false,
    }
}

/// Des temps, chacun face au plus grand, avec sa part du tout.
fn by_time(entries: Vec<(String, f64)>) -> Option<AnyElement> {
    let most = entries.iter().map(|(_, s)| *s).fold(0.0_f64, f64::max);
    let total: f64 = entries.iter().map(|(_, s)| s).sum();
    if most <= 0.0 {
        return None;
    }
    let lines = entries
        .into_iter()
        .filter(|(_, s)| *s > 0.0)
        .map(|(label, s)| line(label, s / most, percent(s / total)));
    Some(bars(lines.collect(), LABEL).into_any_element())
}

/// Des parts nommées par le serveur, puis le reste en neutre.
fn by_share(list: &Value, rest: [(String, f64); 2]) -> Option<AnyElement> {
    let named: Vec<(String, f64)> = list
        .as_array()?
        .iter()
        .map(|entry| {
            (
                entry["label"].as_str().unwrap_or_default().to_owned(),
                seconds(&entry["share"]),
            )
        })
        .collect();
    if named.is_empty() {
        return None;
    }
    let rest: Vec<(String, f64)> = rest.into_iter().filter(|(_, share)| *share >= REMAINDER_MIN).collect();
    let most = named
        .iter()
        .chain(&rest)
        .map(|(_, share)| *share)
        .fold(0.001_f64, f64::max);
    let mut lines: Vec<Line> = named
        .into_iter()
        .map(|(label, share)| line(label, share / most, percent(share)))
        .collect();
    lines.extend(rest.into_iter().map(|(label, share)| Line {
        muted: true,
        ..line(label, share / most, percent(share))
    }));
    Some(bars(lines, LABEL).into_any_element())
}

/// « Films, séries, animés ».
fn split(raw: &Value) -> Option<Div> {
    let split = &raw["split"];
    let entries = [
        ("movies", "movieSeconds"),
        ("series", "seriesSeconds"),
        ("anime", "animeSeconds"),
    ]
    .into_iter()
    .map(|(name, key)| (t!(&format!("stats:split_{name}")), seconds(&split[key])));
    by_time(entries.collect()).map(|content| titled_pan(t!("stats:splitTitle"), content))
}

fn decades(raw: &Value) -> Option<Div> {
    let entries = raw["decades"].as_array()?.iter().map(|entry| {
        let decade = entry["decade"].as_i64().unwrap_or(0);
        (t!("stats:decadeLabel", decade = decade), seconds(&entry["seconds"]))
    });
    by_time(entries.collect()).map(|content| titled_pan(t!("stats:decadesTitle"), content))
}

/// « Vos écrans » : le temps MESURÉ par application.
fn screens(raw: &Value) -> Option<Div> {
    let entries = raw["devices"].as_array()?.iter().map(|entry| {
        let device = entry["device"].as_str().unwrap_or("other");
        let label = match (device, entry["client"].as_str()) {
            ("other", Some(client)) => client.to_owned(),
            _ => t!(&format!("stats:device_{device}")),
        };
        (label, seconds(&entry["seconds"]))
    });
    by_time(entries.collect()).map(|content| {
        let note = small(t!("stats:devicesHint")).mt(px(8.0));
        titled_pan(t!("stats:devicesTitle"), div().child(content).child(note))
    })
}

fn origins(raw: &Value) -> Option<Div> {
    let origins = &raw["origins"];
    let rest = [
        (t!("stats:originsOther"), seconds(&origins["otherShare"])),
        (t!("stats:originsUnknown"), seconds(&origins["unknownShare"])),
    ];
    by_share(&origins["countries"], rest).map(|content| {
        let note = small(t!("stats:originsHint")).mt(px(8.0));
        titled_pan(t!("stats:originsTitle"), div().child(content).child(note))
    })
}

fn languages(raw: &Value) -> Option<Div> {
    let listening = &raw["listening"];
    let rest = [
        (t!("stats:listeningOther"), seconds(&listening["otherShare"])),
        (String::new(), 0.0),
    ];
    let content = by_share(&listening["languages"], rest)?;
    let since = listening["since"].as_str().unwrap_or_default();
    let base = t!(
        "stats:listeningBase",
        date = day(since.get(..10).unwrap_or(since), true),
        duration = duration(seconds(&listening["knownSeconds"]))
    );
    Some(titled_pan(
        t!("stats:listeningLanguages"),
        div().child(content).child(small(base).mt(px(8.0))),
    ))
}

/// Les panneaux qui ont quelque chose à dire, dans l'ordre de la page.
pub fn panels(raw: &Value) -> Vec<Div> {
    [split(raw), screens(raw), decades(raw), origins(raw), languages(raw)]
        .into_iter()
        .flatten()
        .collect()
}
