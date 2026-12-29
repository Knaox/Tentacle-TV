//! LE COMPTEUR DE L'ONGLET des extensions : la somme de ceux que leurs pages déclarent, et celui de chacune.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::MOBILE;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::pages::registry::page_on;
use crate::extensions::pages::slots;

/// Tant que l'app est devant, un compteur se relit à ce pas.
const AGAIN_MS: u32 = 60_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExtensionCounts {
    pub total: u32,
    pub by_plugin: BTreeMap<String, u32>,
    /// Quand redemander ; `null` : aucune page ne déclare de compteur, il n'y a rien à relire.
    pub again_ms: Option<u32>,
}

/// Un compteur en texte (« 3 ») ; autre chose qu'un nombre ne se compte pas.
fn number_of(label: &str) -> u32 {
    let read = label.trim().parse::<f64>().unwrap_or(0.0);
    if read.is_finite() && read > 0.0 {
        read.min(9_999.0) as u32
    } else {
        0
    }
}

pub async fn read(context: &CoreContext, lang: &str) -> Result<ExtensionCounts, Refusal> {
    let plugins = slots::plugins(context, lang).await?;
    let mut counts = ExtensionCounts::default();
    if plugins
        .iter()
        .any(|plugin| plugin.meta.pages.iter().any(|page| page.badge.is_some()))
    {
        counts.again_ms = Some(AGAIN_MS);
    }
    let shown = |page: &crate::extensions::pages::registry::ViewPage| page_on(&page.platforms, MOBILE);
    for (plugin, badge) in slots::badges_of(context, &plugins, lang, shown).await {
        let count = number_of(&badge.badge.label);
        counts.total += count;
        *counts.by_plugin.entry(plugin).or_default() += count;
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::number_of;

    #[test]
    fn only_a_number_counts() {
        assert_eq!(
            [
                number_of("3"),
                number_of(" 12 "),
                number_of("neuf"),
                number_of("-2"),
                number_of("")
            ],
            [3, 12, 0, 0, 0]
        );
    }
}
