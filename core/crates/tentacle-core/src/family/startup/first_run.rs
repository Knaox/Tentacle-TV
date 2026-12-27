//! LE PREMIER LANCEMENT d'un profil sur cet appareil : son code, son accueil, sa photo — chaque étape
//! seulement si elle est due, une fois par profil et par appareil. « Reproposer » du serveur le rouvre.
//! Hors ligne, rien n'est montré ni marqué : il reviendra. Pendant de `shared/firstRun`.
//!
//! ⚠️ Clé traversée par une chaîne : jamais renommée.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::super::picker_mirror::kept_listing;
use super::super::pin_reminder::FAMILY_PIN_HINT;
use super::super::prompts_reset::{PROMPTS_RESET_SEEN_KEY, honor_prompts_reset};
use super::super::rules::{fold_user_id, same_user_id};
use super::super::server::pin_proposal;
use super::super::who::offer_here;
use super::subject::{Subject, keep, list, photo_due, subject};
use crate::accounts::avatars::{AVATAR_INVITE_SEEN_KEY, with_subject_invited, without_subject_invited};
use crate::accounts::set_account_hint;
use crate::context::CoreContext;
use crate::door::Refusal;

/// `["<serveur>|<profil>", …]` : ceux qui l'ont vu ici.
pub const FIRST_RUN_SEEN_KEY: &str = "tentacle_first_run_seen";

/// Une étape, dans l'ordre où elles se montrent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FirstRunStep {
    PinSetup,
    HomeRows,
    PhotoSetup,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FirstRun {
    /// Le profil de la session ; rien : personne.
    pub subject_id: Option<String>,
    /// Vide : rien à montrer (déjà vu, hors ligne, aucune étape due).
    pub steps: Vec<FirstRunStep>,
}

/// La galerie s'ouvre-t-elle d'elle-même ? `again_ms` : trop tôt pour le dire, à redemander dans ce délai.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvatarInvitationTurn {
    pub show: bool,
    #[ts(type = "number | null")]
    pub again_ms: Option<i64>,
}

/// Ce qui a déjà été proposé pendant CE lancement : jamais deux fois la même question.
#[derive(Default)]
pub(super) struct Covered {
    pub(super) pin: bool,
    pub(super) photo: bool,
}

/// `<serveur>|<profil>`, comme l'app l'a toujours écrit.
pub fn first_run_key(server_url: &str, subject_id: &str) -> String {
    format!(
        "{}|{}",
        server_url.trim_end_matches('/').to_lowercase(),
        fold_user_id(subject_id)
    )
}

/// Ce qu'on sait, étape par étape.
pub struct FirstRunFacts {
    pub seen: bool,
    pub pin: bool,
    pub home: bool,
    pub photo: bool,
}

/// Les étapes dues. Règle PURE.
pub fn first_run_steps(facts: &FirstRunFacts) -> Vec<FirstRunStep> {
    if facts.seen {
        return Vec::new();
    }
    [
        (facts.pin, FirstRunStep::PinSetup),
        (facts.home, FirstRunStep::HomeRows),
        (facts.photo, FirstRunStep::PhotoSetup),
    ]
    .into_iter()
    .filter_map(|(due, step)| due.then_some(step))
    .collect()
}

/// « Reproposer le code PIN et la photo » : la demande du serveur pour CE profil, honorée une fois ici.
async fn honor_reset(context: &CoreContext, subject: &Subject) -> bool {
    let _ = offer_here(context).await;
    let listing = kept_listing(context).await.unwrap_or_default();
    let profiles = listing
        .get("profiles")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let asked_at = profiles
        .iter()
        .find(|profile| {
            let id = profile.get("userId").and_then(Value::as_str);
            id.is_some_and(|id| same_user_id(id, &subject.id))
        })
        .and_then(|profile| profile.get("promptsResetAt")?.as_str().map(str::to_owned));
    let store = &context.services.store;
    let stored = store.get(PROMPTS_RESET_SEEN_KEY).await.ok().flatten();
    let honored = honor_prompts_reset(stored.as_deref(), Some(&subject.id), asked_at.as_deref());
    if let Some(text) = &honored.stored {
        let _ = store.set(PROMPTS_RESET_SEEN_KEY, text).await;
    }
    if honored.due {
        let seen = list(context, FIRST_RUN_SEEN_KEY).await;
        let others = seen.into_iter().filter(|key| *key != subject.key).collect();
        keep(context, FIRST_RUN_SEEN_KEY, others).await;
        let invited = list(context, AVATAR_INVITE_SEEN_KEY).await;
        keep(
            context,
            AVATAR_INVITE_SEEN_KEY,
            without_subject_invited(&invited, &subject.id),
        )
        .await;
    }
    honored.due
}

/// Son code est-il à proposer ? « Reproposer » l'emporte sur le « Passer » d'hier, jamais sur un code posé.
async fn pin_due(context: &CoreContext, subject: &Subject, reset: bool) -> bool {
    if subject.profile || subject.direct || context.read_state(|covered: &Covered| covered.pin) {
        return false;
    }
    match pin_proposal(context).await {
        Ok(reminder) if reset => reminder.card,
        Ok(reminder) => reminder.startup,
        Err(_) => false,
    }
}

async fn home_ready(context: &CoreContext) -> bool {
    let intent = crate::accounts::home_rows::HomeRowsIntent::HomeRowsEditor { lang: String::new() };
    crate::accounts::home_rows::handle_home_rows(context, intent)
        .await
        .is_ok()
}

pub async fn first_run(context: &CoreContext) -> FirstRun {
    let Some(subject) = subject(context).await else {
        return FirstRun::default();
    };
    let nothing = |id: String| FirstRun {
        subject_id: Some(id),
        steps: Vec::new(),
    };
    if crate::connectivity::offline_now(context) {
        return nothing(subject.id);
    }
    let reset = !subject.direct && honor_reset(context, &subject).await;
    if list(context, FIRST_RUN_SEEN_KEY).await.contains(&subject.key) {
        return nothing(subject.id);
    }
    let facts = FirstRunFacts {
        seen: false,
        pin: pin_due(context, &subject, reset).await,
        home: home_ready(context).await,
        photo: photo_due(context, &subject).await,
    };
    FirstRun {
        steps: first_run_steps(&facts),
        subject_id: Some(subject.id),
    }
}

/// Une étape a eu sa réponse. `skipped` : « Passer » — pour le code, le rappel du COMPTE se tait.
pub async fn step_done(context: &CoreContext, step: FirstRunStep, skipped: bool) -> Result<(), Refusal> {
    match step {
        FirstRunStep::PinSetup => {
            context.with_state(|covered: &mut Covered| covered.pin = true);
            if skipped {
                set_account_hint(context, FAMILY_PIN_HINT, true, None).await?;
            }
        }
        FirstRunStep::HomeRows => {}
        FirstRunStep::PhotoSetup => invited(context).await,
    }
    Ok(())
}

/// Le profil a vu son premier lancement ici.
pub async fn done(context: &CoreContext) {
    let Some(subject) = subject(context).await else { return };
    let mut seen = list(context, FIRST_RUN_SEEN_KEY).await;
    if !seen.contains(&subject.key) {
        seen.push(subject.key);
        keep(context, FIRST_RUN_SEEN_KEY, seen).await;
    }
}

/// Invité à choisir un personnage : fermer, choisir ou importer, c'est pareil.
pub async fn invited(context: &CoreContext) {
    context.with_state(|covered: &mut Covered| covered.photo = true);
    if let Some(subject) = subject(context).await {
        let invited = list(context, AVATAR_INVITE_SEEN_KEY).await;
        keep(
            context,
            AVATAR_INVITE_SEEN_KEY,
            with_subject_invited(&invited, &subject.id),
        )
        .await;
    }
}

/// Le temps qu'un accueil prêt doit être resté sous les yeux avant qu'on y pose quoi que ce soit.
pub const HOME_SEEN_MS: i64 = 6_000;

/// La galerie s'ouvre-t-elle d'elle-même maintenant ? Jamais avant qu'on ait VU l'accueil.
pub async fn avatar_invitation(context: &CoreContext, home_seen_ms: i64) -> AvatarInvitationTurn {
    let left = HOME_SEEN_MS - home_seen_ms;
    if left > 0 {
        return AvatarInvitationTurn {
            show: false,
            again_ms: Some(left),
        };
    }
    let show = match subject(context).await {
        Some(subject) => photo_due(context, &subject).await,
        None => false,
    };
    AvatarInvitationTurn { show, again_ms: None }
}

/// « Posez votre code PIN », au démarrage : pas si le premier lancement vient de le proposer.
pub async fn pin_window(context: &CoreContext) -> bool {
    match subject(context).await {
        Some(subject) if !crate::connectivity::offline_now(context) => pin_due(context, &subject, false).await,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_steps_that_are_due_and_never_twice() {
        let facts = |seen| FirstRunFacts {
            seen,
            pin: false,
            home: true,
            photo: true,
        };
        assert_eq!(
            first_run_steps(&facts(false)),
            [FirstRunStep::HomeRows, FirstRunStep::PhotoSetup]
        );
        assert!(first_run_steps(&facts(true)).is_empty());
    }

    #[test]
    fn the_memory_keeps_the_key_the_app_always_wrote() {
        assert_eq!(
            first_run_key("https://TV.exemple.fr/", "AB-cd"),
            "https://tv.exemple.fr|abcd"
        );
    }
}
