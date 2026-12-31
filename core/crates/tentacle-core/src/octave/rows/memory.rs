//! CE QUE L'EXTENSION VIENT DE RENDRE, gardé un moment : quand la bibliothèque change (un titre importé arrive), la page
//! montrée se relit pour reconnaître ce qu'elle a désormais. L'extension, elle, n'a rien de neuf à dire : une recherche ne
//! se relance pas chez elle à chaque titre arrivé.

use std::collections::VecDeque;

use serde_json::Value;

use crate::context::CoreContext;

/// Au plus, les plus anciennes d'abord oubliées : une page, sa voisine, une recherche et ses seize pages.
const KEPT: usize = 24;
/// Au-delà, une page restée ouverte la redemande.
const KEPT_MS: i64 = 30 * 60_000;

struct Kept {
    name: String,
    answer: Value,
    at: i64,
    /// L'état de la bibliothèque quand cette réponse a servi pour la dernière fois.
    library: u64,
}

#[derive(Default)]
struct RowsMemory {
    kept: VecDeque<Kept>,
    /// Avance à chaque changement de la bibliothèque.
    library: u64,
}

/// La réponse gardée, si la bibliothèque a bougé depuis qu'elle a servi ; sinon rien : une relecture ordinaire la redemande.
pub(super) fn again(context: &CoreContext, name: &str) -> Option<Value> {
    let now = context.now_ms();
    context.with_state(|memory: &mut RowsMemory| {
        let library = memory.library;
        let kept = memory.kept.iter_mut().find(|kept| kept.name == name)?;
        if kept.library == library || !(0..KEPT_MS).contains(&(now - kept.at)) {
            return None;
        }
        kept.library = library;
        Some(kept.answer.clone())
    })
}

pub(super) fn keep(context: &CoreContext, name: String, answer: &Value) {
    let at = context.now_ms();
    let answer = answer.clone();
    context.with_state(|memory: &mut RowsMemory| {
        let library = memory.library;
        memory.kept.retain(|kept| kept.name != name);
        memory.kept.push_back(Kept {
            name,
            answer,
            at,
            library,
        });
        while memory.kept.len() > KEPT {
            memory.kept.pop_front();
        }
    });
}

/// La bibliothèque a changé : ce qui est montré d'ailleurs se reconnaît de nouveau.
pub(crate) fn library_moved(context: &CoreContext) {
    context.with_state(|memory: &mut RowsMemory| memory.library += 1);
}

/// L'état de la bibliothèque : il change quand elle change.
pub(super) fn library_mark(context: &CoreContext) -> u64 {
    context.read_state(|memory: &RowsMemory| memory.library)
}

/// Une autre séance.
pub(crate) fn forget(context: &CoreContext) {
    context.with_state(|memory: &mut RowsMemory| *memory = RowsMemory::default());
}
