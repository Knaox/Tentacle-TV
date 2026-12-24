//! Un serveur qui REFUSE de dire ses profils à cette session (un appareil jumelé : 403) ne laisse aucun
//! miroir : à chaque lancement l'app attendait ce même refus derrière « Chargement des profils… » — un
//! aller-retour et plus, à vide. Le refus se retient, par serveur et par compte : l'app s'ouvre tout de
//! suite, la question reste posée en fond (`launch::watch_late`) et s'impose encore si le serveur change
//! d'avis. Seul un refus DÉFINITIF compte ; une panne ne dit rien de la famille.
use gpui::App;
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::{device, session};

/// Jamais renommée.
const KEY: &str = "tentacle_profile_launch_refused";
/// Le code du moteur pour un 403 (`session/tentacle.rs`).
const FORBIDDEN: &str = "server_forbidden";

fn owner(cx: &App) -> Option<String> {
    session::view(cx).map(|view| format!("{}|{}", view.server_url, view.user_id))
}

/// Ce serveur a-t-il refusé, au dernier lancement, de dire les profils de ce compte ?
pub(super) fn known(cx: &App) -> bool {
    owner(cx).is_some_and(|owner| device::get(KEY, cx).as_deref() == Some(owner.as_str()))
}

/// Ce que ce refus change à la retenue ; `None` : rien. PUR, testé.
fn after(refused: Option<&Refused>) -> Option<bool> {
    match refused {
        None => Some(false),
        Some(refused) if refused.code == FORBIDDEN => Some(true),
        Some(_) => None,
    }
}

/// La réponse du serveur à la question de l'ouverture : son refus se retient, une liste l'efface.
pub(super) fn heard(refused: Option<&Refused>, cx: &App) {
    match after(refused) {
        Some(true) if !known(cx) => {
            if let Some(owner) = owner(cx) {
                device::set(KEY, &owner, cx);
            }
        }
        Some(false) if known(cx) => device::remove(KEY, cx),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_refusal_for_good_is_remembered() {
        assert_eq!(after(Some(&Refused::new("server_forbidden"))), Some(true));
        // Une panne, un délai : la prochaine ouverture attend encore la vraie réponse.
        assert_eq!(after(Some(&Refused::new("server_unavailable"))), None);
        assert_eq!(after(Some(&Refused::new("timeout"))), None);
        assert_eq!(after(None), Some(false));
    }
}
