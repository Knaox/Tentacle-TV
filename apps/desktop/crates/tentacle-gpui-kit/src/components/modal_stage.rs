//! Une modale sous une SCÈNE plein cadre (05/12/2026, demande de Damien : la bande-annonce ouverte
//! depuis la feuille de détail d'une vue d'extension passait SOUS cette feuille). Une scène (`Chrome::Stage` : le lecteur,
//! la bande-annonce) occupe toute la fenêtre, sa vidéo SOUS la vue — une modale ouverte AVANT elle,
//! sur une page, la couvrait. La règle, commune aux trois systèmes et à toute modale : ouverte hors
//! d'une scène, elle est SUSPENDUE tant qu'une scène occupe la fenêtre — ni dessinée, ni au clavier
//! —, puis rendue telle quelle, son focus avec, quand la scène se ferme. Une modale ouverte SUR la
//! scène (un choix du lecteur) s'y montre.
use gpui::{App, Window};

use super::Modals;
use crate::route::{self, Chrome};

/// La fenêtre est-elle sur une scène plein cadre ?
pub(super) fn on_stage(cx: &App) -> bool {
    route::chrome(cx) == Chrome::Stage
}

/// Une modale ouverte sur une scène (`opened_on_stage`) ou non se montre-t-elle sur la page `now` ?
pub(super) fn shown(opened_on_stage: bool, now: Chrome) -> bool {
    opened_on_stage || now != Chrome::Stage
}

/// La scène s'est fermée sur des modales suspendues : celle du dessus reprend le focus (Échap la
/// ferme de nouveau) — la scène l'avait pris.
pub(super) fn resume_focus(now: Chrome, window: &mut Window, cx: &mut App) {
    let modals = cx.global_mut::<Modals>();
    let suspended = modals.stack.iter().any(|open| !shown(open.on_stage, now));
    if !std::mem::replace(&mut modals.suspended, suspended) || suspended {
        return;
    }
    if let Some(focus) = modals.stack.last().map(|open| open.focus.clone()) {
        window.defer(cx, move |window, cx| window.focus(&focus, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_modal_waits_under_a_stage_and_comes_back() {
        // La feuille d'une page : cachée sous le lecteur ou la bande-annonce, montrée ailleurs.
        assert!(!shown(false, Chrome::Stage));
        assert!(shown(false, Chrome::Shell));
        assert!(shown(false, Chrome::Bare));
        // Un choix ouvert SUR la scène s'y montre.
        assert!(shown(true, Chrome::Stage));
        assert!(shown(true, Chrome::Shell));
    }
}
