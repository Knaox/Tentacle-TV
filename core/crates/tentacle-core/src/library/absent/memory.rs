//! CE QUE L'APPAREIL A RETENU d'un titre à la demande : son nom, son affiche, le jour où on l'a gardé d'ici. Un
//! serveur qui ne rend que des clés (1.60 et avant) laisse l'app les montrer quand même, tout de suite.
//!
//! Des données publiques, bornées ; la clé de stockage traverse les versions : elle ne se renomme pas.

use serde::{Deserialize, Serialize};

use super::face::AbsentFace;
use crate::context::CoreContext;

const STORAGE_KEY: &str = "tentacle_absent_titles";
/// Les derniers retenus ; au-delà, le plus ancien sort.
const MOST: usize = 600;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Kept {
    pub face: AbsentFace,
    /// Gardé depuis cet appareil, à cette heure (millisecondes UTC).
    pub added_at: Option<i64>,
}

/// La mémoire, lue une fois du stockage, le plus récent en dernier.
#[derive(Default)]
struct Memory(Option<Vec<Kept>>);

/// Pose ces titres, les plus récents en dernier ; un titre déjà retenu garde ce que le nouveau ne sait pas. PUR.
fn with(mut kept: Vec<Kept>, fresh: Vec<Kept>) -> Vec<Kept> {
    for one in fresh {
        let before = kept
            .iter()
            .position(|known| known.face.key == one.face.key)
            .map(|at| kept.remove(at));
        kept.push(match before {
            Some(before) => Kept {
                added_at: one.added_at.or(before.added_at),
                face: one.face.completed_by(&before.face),
            },
            None => one,
        });
    }
    let extra = kept.len().saturating_sub(MOST);
    kept.drain(..extra);
    kept
}

pub async fn all(context: &CoreContext) -> Vec<Kept> {
    if let Some(kept) = context.read_state(|memory: &Memory| memory.0.clone()) {
        return kept;
    }
    let stored: Option<Vec<Kept>> = context.services.store.get_json(STORAGE_KEY).await.ok().flatten();
    let kept = stored.unwrap_or_default();
    context.with_state(|memory: &mut Memory| memory.0.get_or_insert(kept).clone())
}

/// Retient ces titres ; rien ne s'écrit s'ils n'apprennent rien.
pub async fn remember(context: &CoreContext, fresh: Vec<Kept>) {
    let before = all(context).await;
    let kept = with(before.clone(), fresh);
    if kept == before {
        return;
    }
    context.with_state(|memory: &mut Memory| memory.0 = Some(kept.clone()));
    let _ = context.services.store.set_json(STORAGE_KEY, &kept).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(key: &str, title: &str, added_at: Option<i64>) -> Kept {
        Kept {
            face: AbsentFace {
                key: key.into(),
                title: title.into(),
                ..AbsentFace::default()
            },
            added_at,
        }
    }

    #[test]
    fn a_title_seen_again_moves_to_the_end_and_loses_nothing() {
        let first = with(
            Vec::new(),
            vec![kept("movie:1", "Un", Some(7)), kept("movie:2", "Deux", None)],
        );
        let again = with(first, vec![kept("movie:1", "", None)]);
        let said: Vec<_> = again
            .iter()
            .map(|one| (one.face.key.as_str(), one.face.title.as_str(), one.added_at))
            .collect();
        assert_eq!(said, [("movie:2", "Deux", None), ("movie:1", "Un", Some(7))]);
    }

    #[test]
    fn the_oldest_leaves_first() {
        let many = (0..MOST + 5)
            .map(|id| kept(&format!("movie:{id}"), "x", None))
            .collect();
        let held = with(Vec::new(), many);
        assert_eq!((held.len(), held[0].face.key.as_str()), (MOST, "movie:5"));
    }
}
