//! LE COMPTE QUE CE PROCESSUS A OUVERT — la seule dispense du code PIN sur
//! « Qui regarde ? » (S-02, audit de sécurité du 14/11).
//!
//! Rechoisir le compte déjà ouvert referme l'écran sans son code : on y est.
//! Mais « déjà ouvert » ne vaut que si CE processus l'a ouvert (connexion,
//! choix sur « Qui regarde ? ») : une session RELUE du stockage au démarrage
//! n'a rien prouvé — sur un appareil partagé, le code du dernier profil doit
//! servir précisément au redémarrage. Le serveur fait de même : il vérifie le
//! code à CHAQUE choix (`familyPicker.ts` › `checkProfilePin`).
//!
//! En mémoire du cœur seulement (`context.states`) : jamais gardé.

use super::model::AccountRef;
use crate::context::CoreContext;

/// La clé du compte ouvert par ce processus, s'il y en a un.
#[derive(Default)]
pub struct OpenedHere(Option<String>);

/// Ce compte vient d'être ouvert ICI (connexion aboutie, choix réussi).
pub fn mark_opened_here(context: &CoreContext, account: &AccountRef) {
    context.with_state(|opened: &mut OpenedHere| opened.0 = Some(account.key()));
}

/// Ce processus a-t-il ouvert ce compte lui-même ?
pub fn was_opened_here(context: &CoreContext, account: &AccountRef) -> bool {
    context.read_state(|opened: &OpenedHere| opened.0.as_deref() == Some(account.key().as_str()))
}

/// Le compte en cours a changé (ou plus aucun) : la dispense ne suit pas.
pub fn keep_only_active(context: &CoreContext, active: Option<&AccountRef>) {
    context.with_state(|opened: &mut OpenedHere| {
        if opened.0.as_deref() != active.map(AccountRef::key).as_deref() {
            opened.0 = None;
        }
    });
}
