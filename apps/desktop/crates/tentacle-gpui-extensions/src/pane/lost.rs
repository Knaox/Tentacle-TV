//! UNE VUE QUI NE SE LIT PLUS : la dernière reste à l'écran et se redemande ; ce que le compte n'a plus s'en va.
use std::time::Duration;

use gpui::Context;
use tentacle_client::{VIEW_EVICTED, VIEW_NOT_WATCHED};

use super::{Pane, PaneKind};
use crate::cache;

/// Une vue perdue (`viewLost`) se redemande après ce délai.
const LOST_RETRY: Duration = Duration::from_secs(5);

/// La vue n'est plus à ce compte (son droit lui a été retiré), ou l'emplacement n'a plus rien à dire : ce qu'on en gardait
/// ne se montre plus. Ailleurs, « introuvable » peut n'être qu'un serveur qui redémarre. PUR, testé.
fn withdrawn(kind: PaneKind, code: &str) -> bool {
    code == "view_forbidden" || (kind == PaneKind::Slot && matches!(code, "view_not_found" | "view_invalid"))
}

impl Pane {
    /// Redevenu le dessus de sa pile : un volet dont la surveillance s'est perdue pendant qu'il était caché s'y
    /// ré-abonne.
    pub(crate) fn resume_if_orphan(&mut self, cx: &mut Context<Self>) {
        if self.handle.is_none() && self.stale && self.doc.is_some() {
            self.watch(cx);
        }
    }

    /// La vue ne se lit plus : la dernière reste, on redemande après un délai (le moteur ne
    /// reprogramme rien après un refus). Seul un volet VIDE dit le refus ; une vue que ce compte n'a plus s'en va.
    pub(super) fn lost(&mut self, code: &str, cx: &mut Context<Self>) {
        if withdrawn(self.kind, code) {
            cache::forget(cx, &self.address);
            self.doc = None;
        }
        // La surveillance n'est plus (lâchée à la borne du moteur, ou disparue) : le volet n'a plus de numéro, et
        // la redemande plus bas le ré-abonne (`reload` sans numéro = `watch`) — s'il est le dessus de sa pile ; un
        // volet caché le fera quand la pile le redécouvre (`resume_if_orphan`).
        if code == VIEW_EVICTED || code == VIEW_NOT_WATCHED {
            self.handle = None;
        }
        if self.doc.is_none() {
            self.failed = Some(code.to_owned());
            cx.notify();
            return;
        }
        self.stale = true;
        cx.notify();
        let serial = self.watch_serial;
        cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(LOST_RETRY).await;
            let _ = pane.update(cx, |pane, cx| {
                if pane.stale && serial == pane.watch_serial && (pane.handle.is_some() || pane.is_top(cx)) {
                    pane.reload(false, cx);
                }
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_leaves_the_screen_only_when_it_is_no_longer_ours() {
        assert!(withdrawn(PaneKind::Page, "view_forbidden"));
        assert!(!withdrawn(PaneKind::Page, "view_not_found"), "un serveur qui redémarre");
        assert!(!withdrawn(PaneKind::Page, "server_unavailable"));
        // Un emplacement qui n'a plus rien à dire ne garde pas la vue d'hier.
        assert!(withdrawn(PaneKind::Slot, "view_not_found"));
        assert!(!withdrawn(PaneKind::Slot, "unreachable"));
    }
}
