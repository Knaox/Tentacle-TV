//! LES VERSIONS que la feuille propose : l'original, puis les Allégés qui servent à quelque chose. PUR.

use serde_json::Value;

use super::sheet::{OfflineKeepVersion, SheetAsk};
use super::{source, streams, whole};
use crate::offline::engine::rows::OfflineVariant;
use crate::offline::rules::variants::{
    LIGHT_PRESETS, OfflineVariantKind, OfflineVariantPlan, estimate_light_size_bytes,
};
use crate::offline::shelf::words::version;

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

fn light_size(item: &Value, preset: &str) -> Option<i64> {
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    estimate_light_size_bytes(whole(item, "RunTimeTicks").map(|ticks| ticks as f64), preset).map(|bytes| bytes as i64)
}

pub(super) fn versions(ask: &SheetAsk<'_>, plans: &[OfflineVariantPlan]) -> Vec<OfflineKeepVersion> {
    let every = |kind: OfflineVariantKind| {
        !plans.is_empty() && plans.iter().all(|plan| plan.cards.iter().any(|card| card.kind == kind))
    };
    let mut out = Vec::new();
    if every(OfflineVariantKind::Original) {
        out.push(OfflineKeepVersion {
            id: "original".to_owned(),
            name: version(Some(OfflineVariant::Original), None),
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
        let light: Vec<(f64, OfflineKeepVersion)> = presets
            .map(|preset| {
                let one = OfflineKeepVersion {
                    id: preset.id.to_owned(),
                    name: version(Some(OfflineVariant::Light), Some(preset.id)),
                    picture: Some(format!("{}p", preset.max_height)),
                    sizes: ask.titles.iter().map(|item| light_size(item, preset.id)).collect(),
                };
                (preset.max_height, one)
            })
            .collect();
        out.extend(worth_it(ask, light, out.first()));
    }
    out
}

/// Les Allégés qui servent à quelque chose : pas plus beaux que la source, et plus légers que l'original quand il
/// se garde aussi. Rien d'autre à garder : le plus léger reste.
fn worth_it(
    ask: &SheetAsk<'_>,
    light: Vec<(f64, OfflineKeepVersion)>,
    original: Option<&OfflineKeepVersion>,
) -> Vec<OfflineKeepVersion> {
    let source = ask
        .titles
        .iter()
        .filter_map(lines)
        .fold(None, |best: Option<f64>, one| {
            Some(best.map_or(one, |best| best.max(one)))
        });
    let total = |version: &OfflineKeepVersion| version.sizes.iter().copied().sum::<Option<i64>>();
    let heaviest = original.and_then(total);
    let fits = |(height, version): &(f64, OfflineKeepVersion)| {
        source.is_none_or(|source| *height <= source)
            && heaviest.is_none_or(|heaviest| total(version).is_none_or(|size| size < heaviest))
    };
    let lightest = light.last().map(|(_, version)| version.clone());
    let kept: Vec<OfflineKeepVersion> = light.into_iter().filter(fits).map(|(_, version)| version).collect();
    if kept.is_empty() && original.is_none() {
        return lightest.into_iter().collect();
    }
    kept
}

/// Les lignes d'une image, bandes noires comprises : un film large de 1920 vaut un 1080p. `None` : inconnu.
fn lines(item: &Value) -> Option<f64> {
    let video = streams(item, "Video").next()?;
    let side = |key| video.get(key).and_then(Value::as_f64).filter(|side| *side > 0.0);
    let (width, height) = (side("Width")?, side("Height")?);
    // Un peu de marge : 1916 de large reste un 1080p.
    Some(height.max(width * 9.0 / 16.0) * 1.02)
}
