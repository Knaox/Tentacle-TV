//! Le mode direct par la PORTE. Le cœur tient lui-même le document des
//! comptes (`tentacle_device_accounts`, stockage de l'app), range le secret de
//! chaque compte au COFFRE de la plateforme, et fait du compte choisi la
//! session en cours. Un client ne voit ni jeton ni empreinte de code PIN :
//! seulement « Qui regarde ? », quoi montrer à l'ouverture, et le refus s'il y en a un.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::door_actions::{self as actions, Step, load, save};
use super::family_tiles::{AbsentOpening, absent_opening, device_families};
use super::forget_all::forget_all;
use super::local_pin::{PinHasher, set_local_pin};
use super::model::AccountRef;
use super::opened_here::keep_only_active;
use super::people;
use super::picker::{DirectLaunch, DirectPicker, direct_launch_with, direct_picker_with, reconnect_candidate};
use super::pin_sync::{pull_pins, push_pin};
use super::roster::leave_account;
use super::servers::{DirectServer, direct_servers};
use super::session_link::release;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::direct::{load_cache, mint_guest};
use crate::family::profile_refusal::ProfileRefusal;
use crate::session::direct_gate;

/// Le code PIN local n'est pas disponible dans ce cœur (aucune empreinte
/// fournie) : poser un code, ou ouvrir un compte qui en a un, est refusé.
pub const REFUSAL_LOCAL_PIN_UNAVAILABLE: &str = "accounts_local_pin_unavailable";

/// Ce qu'un client demande au mode direct.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DirectAccountsIntent {
    /// Les comptes de l'appareil, « Qui regarde ? », et quoi montrer à l'ouverture.
    DirectState,
    /// Une connexion directe vient de réussir : mémoriser le compte de la
    /// session en cours — et son serveur, avec ce qu'il a dit de lui
    /// (`ServerName`, `Version` de `/System/Info/Public`) si le client le sait.
    DirectRemember {
        #[serde(default)]
        server_name: Option<String>,
        #[serde(default)]
        server_version: Option<String>,
    },
    /// Relire chez Jellyfin le compte en cours (`/Users/Me`) et retenir ce
    /// qu'il en dit aujourd'hui : nom, photo, droit d'administrer.
    DirectRefresh,
    /// Oublier un compte sur cet appareil (son jeton meurt aussi chez Jellyfin).
    DirectForget { account: AccountRef },
    /// Se déconnecter d'un compte : son jeton meurt, sa tuile et son code PIN
    /// local restent — le rouvrir redemande de se connecter.
    DirectSignOut { account: AccountRef },
    /// Oublier un Jellyfin, et tous les comptes que l'appareil y retenait.
    DirectForgetServer { server_id: String },
    /// « Déjumeler cet appareil » : tout oublier — le coffre, le document et la
    /// session d'ABORD, l'adieu à chaque Jellyfin ensuite, sans plus rien écrire.
    DirectForgetAll,
    /// « Changer de profil » : refermer la session en cours.
    DirectLeave,
    /// Réglages › Famille, « Demander qui regarde à l'ouverture » (`useAskAtLaunch`) : éteint
    /// (`remember`), l'appareil retient le compte en cours ; rallumé, il n'en retient plus aucun.
    DirectSetStay { remember: bool },
    /// Choisir un compte sur « Qui regarde ? » : il devient la session en cours.
    DirectOpen {
        account: AccountRef,
        #[serde(default)]
        pin: Option<String>,
        #[serde(default)]
        remember: bool,
    },
    /// Poser, changer ou retirer (`next` absent) le code PIN LOCAL d'un compte.
    DirectSetPin {
        account: AccountRef,
        #[serde(default)]
        next: Option<String>,
        #[serde(default)]
        current: Option<String>,
    },
}

/// De quoi préremplir l'écran de connexion pour un compte déconnecté.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DirectSignInPrompt {
    pub account: AccountRef,
    pub server_url: String,
    pub name: String,
}

/// L'état du mode direct après une intention.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DirectAccountsState {
    /// Le refus, s'il y en a un — ceux du pavé de la Famille (`family.pin*`).
    pub refusal: Option<ProfileRefusal>,
    /// Le compte choisi est déconnecté de cet appareil : montrer l'écran de
    /// connexion, son serveur et son nom déjà remplis.
    pub sign_in: Option<DirectSignInPrompt>,
    pub picker: DirectPicker,
    /// Les Jellyfin que cet appareil connaît, le plus récemment employé d'abord.
    pub servers: Vec<DirectServer>,
    pub launch: DirectLaunch,
    /// Ce cœur sait-il garder un code PIN local ? Faux : l'option ne se montre pas.
    pub local_pin_available: bool,
    /// Plus AUCUN compte connecté sur l'appareil (`launch` = connexion) : celui à qui proposer de
    /// se reconnecter, son serveur et son nom déjà remplis. Rien sinon.
    #[serde(default)]
    pub reconnect: Option<DirectSignInPrompt>,
}

/// Le Jellyfin de la session EN DIRECT en cours ; rien avec un serveur Tentacle, ni sans session.
fn session_server(context: &CoreContext) -> Option<String> {
    let session = context.session.current()?;
    (session.mode == crate::session::SessionMode::Direct)
        .then(|| session.server_id.clone())
        .flatten()
}

/// L'aiguillage du mode direct. `hasher` : l'empreinte des codes PIN, si ce cœur en a une.
pub async fn handle_direct(
    context: &CoreContext,
    intent: DirectAccountsIntent,
    hasher: Option<&dyn PinHasher>,
) -> Result<DirectAccountsState, Refusal> {
    let now = context.now_ms();
    // Sans le direct (H-11) : l'appareil n'a aucun compte à montrer — sa mémoire reste intacte au
    // stockage, rien ne s'y écrit — et tout autre geste du direct est refusé.
    let accounts = if direct_gate::jellyfin_direct() {
        load(context).await?
    } else if matches!(intent, DirectAccountsIntent::DirectState) {
        super::model::DeviceAccounts::default()
    } else {
        return Err(Refusal(direct_gate::REFUSAL_JELLYFIN_DIRECT_OFF));
    };
    let step = match intent {
        DirectAccountsIntent::DirectState => Step::of(accounts),
        DirectAccountsIntent::DirectRemember {
            server_name,
            server_version,
        } => Step::of(actions::remember(context, accounts, server_name, server_version, now).await?),
        DirectAccountsIntent::DirectRefresh => {
            // Le compte en cours relu chez Jellyfin, puis le code PIN de chaque profil (`pin_sync`).
            let mut accounts = actions::refresh(context, accounts).await?;
            if pull_pins(context, &mut accounts).await {
                save(context, &accounts).await?;
            }
            Step::of(accounts)
        }
        DirectAccountsIntent::DirectForget { account } => Step::of(actions::forget(context, accounts, &account).await?),
        DirectAccountsIntent::DirectSignOut { account } => {
            Step::of(actions::sign_out(context, accounts, &account).await?)
        }
        DirectAccountsIntent::DirectForgetServer { server_id } => {
            Step::of(actions::forget_server(context, accounts, &server_id).await?)
        }
        DirectAccountsIntent::DirectForgetAll => Step::of(forget_all(context, accounts).await?),
        DirectAccountsIntent::DirectLeave => {
            let change = leave_account(accounts);
            save(context, &change.accounts).await?;
            if !change.effects.is_empty() {
                release(context).await?;
            }
            Step::of(change.accounts)
        }
        DirectAccountsIntent::DirectSetStay { remember } => {
            let accounts = actions::set_stay(accounts, remember);
            save(context, &accounts).await?;
            Step::of(accounts)
        }
        DirectAccountsIntent::DirectOpen { account, pin, remember } => {
            // Une personne de la famille que l'appareil ne retient pas encore (`family_tiles`).
            let cache = load_cache(context).await?;
            match accounts
                .find(&account)
                .map_or_else(|| absent_opening(&accounts, &cache, &account), |_| None)
            {
                Some(AbsentOpening::SignIn(prompt)) => Step {
                    sign_in: Some(prompt),
                    ..Step::of(accounts)
                },
                // Un invité : son jeton se fabrique ici si un administrateur de Jellyfin y est connecté.
                Some(AbsentOpening::Guest(family)) => {
                    match mint_guest(context, accounts.clone(), &family, &account.user_id).await {
                        Ok(accounts) => {
                            actions::open(context, accounts, &account, pin.as_deref(), remember, hasher, now).await?
                        }
                        Err(_) => Step {
                            refusal: Some(ProfileRefusal::Unavailable),
                            ..Step::of(accounts)
                        },
                    }
                }
                None => actions::open(context, accounts, &account, pin.as_deref(), remember, hasher, now).await?,
            }
        }
        DirectAccountsIntent::DirectSetPin { account, next, current } => {
            let hasher = hasher.ok_or(Refusal(REFUSAL_LOCAL_PIN_UNAVAILABLE))?;
            let change = set_local_pin(accounts, &account, next.as_deref(), current.as_deref(), hasher, now);
            save(context, &change.accounts).await?;
            // Le code suit le profil sur ses autres appareils (au mieux : hors ligne, plus tard).
            if change.outcome.is_ok()
                && let Some(known) = change.accounts.find(&account)
            {
                push_pin(context, known).await;
            }
            Step {
                refusal: change.outcome.err(),
                ..Step::of(change.accounts)
            }
        }
    };
    // Le compte en cours a changé (ou s'est refermé) : la dispense du code ne le suit pas.
    keep_only_active(context, step.accounts.active.as_ref());
    // La Famille sans serveur, d'après la dernière composition gardée : « Qui regarde ? » hors ligne.
    let cache = load_cache(context).await?;
    let families = device_families(&step.accounts, &cache);
    let mut picker = direct_picker_with(&step.accounts, &families, now);
    let absent = picker.profiles.len().saturating_sub(step.accounts.accounts.len());
    // Les photos des AUTRES (déconnectés d'ici, profils de la Famille absents) : celles d'aujourd'hui,
    // lues chez le Jellyfin de la session avec le jeton du compte ouvert (F-17). Sans session : celles
    // qu'on avait retenues.
    if let Some(server_id) = session_server(context) {
        if people::photos_to_refresh(&picker.profiles, &server_id) {
            let known = people::people(context).await;
            people::refresh_photos(&mut picker.profiles, &known, &server_id);
        }
        // La photo que CET appareil vient de poser prime une minute sur l'annuaire, relu avant elle
        // (`accounts::avatars::posted`).
        if let Some(posted) = people::posted_person(context) {
            people::refresh_photos(&mut picker.profiles, &[posted], &server_id);
        }
    }
    Ok(DirectAccountsState {
        refusal: step.refusal,
        sign_in: step.sign_in,
        picker,
        servers: direct_servers(&step.accounts),
        launch: direct_launch_with(&step.accounts, absent, now),
        local_pin_available: hasher.is_some(),
        reconnect: reconnect_candidate(&step.accounts).map(|account| DirectSignInPrompt {
            account: account.reference(),
            server_url: account.server_url.clone(),
            name: account.name.clone(),
        }),
    })
}
