//! LA FEUILLE « Garder hors ligne » : ce qu'elle propose pour ce titre, cette saison ou cette série. PUR.
//!
//! Un lot ne se panache pas : une version ne reste que si TOUS ses titres la proposent. L'ordre fait le défaut —
//! l'original d'abord, que l'appareil lit presque toujours tel quel.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::choice::{IMAGE_SUBTITLES, kept_audio};
use super::device::OfflineKeepDevice;
use super::{codec, flag, language, source, streams, text, whole};
use crate::offline::rules::catalog::DeviceIndex;
use crate::offline::rules::local_playback::language_display_name;
use crate::offline::rules::sync::OfflineDownloadCapabilities;
use crate::offline::rules::variants::{
    LIGHT_PRESETS, OfflineExclusionReason, OfflineVariantItem, OfflineVariantKind, OfflineVariantPlan,
    estimate_light_size_bytes, offline_variants_for,
};

/// Ce qu'on garde, quand la demande part d'un épisode ou d'une série.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineKeepScope {
    /// Le film, ou cet épisode seul.
    Title,
    Season,
    Series,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeepVersion {
    /// `original`, ou le palier de l'Allégé (`p1080`, `p720`, `p480`).
    pub id: String,
    /// Ce qu'on verra : « 4K », « 1080p » ; `null` : inconnu.
    pub picture: Option<String>,
    /// Le poids de chaque titre, dans l'ordre de `titles` ; `null` : inconnu.
    #[ts(type = "Array<number | null>")]
    pub sizes: Vec<Option<i64>>,
}

/// Un titre du lot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeepTitle {
    pub item_id: String,
    pub name: String,
    #[ts(type = "number | null")]
    pub season: Option<i64>,
    pub season_name: Option<String>,
    #[ts(type = "number | null")]
    pub episode: Option<i64>,
    /// Déjà là, en route ou en échec : jamais un second transfert du même titre.
    pub taken: bool,
}

/// Une piste, ou une langue commune au lot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineKeepTrack {
    /// L'index de la piste, ou le code de la langue (`fra`).
    pub id: String,
    pub label: String,
}

/// Ce qu'il faut savoir avant de garder.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeepNotes {
    /// Les pistes de l'original que cet appareil ne lira pas.
    pub unplayable_audio: Vec<String>,
    /// L'Allégé est le seul recours : l'original ne se lirait pas ici.
    pub light_only: bool,
    /// La piste qu'embarque l'Allégé sans autre choix ; `null` : aucune à dire.
    pub light_audio: Option<String>,
    /// Des couleurs que la conversion ne garantit pas.
    pub dolby_vision: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeepSheet {
    /// Le nom du film, de l'épisode ou de la série.
    pub name: String,
    pub scope: OfflineKeepScope,
    /// Ce qu'on peut garder d'ici ; vide : rien à choisir.
    pub scopes: Vec<OfflineKeepScope>,
    pub titles: Vec<OfflineKeepTitle>,
    /// Vide : rien de lisible ici, ou pas le droit.
    pub versions: Vec<OfflineKeepVersion>,
    /// Les pistes audio d'un titre seul, ou les langues d'un lot : l'Allégé n'en garde qu'une.
    pub audio: Vec<OfflineKeepTrack>,
    /// Les sous-titres en image, que l'Allégé ne garde qu'incrustés (un titre seul).
    pub image_subtitles: Vec<OfflineKeepTrack>,
    pub notes: OfflineKeepNotes,
}

/// D'où part la demande, et qui la fait.
pub struct SheetAsk<'a> {
    /// Le titre, la saison ou la série touchés.
    pub asked: &'a Value,
    pub scope: OfflineKeepScope,
    pub titles: &'a [Value],
    pub device: OfflineKeepDevice,
    pub rights: &'a OfflineDownloadCapabilities,
    pub on_device: &'a DeviceIndex,
    pub lang: &'a str,
}

fn track_label(stream: &Value) -> String {
    text(stream, "DisplayTitle")
        .or_else(|| text(stream, "Title"))
        .or_else(|| text(stream, "Language"))
        .unwrap_or("—")
        .to_owned()
}

fn track(stream: &Value) -> Option<OfflineKeepTrack> {
    Some(OfflineKeepTrack {
        id: whole(stream, "Index")?.to_string(),
        label: track_label(stream),
    })
}

/// La définition de l'image, comme sur une boîte.
fn picture(item: &Value) -> Option<String> {
    let video = streams(item, "Video").next()?;
    let (width, height) = (whole(video, "Width")?, whole(video, "Height")?);
    let name = match () {
        () if width >= 3_800 || height >= 2_000 => "4K",
        () if width >= 1_800 || height >= 1_000 => "1080p",
        () if width >= 1_200 || height >= 700 => "720p",
        () => return (height > 0).then(|| format!("{height}p")),
    };
    Some(name.to_owned())
}

fn plan_of(item: &Value, ask: &SheetAsk<'_>) -> OfflineVariantPlan {
    let item = serde_json::from_value::<OfflineVariantItem>(item.clone()).ok();
    item.map(|item| offline_variants_for(&item, &ask.device.support(), ask.rights))
        .unwrap_or_default()
}

fn light_size(item: &Value, preset: &str) -> Option<i64> {
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    estimate_light_size_bytes(whole(item, "RunTimeTicks").map(|ticks| ticks as f64), preset).map(|bytes| bytes as i64)
}

fn versions(ask: &SheetAsk<'_>, plans: &[OfflineVariantPlan]) -> Vec<OfflineKeepVersion> {
    let every = |kind: OfflineVariantKind| {
        !plans.is_empty() && plans.iter().all(|plan| plan.cards.iter().any(|card| card.kind == kind))
    };
    let mut out = Vec::new();
    if every(OfflineVariantKind::Original) {
        out.push(OfflineKeepVersion {
            id: "original".to_owned(),
            picture: ask.titles.first().and_then(picture),
            sizes: ask
                .titles
                .iter()
                .map(|item| {
                    source(item)
                        .and_then(|source| whole(source, "Size"))
                        .filter(|size| *size > 0)
                })
                .collect(),
        });
    }
    if every(OfflineVariantKind::Light) {
        // Du plus beau au plus léger (l'ordre de la table) ; ce que le serveur ne sert pas ne se propose pas.
        let served = |id: &str| ask.rights.light_presets.iter().any(|known| known == id);
        let presets = LIGHT_PRESETS.iter().filter(|preset| served(preset.id));
        out.extend(presets.map(|preset| OfflineKeepVersion {
            id: preset.id.to_owned(),
            picture: Some(format!("{}p", preset.max_height)),
            sizes: ask.titles.iter().map(|item| light_size(item, preset.id)).collect(),
        }));
    }
    out
}

/// Les langues du lot, une fois chacune, dans l'ordre où elles se présentent.
fn languages(titles: &[Value], lang: &str) -> Vec<OfflineKeepTrack> {
    let mut out: Vec<OfflineKeepTrack> = Vec::new();
    for stream in titles.iter().flat_map(|item| streams(item, "Audio")) {
        let Some(code) = language(stream).filter(|code| out.iter().all(|known| known.id != *code)) else {
            continue;
        };
        let label = language_display_name(Some(&code), lang).map_or_else(|| track_label(stream), str::to_owned);
        out.push(OfflineKeepTrack { id: code, label });
    }
    out
}

fn notes(ask: &SheetAsk<'_>, plans: &[OfflineVariantPlan], versions: &[OfflineKeepVersion]) -> OfflineKeepNotes {
    let single = match ask.titles {
        [single] => Some(single),
        _ => None,
    };
    let original = versions.iter().any(|version| version.id == "original");
    let unplayable = plans
        .first()
        .and_then(|plan| plan.cards.iter().find(|card| card.kind == OfflineVariantKind::Original))
        .filter(|_| single.is_some())
        .map(|card| card.audio.unplayable.clone())
        .unwrap_or_default();
    #[allow(clippy::cast_precision_loss)]
    let is_unplayable = |stream: &&Value| {
        let index = whole(stream, "Index").map(|index| index as f64);
        index.is_some() && unplayable.contains(&index)
    };
    OfflineKeepNotes {
        unplayable_audio: single
            .into_iter()
            .flat_map(|item| streams(item, "Audio"))
            .filter(is_unplayable)
            .map(track_label)
            .collect(),
        light_only: !original && !versions.is_empty(),
        light_audio: ask
            .titles
            .first()
            .and_then(|item| kept_audio(item, None))
            .map(track_label),
        dolby_vision: plans
            .iter()
            .flat_map(|plan| &plan.excluded)
            .any(|excluded| excluded.reason == OfflineExclusionReason::DolbyVision),
    }
}

fn scopes(asked: &Value) -> Vec<OfflineKeepScope> {
    let in_series = text(asked, "SeriesId").is_some();
    match text(asked, "Type") {
        Some("Episode") if in_series => vec![
            OfflineKeepScope::Title,
            OfflineKeepScope::Season,
            OfflineKeepScope::Series,
        ],
        Some("Season") if in_series => vec![OfflineKeepScope::Season, OfflineKeepScope::Series],
        _ => Vec::new(),
    }
}

/// Ce que montre la feuille.
pub fn sheet(ask: &SheetAsk<'_>) -> OfflineKeepSheet {
    let plans: Vec<OfflineVariantPlan> = ask.titles.iter().map(|item| plan_of(item, ask)).collect();
    let versions = versions(ask, &plans);
    let single = match ask.titles {
        [single] if ask.scope == OfflineKeepScope::Title => Some(single),
        _ => None,
    };
    let name = if ask.scope == OfflineKeepScope::Title {
        None
    } else {
        text(ask.asked, "SeriesName")
    };
    OfflineKeepSheet {
        name: name.or_else(|| text(ask.asked, "Name")).unwrap_or("").to_owned(),
        scope: ask.scope,
        scopes: scopes(ask.asked),
        titles: ask
            .titles
            .iter()
            .filter_map(|item| {
                let item_id = text(item, "Id")?.to_owned();
                Some(OfflineKeepTitle {
                    taken: !ask.on_device.keep_offered(&item_id),
                    item_id,
                    name: text(item, "Name").unwrap_or("").to_owned(),
                    season: whole(item, "ParentIndexNumber"),
                    season_name: text(item, "SeasonName").map(str::to_owned),
                    episode: whole(item, "IndexNumber"),
                })
            })
            .collect(),
        audio: match single {
            Some(item) => streams(item, "Audio").filter_map(track).collect(),
            None => languages(ask.titles, ask.lang),
        },
        image_subtitles: single
            .into_iter()
            .flat_map(|item| streams(item, "Subtitle"))
            .filter(|stream| IMAGE_SUBTITLES.contains(&codec(stream).as_str()) && !flag(stream, "IsExternal"))
            .filter_map(track)
            .collect(),
        notes: notes(ask, &plans, &versions),
        versions,
    }
}
