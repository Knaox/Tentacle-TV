//! LA DERNIÈRE COLONNE CONNUE : les destinations telles que le moteur les a rendues, gardées sur l'appareil
//! pour le prochain lancement. Sans elle, les bibliothèques n'arrivent qu'avec la réponse du serveur — un
//! demi-second chez soi, bien plus de loin — dans une colonne déjà affichée.
//!
//! Des noms de bibliothèques, rien de secret ; par serveur ET par compte (un autre compte n'en lit rien) ;
//! effacée à la déconnexion. La réponse fraîche la remplace, et l'écrit.
use std::cell::RefCell;

use gpui::App;
use serde::{Deserialize, Serialize};
use tentacle_client::NavBarView;
use tentacle_gpui_kit::{connectivity, device, session};

/// Jamais renommée.
const KEY: &str = "tentacle_column_last";

#[derive(Serialize, Deserialize)]
struct Kept {
    owner: String,
    bar: NavBarView,
}

thread_local! {
    /// Ce qui est écrit : la même colonne ne se réécrit pas à chaque rendu.
    static WRITTEN: RefCell<Option<(String, NavBarView)>> = const { RefCell::new(None) };
}

fn owner(cx: &App) -> Option<String> {
    session::view(cx).map(|view| format!("{}|{}", view.server_url, view.user_id))
}

/// La colonne gardée, si elle est à ce compte. PUR, testé.
fn kept_for(raw: &str, owner: &str) -> Option<NavBarView> {
    let kept: Kept = serde_json::from_str(raw).ok()?;
    (kept.owner == owner).then_some(kept.bar)
}

pub(super) fn read(cx: &App) -> Option<NavBarView> {
    kept_for(&device::get(KEY, cx)?, &owner(cx)?)
}

/// Garde la colonne affichée ; hors ligne, ce n'est pas celle du serveur.
pub(super) fn write(bar: &NavBarView, cx: &App) {
    let Some(owner) = owner(cx).filter(|_| !connectivity::offline(cx)) else {
        return;
    };
    let known = WRITTEN.with_borrow(|written| written.as_ref().is_some_and(|(who, what)| *who == owner && what == bar));
    if known {
        return;
    }
    WRITTEN.set(Some((owner.clone(), bar.clone())));
    if kept_for(&device::get(KEY, cx).unwrap_or_default(), &owner).as_ref() == Some(bar) {
        return;
    }
    let kept = Kept {
        owner,
        bar: bar.clone(),
    };
    if let Ok(text) = serde_json::to_string(&kept) {
        device::set(KEY, &text, cx);
    }
}

/// Le compte s'en va : sa colonne aussi.
pub(crate) fn forget(cx: &App) {
    WRITTEN.set(None);
    device::remove(KEY, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_is_read_back_by_its_own_account_only() {
        let bar = NavBarView {
            bar: vec!["home".into(), "lib-a".into()],
            libraries: Vec::new(),
            lists: Vec::new(),
        };
        let kept = Kept {
            owner: "https://serveur.test|moi".into(),
            bar: bar.clone(),
        };
        let raw = serde_json::to_string(&kept).expect("un document");
        assert_eq!(kept_for(&raw, "https://serveur.test|moi"), Some(bar));
        assert_eq!(kept_for(&raw, "https://serveur.test|autre"), None);
        assert_eq!(kept_for("{abîmé", "https://serveur.test|moi"), None);
    }
}
