//! Ce qui demande l'attention de l'administrateur, en tête de la vue
//! d'ensemble — portage À L'IDENTIQUE de
//! `packages/shared/src/adminAttention/attentionModel.ts` (parité :
//! `core/parity/admin/attention.cases.json`). Deux familles, dans cet ordre :
//!
//! - À RÉGLER : ce qui est cassé. Jamais masquable.
//! - RECOMMANDATIONS : ce qui rendrait Tentacle meilleur ; chacune se masque
//!   par compte (rappels `admin*` de `/api/preferences/hints`).
//!
//! Tant que Jellyfin n'est pas utilisable, ce qui en dépend se tait : une
//! seule entrée dit la cause. Règle pure.

pub mod advice;
#[cfg(test)]
mod tests;
mod types;

pub use types::*;

/// Les greffons de passages : leur entrée à eux, et un geste à part.
pub const SEGMENTS_CHECK: &str = "segmentsProvider";

/// Le souci qui donne son titre à une adresse — le plus grave d'abord.
const ISSUE_PRIORITY: [&str; 9] = [
    "internal-host",
    "not-public",
    "mixed-content",
    "not-https",
    "cors-missing",
    "other-server",
    "unexpected",
    "http-error",
    "unverified",
];

/// Une valeur lue (ni en attente, ni en échec).
fn read<T>(source: &Option<Option<T>>) -> Option<&T> {
    source.as_ref().and_then(Option::as_ref)
}

fn admin_key(s: &AttentionSources) -> Option<&str> {
    read(&s.admin_key).map(String::as_str)
}

/// Jellyfin répond, avec une clé qui a ses droits : ce qui en dépend peut parler.
fn jellyfin_usable(s: &AttentionSources) -> bool {
    matches!(read(&s.jellyfin), Some(JellyfinLink::Connected)) && !matches!(admin_key(s), Some("revoked" | "no-rights"))
}

fn blocking(id: BlockingId, variant: Option<&str>) -> BlockingEntry {
    BlockingEntry {
        id,
        variant: variant.map(str::to_owned),
        items: Vec::new(),
    }
}

fn jellyfin_entry(s: &AttentionSources) -> Option<BlockingEntry> {
    match read(&s.jellyfin) {
        Some(JellyfinLink::NotConfigured { missing }) => {
            let has = |key: &str| missing.iter().any(|entry| entry == key);
            let variant = if has("url") {
                if has("key") { "both" } else { "url" }
            } else {
                "key"
            };
            Some(blocking(BlockingId::JellyfinNotConfigured, Some(variant)))
        }
        // Un redémarrage n'est pas une panne à régler : l'entrée le dit (variante).
        Some(JellyfinLink::Unreachable { health }) => {
            let variant = match health.as_deref() {
                Some(state @ ("restarting" | "starting")) => Some(state),
                Some("shutting-down") => Some("shuttingDown"),
                _ => None,
            };
            Some(blocking(BlockingId::JellyfinUnreachable, variant))
        }
        Some(JellyfinLink::Rejected { reason }) => Some(blocking(BlockingId::JellyfinKeyRejected, Some(reason))),
        _ => match admin_key(s) {
            Some(key @ ("revoked" | "no-rights")) => Some(blocking(BlockingId::JellyfinKeyRejected, Some(key))),
            _ => None,
        },
    }
}

fn blocking_entries(s: &AttentionSources) -> Vec<BlockingEntry> {
    let mut entries: Vec<BlockingEntry> = jellyfin_entry(s).into_iter().collect();
    if read(&s.database_down) == Some(&true) {
        entries.push(blocking(BlockingId::DatabaseDown, None));
    }
    if jellyfin_usable(s) && read(&s.jellyfin_version).map(String::as_str) == Some("incompatible") {
        entries.push(blocking(BlockingId::JellyfinIncompatible, None));
    }
    if read(&s.server_update).map(String::as_str) == Some("mandatory") {
        let store = s.server_update_channel.as_deref() == Some("microsoft-store");
        entries.push(blocking(BlockingId::ServerUpdateRequired, store.then_some("store")));
    }
    let refused = read(&s.refused_extensions).cloned().unwrap_or_default();
    if !refused.is_empty() {
        entries.push(BlockingEntry {
            id: BlockingId::ExtensionsRefused,
            variant: None,
            items: refused,
        });
    }
    if let Some(migration) = read(&s.database_migration) {
        if migration.legacy == "never_migrated" {
            entries.push(blocking(BlockingId::DatabaseNeverMigrated, None));
        }
        if let Some(changed) = migration
            .source_changed
            .as_deref()
            .filter(|changed| !changed.is_empty())
        {
            entries.push(blocking(BlockingId::DatabaseSourceChanged, Some(changed)));
        }
    }
    entries
}

type Found = (Option<String>, Vec<String>);

fn link_check<'a>(s: &'a AttentionSources, id: &str) -> Option<&'a LinkCheck> {
    read(&s.links).and_then(|links| links.iter().find(|check| check.id == id))
}

fn link_entry(check: Option<&LinkCheck>) -> Option<Found> {
    let check = check.filter(|check| check.state == "todo" || check.state == "attention")?;
    let issues: Vec<String> = check
        .endpoints
        .iter()
        .flat_map(|endpoint| {
            endpoint
                .issues
                .iter()
                .map(move |issue| format!("{}:{issue}", endpoint.role))
        })
        .collect();
    if check.state == "todo" {
        let variant = if check.id == "directPlay" { "off" } else { "missing" };
        return Some((Some(variant.to_owned()), issues));
    }
    let main = ISSUE_PRIORITY.iter().find(|issue| {
        check
            .endpoints
            .iter()
            .any(|endpoint| endpoint.issues.iter().any(|own| own == *issue))
    });
    Some((Some(main.copied().unwrap_or("unverified").to_owned()), issues))
}

fn has_capability(s: &AttentionSources, key: &str) -> bool {
    s.capabilities.iter().any(|capability| capability == key)
}

fn jellyfin_items(s: &AttentionSources) -> Option<Found> {
    let mut items = Vec::new();
    let segments_apart = has_capability(s, "admin.segmentPlugins");
    let setup = read(&s.jellyfin_setup);
    let mut essential = false;
    // Un réglage fait mais pas encore appliqué attend lui aussi le redémarrage.
    let mut restart = setup.is_some_and(|setup| setup.restart_pending);
    for check in setup.map(|setup| setup.checks.as_slice()).unwrap_or_default() {
        if check.level == "optional" || (segments_apart && check.id == SEGMENTS_CHECK) {
            continue;
        }
        restart |= check.state == "pending-restart";
        let segments_here = !segments_apart && check.id == SEGMENTS_CHECK && check.state == "todo";
        if !advice::is_jellyfin_todo(&check.id, &check.level, &check.state) && !segments_here {
            continue;
        }
        items.push(format!("setup:{}", check.id));
        essential |= check.level == "essential";
    }
    if restart {
        items.push("restart".to_owned());
    }
    if read(&s.jellyfin_version).map(String::as_str) == Some("partial") {
        items.push("partial".to_owned());
    }
    (!items.is_empty()).then(|| (essential.then(|| "essential".to_owned()), items))
}

/// Les greffons de passages : il en manque un, ou ils attendent le redémarrage.
fn segment_plugins_item(s: &AttentionSources) -> Option<Found> {
    let state = read(&s.jellyfin_setup)
        .and_then(|setup| setup.checks.iter().find(|check| check.id == SEGMENTS_CHECK))
        .map(|check| check.state.as_str());
    match state {
        Some("todo") => Some((None, Vec::new())),
        Some("pending-restart") => Some((Some("restart".to_owned()), Vec::new())),
        _ => None,
    }
}

fn candidate(s: &AttentionSources, id: RecommendationId) -> Option<Found> {
    let usable = jellyfin_usable(s);
    match id {
        RecommendationId::PublicUrl => link_entry(link_check(s, "publicUrl")),
        RecommendationId::TmdbKey => (read(&s.tmdb_configured) == Some(&false)).then(|| (None, Vec::new())),
        RecommendationId::Jellyfin => usable.then(|| jellyfin_items(s)).flatten(),
        RecommendationId::SegmentPlugins => (usable && has_capability(s, "admin.segmentPlugins"))
            .then(|| segment_plugins_item(s))
            .flatten(),
        RecommendationId::DirectPlay => usable.then(|| link_entry(link_check(s, "directPlay"))).flatten(),
        RecommendationId::RemoveMariadb => read(&s.database_migration)
            .filter(|m| {
                m.legacy == "migrated"
                    && m.source_configured
                    && m.cache_done
                    && m.source_changed.as_deref().is_none_or(str::is_empty)
            })
            .map(|m| (Some(m.removal.clone()), Vec::new())),
    }
}

/// Le modèle de la vue d'ensemble.
pub fn build_admin_attention(s: &AttentionSources) -> AdminAttention {
    let blocking = blocking_entries(s);
    let mut recommendations = Vec::new();
    let mut hidden = Vec::new();
    let mut waiting = false;
    for id in RecommendationId::ORDER {
        let Some((variant, items)) = candidate(s, id) else {
            continue;
        };
        let Some(dismissed) = s.dismissed.get(id) else {
            waiting = true;
            continue;
        };
        let entry = RecommendationEntry {
            id,
            hint: id.hint(),
            variant,
            items,
        };
        if dismissed {
            hidden.push(entry)
        } else {
            recommendations.push(entry)
        }
    }
    let answered = [
        s.jellyfin.is_some(),
        s.admin_key.is_some(),
        s.database_down.is_some(),
        s.tmdb_configured.is_some(),
        s.links.is_some(),
        s.jellyfin_setup.is_some(),
        s.jellyfin_version.is_some(),
        s.server_update.is_some(),
        s.refused_extensions.is_some(),
    ];
    // La migration : une source seulement quand l'appelant la donne (même `null`) —
    // absente du JSON, il n'y a rien à attendre (serveur d'avant 1.25).
    AdminAttention {
        settled: !waiting && answered.iter().all(|answered| *answered),
        blocking,
        recommendations,
        hidden,
    }
}
