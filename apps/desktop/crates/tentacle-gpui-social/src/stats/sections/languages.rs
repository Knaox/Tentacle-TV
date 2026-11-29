//! « Origine des titres » et « VF ou VO ? » (`StatsLanguages.tsx`). L'origine : le pays de
//! production (fiche TMDB) pondéré par le temps, les autres pays et l'origine inconnue en neutre à
//! la fin (le tout fait 100 %). L'écoute : d'après la piste audio LUE depuis `since` — la version
//! qui domine et la part de chacune (VF = doublage dans la langue de l'interface), puis les langues
//! entendues et la base de chaque chiffre ; tant que l'échantillon est mince, depuis quand on mesure.
//! Écarts : sans le sous-titre des cartes (comme les autres sections), ni l'icône du casque.
use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_gpui_kit::{t, theme};

use super::distributions::{bars_from, percent};
use super::records::{day, duration};

/// Sous 1 %, « autres » ou « inconnue » ne valent pas une ligne.
const REMAINDER_MIN: f64 = 0.01;
/// L'ordre des versions (`LISTENING_VERSIONS`).
const VERSIONS: [&str; 3] = ["local", "original", "otherDubs"];

type Bar = (String, f32, String, Option<String>);

fn share_bars(list: &Value) -> Vec<Bar> {
    list.as_array()
        .into_iter()
        .flatten()
        .map(|entry| {
            let share = entry["share"].as_f64().unwrap_or(0.0);
            (
                entry["label"].as_str().unwrap_or_default().to_owned(),
                share as f32,
                percent(share),
                Some(duration(entry["seconds"].as_f64().unwrap_or(0.0))),
            )
        })
        .collect()
}

fn remainder(label: String, share: f64, base: f64) -> Option<Bar> {
    (share >= REMAINDER_MIN).then(|| (label, share as f32, percent(share), Some(duration(share * base))))
}

/// « Origine des titres » ; `None` : aucun pays connu.
pub fn origins(raw: &Value) -> Option<Div> {
    let origins = &raw["origins"];
    let mut items = share_bars(&origins["countries"]);
    if items.is_empty() {
        return None;
    }
    let known = items.len();
    let total = raw["totals"]["seconds"].as_f64().unwrap_or(0.0);
    let share = |key: &str| origins[key].as_f64().unwrap_or(0.0);
    items.extend(remainder(t!("stats:originsOther"), share("otherShare"), total));
    items.extend(remainder(t!("stats:originsUnknown"), share("unknownShare"), total));
    Some(bars_from(items, known))
}

/// « VF ou VO ? » ; `None` : rien relevé (`listeningState` « hidden »).
pub fn listening(raw: &Value) -> Option<Div> {
    let p = theme::palette();
    let listening = &raw["listening"];
    let versions = listening["versions"].as_object();
    let mut languages = share_bars(&listening["languages"]);
    let since = listening["since"]
        .as_str()
        .map(|since| day(since.get(..10).unwrap_or(since), true));
    let ready = versions.is_some() || !languages.is_empty();
    if !ready {
        // « pending » : on mesure depuis `since` ; sans date, rien (« hidden »).
        return since.map(|date| {
            div()
                .px(px(16.0))
                .py(px(14.0))
                .rounded(px(12.0))
                .bg(p.fill_faint)
                .text_size(px(14.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(t!("stats:listeningPending", date = date))
        });
    }
    let number = |key: &str| listening[key].as_f64().unwrap_or(0.0);
    let (known_seconds, version_seconds) = (number("knownSeconds"), number("versionSeconds"));
    let mut card = div().flex().flex_col();
    let version_share = |version: &str| {
        versions
            .and_then(|v| v.get(version))
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    };
    // La version qui domine (`listeningHeadline`) : la première part la plus forte, dans l'ordre.
    let headline = versions.and_then(|_| {
        VERSIONS.iter().fold(None, |best: Option<(&str, f64)>, version| {
            let share = version_share(version);
            (share > best.map_or(0.0, |(_, best)| best))
                .then_some((*version, share))
                .or(best)
        })
    });
    if let Some((version, share)) = headline {
        card = card
            .child(
                div()
                    .text_size(px(15.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(t!(&format!("stats:listeningHeadline_{version}"))),
            )
            .child(
                div()
                    .mb(px(16.0))
                    .text_size(px(13.0))
                    .text_color(p.text_secondary)
                    .child(t!("stats:listeningHeadlineShare", share = percent(share))),
            )
            .child(bars_from(
                VERSIONS
                    .iter()
                    .filter(|version| version_share(version) > 0.0)
                    .map(|version| {
                        let share = version_share(version);
                        (
                            t!(&format!("stats:version_{version}")),
                            share as f32,
                            percent(share),
                            Some(duration(share * version_seconds)),
                        )
                    })
                    .collect(),
                usize::MAX,
            ));
    }
    if !languages.is_empty() {
        let known = languages.len();
        languages.extend(remainder(
            t!("stats:listeningOther"),
            number("otherShare"),
            known_seconds,
        ));
        let block = div()
            .child(
                div()
                    .mb(px(12.0))
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child(t!("stats:listeningLanguages")),
            )
            .child(bars_from(languages, known));
        card = card.child(if headline.is_some() {
            block
                .mt(px(24.0))
                .pt(px(20.0))
                .border_t_1()
                .border_color(p.border_subtle)
        } else {
            block
        });
    }
    let mut base = t!(
        "stats:listeningBase",
        date = since.unwrap_or_default(),
        duration = duration(known_seconds)
    );
    if versions.is_some() && known_seconds - version_seconds >= 60.0 {
        base.push(' ');
        base.push_str(&t!("stats:listeningVersionBase", duration = duration(version_seconds)));
    }
    Some(
        card.child(
            div()
                .mt(px(20.0))
                .text_size(px(12.0))
                .line_height(px(19.0))
                .text_color(p.text_tertiary)
                .child(base),
        ),
    )
}
