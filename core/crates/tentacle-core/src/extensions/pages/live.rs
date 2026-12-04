//! « UN TITRE AVANCE À L'ÉCRAN » — la règle `liveRequests` des autres plateformes (`CLAUDE.md` › « Cartes » : relue
//! toutes les 10 s tant qu'un de ses titres avance à l'écran, jamais autrement), portée aux vues surveillées (L-13,
//! vague 4L). Une extension dit quand relire sa vue (`refreshMs`) ; mais une vue qui MONTRE une arrivée en cours — une
//! jauge qui n'est pas pleine, le bandeau d'une affiche qui se remplit — se relit au plus toutes les 10 s, même si elle
//! demandait 60 s (le hub d'une extension de demandes, dont les affiches disent l'avancement) ou rien. Sans arrivée en
//! cours, le rythme de l'extension, tel quel : rien ne tourne plus vite pour rien.

use crate::extensions::views::{ViewDocument, ViewNode, ViewProgress, ViewTone};

/// Le rythme d'une vue où quelque chose avance.
pub const LIVE_REFRESH_MS: u32 = 10_000;

/// Une part connue, pas encore pleine, et pas en pause (le ton d'alerte : « en pause », « bloqué »).
fn moving(value: Option<f64>, tone: ViewTone) -> bool {
    tone != ViewTone::Warning && value.is_some_and(|value| value.is_finite() && (0.0..1.0).contains(&value))
}

fn progress_moves(progress: Option<&ViewProgress>) -> bool {
    progress.is_some_and(|progress| moving(progress.value, progress.tone))
}

/// Ces nœuds montrent-ils une arrivée en cours (à n'importe quelle profondeur) ?
pub fn shows_advance(nodes: &[ViewNode]) -> bool {
    nodes.iter().any(|node| match node {
        ViewNode::Section { children, .. } | ViewNode::Columns { children, .. } => shows_advance(children),
        ViewNode::List { items, .. } => items
            .iter()
            .any(|item| progress_moves(item.progress.as_ref()) || shows_advance(&item.detail)),
        ViewNode::Grid { items, .. } => items.iter().any(|item| {
            progress_moves(item.progress.as_ref())
                || item.band.as_ref().is_some_and(|band| moving(band.value, band.tone))
        }),
        ViewNode::Progress { progress } => progress_moves(Some(progress)),
        ViewNode::Steps { items } => items.iter().any(|step| shows_advance(&step.children)),
        _ => false,
    })
}

/// Dans combien de temps relire cette vue ; `None` : jamais d'elle-même.
pub fn next_read_ms(view: &ViewDocument) -> Option<u32> {
    if !shows_advance(&view.body) {
        return view.refresh_ms;
    }
    Some(
        view.refresh_ms
            .map_or(LIVE_REFRESH_MS, |asked| asked.min(LIVE_REFRESH_MS)),
    )
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
