//! CE QUE LE SERVEUR ANNONCE AU COMPTE par son canal — les rangées à rafraîchir, une notification, un droit changé au bureau, la
//! Famille qui bouge, un réglage enregistré sur un autre appareil —, et le RATTRAPAGE après une coupure : ce qui s'est dit
//! pendant l'absence est perdu, ce qui a pu bouger se relit.
//!
//! Portage de `useRightsLive`, `useFamilyLive`, `usePreferencesLive`, `useNotificationsLive` (api-client). Aucun écran n'est
//! nommé ici : l'annonce devient ce qui se périme (`freshness`), et les pages qui le montrent se relisent.

use serde_json::Value;

use super::relay::carousel_query_keys;
use crate::accounts::access::held;
use crate::context::CoreContext;
use crate::door::Event;
use crate::family::FamilyEvent;
use crate::freshness::{Subject, stale};
use crate::library::LibraryEvent;
use crate::library::remote::{cards, libraries_memo};

/// Ce qu'une notification fraîche périme : la cloche, les tickets, la fiche d'un ticket
/// (`NOTIFICATION_LIVE_KEYS`, `packages/api-client/src/hooks/useNotificationsLive.ts`).
const NOTIFICATION_LIVE_KEYS: [&str; 3] = ["notifications", "tickets", "ticket"];
/// Les rangées d'un compte : ce qu'une coupure a pu faire manquer.
const ROWS: [&str; 5] = [
    "continue_watching",
    "recently_added",
    "watched",
    "watchlist",
    "favorites",
];

fn say_rows(context: &CoreContext, carousels: &[&str], query_keys: Vec<Vec<String>>) {
    context.events.emit(&Event::Library(LibraryEvent::HomeUpdate {
        user_id: context.session.user_id(),
        query_keys,
        carousels: carousels.iter().map(|carousel| (*carousel).to_owned()).collect(),
    }));
}

fn refresh_rows(context: &CoreContext, carousels: &[&str]) {
    // Les listes de séries gardées pour les cartes ne valent plus.
    if carousels.iter().any(|row| matches!(*row, "watchlist" | "favorites")) {
        cards::forget_lists(context);
    }
    // Un ajout : la liste des bibliothèques et leurs comptes se reliront (`useHomeWebSocket`).
    if carousels.contains(&"recently_added") {
        libraries_memo::forget(context);
    }
    let keys = carousels.iter().flat_map(|carousel| carousel_query_keys(carousel));
    say_rows(context, carousels, keys.collect());
}

/// Une notification vient d'être écrite pour ce compte (un ticket a bougé, une invitation…) : la cloche et les tickets relisent.
fn refresh_bell(context: &CoreContext) {
    let keys = NOTIFICATION_LIVE_KEYS.iter().map(|key| vec![(*key).to_owned()]);
    say_rows(context, &["notifications"], keys.collect());
}

/// Les droits du compte (ou du profil ouvert) ont changé : ce qui se montre se relit, le reste s'OUBLIE — un retour en arrière ne
/// remontre pas une liste d'avant —, et le serveur rejuge les titres gardés sur l'appareil.
fn rights_changed(context: &CoreContext) {
    refresh_rows(context, &ROWS);
    stale::say_rights(context);
    let task = context.clone();
    context.tasks.spawn(async move {
        let _ = crate::offline::runtime::verdicts::judge(&task).await;
    });
}

fn family_changed(context: &CoreContext) {
    stale::say_changed(context, &[Subject::Family, Subject::Rights, Subject::Avatars]);
    context.events.emit(&Event::Family(FamilyEvent::Changed));
}

/// Un réglage du compte enregistré sur un autre appareil : `scope`, le bloc qui a changé.
fn preference_changed(context: &CoreContext, scope: &str) {
    match scope {
        "home-layout" => stale::say_changed(context, &[Subject::Home]),
        // Ils changent les rangées elles-mêmes.
        "reco-settings" => stale::say_changed(
            context,
            &[Subject::Preferences, Subject::Recommendations, Subject::Home],
        ),
        _ => stale::say_changed(context, &[Subject::Preferences]),
    }
    if scope == "still-watching" {
        sync_still_watching(context);
    }
}

/// « Vous regardez encore ? » vit dans la copie de l'appareil : elle s'aligne sur le compte.
fn sync_still_watching(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move {
        crate::playback::still_watching::sync_still_watching(&task, true).await;
    });
}

/// Un message du canal ; les autres (salle, musique, télécommande) ont leur lecteur.
pub(super) fn on_message(context: &CoreContext, kind: &str, message: &Value) {
    let text = |name: &str| message.get(name).and_then(Value::as_str);
    match kind {
        "home:update" => {
            if let Some(carousel) = text("carousel") {
                refresh_rows(context, &[carousel]);
            }
        }
        "notifications:update" => refresh_bell(context),
        "rights:changed" => rights_changed(context),
        "family:update" => family_changed(context),
        "preferences:update" => preference_changed(context, text("scope").unwrap_or_default()),
        "account:access" => held::told(context, message),
        _ => {}
    }
}

/// Le canal du serveur s'est rouvert. `alone` : il était tombé de lui-même, l'app devant — les rangées ont pu bouger aussi ; au
/// retour d'arrière-plan, les écrans se relisent déjà.
pub(super) fn catch_up(context: &CoreContext, alone: bool) {
    if alone {
        refresh_rows(context, &ROWS);
    }
    refresh_bell(context);
    family_changed(context);
    for scope in ["home-layout", "reco-settings", "still-watching"] {
        preference_changed(context, scope);
    }
}

/// La socket du compte chez Jellyfin s'est rouverte après être tombée d'elle-même.
pub(super) fn catch_up_direct(context: &CoreContext) {
    refresh_rows(context, &ROWS);
}

#[cfg(test)]
#[path = "announcements_tests.rs"]
mod tests;
