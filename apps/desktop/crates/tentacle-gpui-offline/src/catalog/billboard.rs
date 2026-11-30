//! LA BANNIÈRE du catalogue de l'appareil — `OfflineBillboard` de la référence, dans le DÉCOR de la
//! bannière de l'accueil en ligne (`motion::billboard` du kit : cadre, halo, travelling, voiles) et avec
//! son contenu (`HeroContent` : surtitre, logo ou titre écrit, faits, résumé, « Lecture » au dégradé de
//! marque, « Plus d'infos ») : le titre à reprendre, sinon le dernier gardé. Tout est lu sur le disque
//! (`meta/<id>/` : décor, logo, `item.json`), une fois, au chargement — rien du serveur.
use gpui::{AnyElement, Div, ObjectFit, SharedString, div, prelude::*, px, size};
use serde_json::Value;
use tentacle_client::OfflineCatalogEntry;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::motion::billboard::StageSlide;
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, ThemeMode, WEIGHT_780, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route, t};

use super::data;

/// Ce que la bannière montre, lu UNE fois sur le disque au chargement du catalogue (jamais à chaque image).
#[derive(Clone, Debug)]
pub struct Hero {
    pub entry: OfflineCatalogEntry,
    /// Le surtitre : « Reprendre » ou « Dernier ajout ».
    pub eyebrow: &'static str,
    pub facts: Vec<String>,
    pub overview: Option<String>,
    pub backdrop: Option<String>,
    pub logo: Option<String>,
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
            logo: data::art(&entry.item_id, &["logo.png"]),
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

fn title_block(entry: &OfflineCatalogEntry, logo: Option<String>) -> Div {
    let p = theme::palette_of(ThemeMode::Dark);
    if logo.is_some() {
        return div().mb(px(16.0)).w(px(440.0)).h(px(128.0)).child(
            ImageBox::new(image_id(format!("offline-hero-logo-{}", entry.item_id)), logo)
                // À la taille AFFICHÉE (consigne mémoire) : le logo gardé fait 800 de large.
                .display_size(size(px(440.0), px(128.0)))
                .placeholder(Placeholder::None)
                .object_fit(ObjectFit::Contain)
                .object_left()
                .eager(),
        );
    }
    let name = entry
        .series_name
        .clone()
        .or_else(|| entry.title.clone())
        .unwrap_or_default();
    div()
        .mb(px(16.0))
        .max_w(px(720.0))
        .font_family(FONT_DISPLAY)
        .font_weight(WEIGHT_780)
        .text_size(px(60.0))
        .line_height(px(62.0))
        .text_color(p.on_media_primary)
        .line_clamp(2)
        .text_ellipsis()
        .child(name)
}

/// La barre d'avancement d'un titre entamé et ce qu'il en reste.
fn progress(entry: &OfflineCatalogEntry) -> Option<Div> {
    let ratio = data::progress(entry)?;
    let p = theme::palette_of(ThemeMode::Dark);
    Some(
        div()
            .mb(px(16.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .w(px(220.0))
                    .h(px(4.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::hex_alpha(0xFFFFFF, 0.25))
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(ratio))
                            .rounded(theme::RADIUS_PILL)
                            .bg(p.accent),
                    ),
            )
            .children(remaining(entry).map(|left| {
                div()
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.on_media_secondary)
                    .child(left)
            })),
    )
}

/// Le décor (`motion::billboard` du kit, celui de l'accueil en ligne) : le décor gardé, et son halo.
pub fn slide(hero: &Hero) -> StageSlide {
    StageSlide {
        key: hero.entry.item_id.clone(),
        image_url: hero.backdrop.clone(),
        halo_url: hero.backdrop.clone(),
    }
}

/// Ce que le cadre porte par-dessus son décor (placé comme la bannière de l'accueil : en bas à gauche,
/// 576 de large au plus) : surtitre, logo ou titre, faits, avancement, résumé, « Lecture », « Plus d'infos ».
pub fn content(hero: &Hero) -> AnyElement {
    let media = theme::palette_of(ThemeMode::Dark);
    let entry = &hero.entry;
    let resume = entry.position_ticks > 0.0 && !entry.played;
    let watch = format!("/watch/{}", entry.item_id);
    let detail = hero.detail.clone();
    let text = div()
        .max_w(px(576.0))
        .flex()
        .flex_col()
        .child(
            div()
                .mb(px(14.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(12.0))
                .line_height(px(16.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(media.on_media_primary)
                .child(icon(Icon::HardDrive, px(14.0), media.on_media_primary))
                .child(format!("{} · {}", i18n::tr("downloads:heroLabel"), i18n::tr(hero.eyebrow)).to_uppercase()),
        )
        .child(title_block(entry, hero.logo.clone()))
        .child(
            div()
                .mb(px(14.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(media.on_media_secondary)
                .child(hero.facts.join("  ·  ")),
        )
        .children(progress(entry))
        .children(hero.overview.clone().map(|text| {
            div()
                .mb(px(24.0))
                .text_size(px(15.0))
                .line_height(px(23.0))
                .text_color(media.on_media_secondary)
                .line_clamp(3)
                .text_ellipsis()
                .child(text)
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    Button::new(
                        SharedString::from(format!("offline-hero-play-{}", entry.item_id)),
                        i18n::tr(if resume { "common:resume" } else { "common:play" }),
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
        );
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(40.0))
        .pl(px(80.0))
        .pr(px(48.0))
        .children(bench::probe("offline.billboard"))
        .child(text)
        .into_any_element()
}
