//! LA SCÈNE du catalogue de l'appareil : le titre à reprendre, sinon le dernier gardé — son image, son titre
//! géant, ses faits, son avancement. Tout est lu sur le disque (`meta/<id>/` : décor, `item.json`), une fois,
//! au chargement — rien du serveur.
use gpui::{Div, SharedString, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::OfflineCatalogEntry;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route, t};

use super::{data, scene};

/// Ce que la bannière montre, lu UNE fois sur le disque au chargement du catalogue (jamais à chaque image).
#[derive(Clone, Debug)]
pub struct Hero {
    pub entry: OfflineCatalogEntry,
    /// Le surtitre : « Reprendre » ou « Dernier ajout ».
    pub eyebrow: &'static str,
    pub facts: Vec<String>,
    pub overview: Option<String>,
    pub backdrop: Option<String>,
    /// La fiche du titre (« Plus d'infos »).
    pub detail: String,
}

impl Hero {
    pub fn of(entry: OfflineCatalogEntry, eyebrow: &'static str) -> Self {
        let item = data::item_json(&entry.item_id);
        let overview = item
            .as_ref()
            .and_then(|item| item.get("Overview"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        Self {
            facts: facts(&entry, item.as_ref()),
            overview,
            backdrop: data::art(&entry.item_id, &["backdrop.jpg", "primary.jpg"]),
            detail: data::detail_route(&entry),
            entry,
            eyebrow,
        }
    }
}

/// « Reste 34 min » d'un titre entamé.
fn remaining(entry: &OfflineCatalogEntry) -> Option<String> {
    let total = entry.runtime_ticks.filter(|ticks| *ticks > 0.0)?;
    if entry.played || entry.position_ticks <= 0.0 {
        return None;
    }
    let minutes = ((total - entry.position_ticks).max(0.0) / 600_000_000.0).round() as u32;
    Some(if minutes >= 60 {
        t!(
            "media:detailRemainingHours",
            hours = minutes / 60,
            minutes = format!("{:02}", minutes % 60)
        )
    } else {
        t!("media:detailRemainingMinutes", count = minutes)
    })
}

/// La ligne de faits : « S1 · É2 — Titre » d'un épisode ; l'année, la durée et les genres d'un film.
fn facts(entry: &OfflineCatalogEntry, item: Option<&Value>) -> Vec<String> {
    let mut facts = Vec::new();
    if entry.series_name.is_some() {
        let code = match (entry.parent_index_number, entry.index_number) {
            (Some(season), Some(episode)) => format!("S{season:.0} · É{episode:.0}"),
            (None, Some(episode)) => format!("É{episode:.0}"),
            _ => String::new(),
        };
        let title = entry.title.clone().unwrap_or_default();
        facts.push(match (code.is_empty(), title.is_empty()) {
            (false, false) => format!("{code} — {title}"),
            (false, true) => code,
            _ => title,
        });
        return facts;
    }
    if let Some(year) = item.and_then(|item| item.get("ProductionYear")).and_then(Value::as_f64) {
        facts.push(format!("{year:.0}"));
    }
    if let Some(ticks) = entry.runtime_ticks.filter(|ticks| *ticks > 0.0) {
        let minutes = (ticks / 600_000_000.0).round() as i64;
        facts.push(if minutes >= 60 {
            format!("{} h {:02}", minutes / 60, minutes % 60)
        } else {
            format!("{minutes} min")
        });
    }
    if let Some(genres) = item.and_then(|item| item.get("Genres")).and_then(Value::as_array) {
        facts.extend(genres.iter().filter_map(Value::as_str).take(2).map(str::to_owned));
    }
    facts
}

/// La part vue d'un titre entamé, dans ses couleurs, et ce qu'il en reste.
fn progress(hero: &Hero) -> Option<Div> {
    let entry = &hero.entry;
    let ratio = data::progress(entry)?;
    let source = RibbonSource::new(&entry.item_id, hero.backdrop.as_deref());
    Some(
        div()
            .mt(px(18.0))
            .flex()
            .items_center()
            .gap(px(14.0))
            .child(div().w(px(320.0)).child(Ribbon::new(source).progress(ratio)))
            .children(remaining(entry).map(|left| {
                div()
                    .text_size(px(15.0))
                    .font_weight(WEIGHT_650)
                    .text_color(theme::palette().accent)
                    .child(left)
            })),
    )
}

/// Au pied de la scène : le surtitre, le titre géant, les faits, le résumé, l'avancement, « Reprendre » et
/// « Plus d'infos ».
pub fn content(hero: &Hero, window: &Window) -> Div {
    let p = theme::palette();
    let entry = &hero.entry;
    let resume = entry.position_ticks > 0.0 && !entry.played;
    let watch = format!("/watch/{}", entry.item_id);
    let detail = hero.detail.clone();
    let name = (entry.series_name.clone())
        .or_else(|| entry.title.clone())
        .unwrap_or_default();
    let line = |size: f32| {
        div()
            .text_size(px(size))
            .line_height(px(size * 1.5))
            .text_color(p.text_secondary)
    };
    div()
        .children(bench::probe("offline.billboard"))
        .flex()
        .flex_col()
        .items_start()
        .text_color(p.text_primary)
        .child(
            div()
                .mb(px(12.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_weight(WEIGHT_650)
                .text_color(p.accent)
                .child(icon(Icon::HardDrive, px(17.0), p.accent))
                .child(format!(
                    "{}, {}",
                    i18n::tr("downloads:heroLabel"),
                    i18n::tr(hero.eyebrow).to_lowercase()
                )),
        )
        .child(title(name, TitleSize::D0).max_width(px(scene::room(window))).lines(2))
        .child(
            line(15.0)
                .mt(px(20.0))
                .font_weight(WEIGHT_MEDIUM)
                .child(hero.facts.join(", ")),
        )
        .children((hero.overview.clone()).map(|text| {
            line(17.0)
                .mt(px(12.0))
                .max_w(px(654.0))
                .line_clamp(3)
                .text_ellipsis()
                .child(text)
        }))
        .children(progress(hero))
        .child(
            div()
                .mt(px(24.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(
                    Button::new(
                        SharedString::from(format!("offline-hero-play-{}", entry.item_id)),
                        i18n::tr(if resume { "common:resume" } else { "mueDetail:play" }),
                    )
                    .variant(ButtonVariant::Play)
                    .size(ButtonSize::Large)
                    .icon(Icon::PlayFill)
                    .on_click(move |_, _, cx| route::navigate(watch.as_str(), cx)),
                )
                .child(
                    Button::new(
                        SharedString::from(format!("offline-hero-info-{}", entry.item_id)),
                        i18n::tr("common:moreInfo"),
                    )
                    .variant(ButtonVariant::OnMedia)
                    .size(ButtonSize::Large)
                    .icon(Icon::Info)
                    .on_click(move |_, _, cx| route::navigate(detail.as_str(), cx)),
                ),
        )
}
