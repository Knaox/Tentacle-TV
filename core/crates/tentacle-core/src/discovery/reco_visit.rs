//! LA PAGE DE LA VISITE de « Pour vous » (règle 5 de `docs/RECO-POUR-VOUS.md`) — portage de
//! `recoPageVisit.ts` (api-client) sur la vue du bureau : une page recalculée en fond ne remplace
//! jamais celle qu'on parcourt ; elle attend, et la pastille « Nouvelles suggestions » la propose
//! seulement si elle apporte du NOUVEAU.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::reco_view::RecoPageView;

/// Les rangées servies dans tous les états (`RECO_GLOBAL_ROW_KEYS`).
const GLOBAL_ROW_KEYS: [&str; 4] = ["trendingNow", "trending", "serverPulse", "bestOfLibrary"];

/// Que faire de la page SERVIE, vu la page à l'écran (`ServedPageVerdict`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryServedPageVerdict")]
pub enum ServedPageVerdict {
    /// Rien de neuf.
    Keep,
    /// Elle remplace la page à l'écran.
    Adopt,
    /// Elle attend la frontière suivante ; l'écran ne bouge pas.
    Hold,
}

/// `isProvisionalRecoPage` : rien de personnel encore (rien, ou les rangées globales seules).
pub fn is_provisional(page: &RecoPageView) -> bool {
    !page.rows.iter().any(|row| !GLOBAL_ROW_KEYS.contains(&row.key.as_str()))
}

fn has_trending_head(page: &RecoPageView) -> bool {
    page.rows.iter().any(|row| row.key == "trendingNow")
}

/// `servedPageVerdict` — `arriving` : la page vient d'être ouverte. Le filtre de plateformes, la
/// tête « Tendances actuelles » qui paraît ou part, ou une page provisoire à l'écran : adoptée.
pub fn served_page_verdict(
    shown: Option<&RecoPageView>,
    served: Option<&RecoPageView>,
    arriving: bool,
) -> ServedPageVerdict {
    let Some(served) = served else {
        return ServedPageVerdict::Keep;
    };
    let Some(shown) = shown else {
        return ServedPageVerdict::Adopt;
    };
    if served == shown {
        return ServedPageVerdict::Keep;
    }
    if arriving
        || served.filter_key != shown.filter_key
        || has_trending_head(served) != has_trending_head(shown)
        || is_provisional(shown)
    {
        return ServedPageVerdict::Adopt;
    }
    ServedPageVerdict::Hold
}

/// `hasNewRecoContent` : la page en attente apporte-t-elle une rangée ou un titre que l'écran n'a
/// pas ? Retirer ou réordonner n'invite à rien.
pub fn has_new_reco_content(visible: &RecoPageView, pending: &RecoPageView) -> bool {
    if visible == pending {
        return false;
    }
    let known = |key: &str| {
        visible
            .rows
            .iter()
            .any(|row| row.items.iter().any(|item| item.key == key))
    };
    pending.rows.iter().any(|row| {
        !visible.rows.iter().any(|seen| seen.key == row.key) || row.items.iter().any(|item| !known(&item.key))
    })
}

/// La page à l'écran, moins les titres que la page servie n'a plus (une rangée vidée part).
pub fn without_removed(shown: &RecoPageView, served: &RecoPageView) -> RecoPageView {
    let kept = |key: &str| {
        served
            .rows
            .iter()
            .any(|row| row.items.iter().any(|item| item.key == key))
    };
    let mut next = shown.clone();
    for row in &mut next.rows {
        row.items.retain(|item| kept(&item.key));
    }
    next.rows.retain(|row| !row.items.is_empty());
    next
}

#[cfg(test)]
#[path = "reco_visit_tests.rs"]
mod tests;
