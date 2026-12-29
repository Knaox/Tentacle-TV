//! UNE ADRESSE DIT CE QU'ELLE EST — « Connectez-vous à votre serveur Jellyfin
//! ou Tentacle » (décision de Damien, 13/11 au soir). Le champ unique de la
//! page de connexion (mobile, TV, bureau) : le cœur essaie l'adresse COMME
//! serveur Tentacle (`/api/health`, `session::verify_server`) ET comme Jellyfin
//! (candidats notés, `find::locate_jellyfin`), les deux DE FRONT, et dit ce
//! qu'il a trouvé.
//!
//! - un serveur Tentacle l'emporte (il relaie aussi Jellyfin, et c'est lui que
//!   l'utilisateur a tapé) ;
//! - sinon un Jellyfin, que l'appareil retient alors (proposé la fois suivante) ;
//! - le WEB ne se connecte jamais à un Jellyfin (décision acquise) : il n'essaie
//!   même pas — un Jellyfin y reste une adresse inconnue.
//!
//! Le client ne décide rien : il montre le refus en mots (`tentacleErrorKey`,
//! `jellyfinProblem`) et passe à l'écran que `kind` désigne.

use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::Poll;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::find::{FoundJellyfin, FoundServer, TriedAddress, locate_jellyfin, remember};
use super::words::{Words, address_words};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::Platform;
use crate::session::{ServerCheck, direct_gate, verify_server};

/// Ce qu'est l'adresse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectAddressKind")]
pub enum AddressKind {
    /// Un serveur Tentacle : se connecter par lui (compte, ou jumelage d'une TV).
    Tentacle,
    /// Un Jellyfin : se connecter en DIRECT (Quick Connect, nom et mot de passe).
    Jellyfin,
    /// Ni l'un ni l'autre (ou un Jellyfin là où le direct n'existe pas).
    Unknown,
}

/// Pourquoi un Jellyfin qui a répondu n'est pas retenu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectJellyfinProblem")]
pub struct JellyfinProblem {
    /// `jellyfin_too_old` ou `jellyfin_starting`.
    pub cause: String,
    /// La version qu'il a dite, quand il l'a dite.
    pub version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectIdentified")]
pub struct Identified {
    pub kind: AddressKind,
    /// L'adresse à employer, avec son protocole (`kind` ≠ `unknown`).
    pub url: Option<String>,
    /// Le Jellyfin retenu (`kind` = `jellyfin`).
    pub jellyfin: Option<FoundJellyfin>,
    /// Pourquoi ce n'est pas un serveur Tentacle : la clé i18n (espace `auth`)…
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub tentacle_error_key: Option<crate::wire::FixedStr>,
    /// … et le statut HTTP pour `serverHttpError`.
    pub tentacle_error_status: Option<String>,
    /// Un Jellyfin a répondu mais n'est pas utilisable (trop ancien, en train de démarrer).
    pub jellyfin_problem: Option<JellyfinProblem>,
    /// Rien de trouvé : la cause, dans le vocabulaire du modèle commun des erreurs
    /// (`ProblemCause` : `certificate`, `serverTimeout`, `notTentacle`, `serverError`, `serverUnreachable`).
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub cause: Option<crate::wire::FixedStr>,
    /// Les adresses de Jellyfin essayées (vide sur le web).
    pub tried: Vec<TriedAddress>,
    /// La plus ancienne version de Jellyfin acceptée (« 10.10.0 »).
    pub min_version: String,
    /// La connexion directe à Jellyfin existe-t-elle ICI ? Faux sur le web.
    pub direct_offered: bool,
    /// Rien de trouvé : pourquoi, en phrases à dire l'une après l'autre.
    pub words: Vec<Words>,
}

/// Le direct existe-t-il ici ? Mobile, TV, bureau : s'il est COMPILÉ (`direct_gate`, H-11) ; le
/// web (et le serveur) : jamais. Plateforme inconnue (hôte muet) : on essaie, s'il est compilé.
pub(crate) async fn direct_offered_here(context: &CoreContext) -> bool {
    let built = direct_gate::jellyfin_direct();
    if !built {
        return false;
    }
    let platform: Option<Platform> = context.services.device().await.ok().map(|device| device.platform);
    direct_gate::direct_offered_for(platform, built)
}

/// Mène deux essais de front et rend leurs deux issues.
async fn both<A, B>(first: impl Future<Output = A>, second: impl Future<Output = B>) -> (A, B) {
    let mut first = pin!(first);
    let mut second = pin!(second);
    let (mut a, mut b) = (None, None);
    poll_fn(|cx| {
        if a.is_none()
            && let Poll::Ready(value) = first.as_mut().poll(cx)
        {
            a = Some(value);
        }
        if b.is_none()
            && let Poll::Ready(value) = second.as_mut().poll(cx)
        {
            b = Some(value);
        }
        if a.is_some() && b.is_some() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    match (a, b) {
        (Some(a), Some(b)) => (a, b),
        // `poll_fn` ne rend la main qu'avec les deux.
        _ => unreachable!("les deux essais sont finis"),
    }
}

/// Le premier Jellyfin qui a répondu sans être retenu, et pourquoi.
fn jellyfin_problem(tried: &[TriedAddress]) -> Option<JellyfinProblem> {
    ["jellyfin_too_old", "jellyfin_starting"].iter().find_map(|wanted| {
        tried
            .iter()
            .find(|attempt| attempt.cause.as_deref() == Some(*wanted))
            .map(|attempt| JellyfinProblem {
                cause: (*wanted).to_owned(),
                version: attempt.version.clone(),
            })
    })
}

/// La cause d'un échec, pour les mots de l'écran : un certificat refusé se lit
/// dans les essais HTTPS de Jellyfin (même hôte) ; le reste, dans la vérification du serveur Tentacle.
fn failure_cause(tentacle_error: Option<&str>, tried: &[TriedAddress]) -> &'static str {
    let answered = tried.iter().any(|attempt| attempt.version.is_some());
    if !answered && tried.iter().any(|attempt| attempt.cause.as_deref() == Some("tls")) {
        return "certificate";
    }
    match tentacle_error {
        Some("connectionTimeout") => "serverTimeout",
        Some("apiNotFound") => "notTentacle",
        Some("serverHttpError") => "serverError",
        _ => "serverUnreachable",
    }
}

/// `connect/identify` : refus `invalid_url` si la saisie n'est pas une adresse.
pub async fn identify(context: &CoreContext, address: &str) -> Result<Identified, Refusal> {
    if address.trim().is_empty() {
        return Err(Refusal("invalid_url"));
    }
    let direct_offered = direct_offered_here(context).await;
    let (tentacle, jellyfin): (ServerCheck, Option<Result<FoundServer, Refusal>>) = if direct_offered {
        let (tentacle, jellyfin) = both(verify_server(context, address), locate_jellyfin(context, address)).await;
        (tentacle, Some(jellyfin))
    } else {
        (verify_server(context, address).await, None)
    };
    // Une saisie que ni l'un ni l'autre ne sait lire.
    if tentacle.error_key == Some("invalidUrl") && !matches!(jellyfin, Some(Ok(_))) {
        return Err(Refusal("invalid_url"));
    }
    let located = jellyfin.and_then(Result::ok);
    let (tried, min_version) = match &located {
        Some(located) => (located.tried.clone(), located.min_version.clone()),
        None => (Vec::new(), super::find::min_version_text()),
    };
    let mut identified = Identified {
        kind: AddressKind::Unknown,
        url: None,
        jellyfin: None,
        tentacle_error_key: None,
        tentacle_error_status: None,
        jellyfin_problem: None,
        cause: None,
        tried,
        min_version,
        direct_offered,
        words: Vec::new(),
    };
    if tentacle.success {
        identified.kind = AddressKind::Tentacle;
        identified.url = Some(tentacle.url);
        return Ok(identified);
    }
    identified.tentacle_error_key = tentacle.error_key;
    identified.tentacle_error_status = tentacle.error_status;
    match located {
        Some(located) if located.found.is_some() => {
            remember(context, &located).await?;
            let found = located.found.clone();
            identified.kind = AddressKind::Jellyfin;
            identified.url = found.as_ref().map(|found| found.url.clone());
            identified.jellyfin = found;
        }
        _ => {
            identified.jellyfin_problem = jellyfin_problem(&identified.tried);
            identified.cause = Some(failure_cause(identified.tentacle_error_key, &identified.tried));
            identified.words = address_words(&identified);
        }
    }
    Ok(identified)
}
