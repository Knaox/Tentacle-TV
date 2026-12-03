//! Ce que les séances ont ENCORE À DIRE au moteur : les rapports de lecture qui attendent de partir
//! (la dernière position puis l'arrêt — c'est elle que Jellyfin garde pour la reprise) et la
//! progression d'un titre lu sur le disque. Leur remise vit avec l'app, pas avec la séance ; la
//! SORTIE de l'app l'attend (`tentacle-gpui-shell/src/exit.rs`) : sortir avant, c'est perdre la
//! position de reprise.

use std::cell::Cell;
use std::future::Future;

use gpui::App;

thread_local! {
    /// Les remises en cours (fil de l'interface : elles y sont lancées et s'y achèvent).
    static OPEN: Cell<usize> = const { Cell::new(0) };
}

/// Une remise en cours, de sa naissance à sa fin (ou à son abandon : la tâche lâchée la rend).
pub(super) struct Telling(());

impl Telling {
    pub(super) fn begin() -> Self {
        OPEN.with(|open| open.set(open.get() + 1));
        Self(())
    }
}

impl Drop for Telling {
    fn drop(&mut self) {
        OPEN.with(|open| open.set(open.get().saturating_sub(1)));
    }
}

/// Lance une remise qui vit avec l'app ; elle compte dès MAINTENANT (avant son premier tour).
pub(super) fn spawn(cx: &mut App, work: impl Future<Output = ()> + 'static) {
    let telling = Telling::begin();
    cx.spawn(async move |_| {
        let _telling = telling;
        work.await;
    })
    .detach();
}

/// Reste-t-il quelque chose à dire au moteur ?
pub fn has_pending() -> bool {
    OPEN.with(Cell::get) > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_is_pending_from_its_start_to_its_end() {
        assert!(!has_pending());
        let (first, second) = (Telling::begin(), Telling::begin());
        assert!(has_pending());
        drop(first);
        assert!(has_pending(), "la seconde remise court encore");
        drop(second);
        assert!(!has_pending());
    }
}
