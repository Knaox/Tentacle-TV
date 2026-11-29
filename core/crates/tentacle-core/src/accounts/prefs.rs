//! LES PRÉFÉRENCES DU COMPTE — une seule mécanique, pour tous les domaines :
//! lire et écrire un DOCUMENT de préférences par son nom, dans les deux modes.
//!
//! - Avec un serveur Tentacle : sa route (`GET` la lit, `PUT` l'écrit), comme
//!   aujourd'hui — c'est lui qui valide et qui garde.
//! - Sans serveur : les préférences d'affichage de Jellyfin, au nom et par le
//!   jeton de l'utilisateur (`direct::jellyfin_prefs`) — elles suivent le compte.
//! - Jellyfin REFUSE de les garder : l'appareil (`device_prefs`), par l'hôte.
//!
//! Qui les garde se lit dans le registre (`account.preferences`,
//! `accounts::features`), jamais dans le mode de la session à la main.
//!
//! Un autre domaine (l'accueil, Octave) déclare SON document et appelle
//! `read_pref_document` / `write_pref_document` : il ne réécrit pas cette
//! mécanique. La forme du document est la sienne ; ici ce n'est qu'un JSON.
//!
//! En direct, une écriture relit puis réécrit tout le rangement : celles d'un
//! même cœur passent l'une après l'autre (`prefs_lock`). ⚠️ Deux APPAREILS qui
//! écrivent au même instant peuvent encore se marcher dessus — la dernière
//! l'emporte (aucun verrou chez Jellyfin).

use serde_json::Value;

use super::direct::{
    ACCOUNT_PREFS_CLIENT, ACCOUNT_PREFS_PATH, account_pref_write_body, is_pref_document_name, read_account_pref,
};
use super::prefs_lock::pref_write_turn;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::jellyfin::JellyfinError;
use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::session::{Provider, TentacleError};

use super::device_prefs::{device_pref, jellyfin_declines, set_device_pref};
use super::features::ACCOUNT_PREFERENCES;

/// Un document de préférences du compte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrefDocument {
    /// Son nom : en direct, la clé `tentacle.<name>` du rangement chez
    /// Jellyfin. Minuscules, chiffres, `.` et `-` ; il ne se renomme jamais.
    pub name: &'static str,
    /// Sa route chez le serveur Tentacle (`GET` la lit, `PUT` l'écrit).
    pub server_path: &'static str,
}

/// Les documents que le cœur connaît d'office — aux noms des routes
/// `/api/preferences/<document>` du serveur.
pub const ACCOUNT_PREF_DOCUMENTS: [PrefDocument; 6] = [
    PrefDocument {
        name: "hints",
        server_path: "/api/preferences/hints",
    },
    PrefDocument {
        name: "home-layout",
        server_path: "/api/preferences/home-layout",
    },
    PrefDocument {
        name: "reco",
        server_path: "/api/preferences/reco",
    },
    PrefDocument {
        name: "still-watching",
        server_path: "/api/preferences/still-watching",
    },
    PrefDocument {
        name: "playback",
        server_path: "/api/preferences/playback",
    },
    PrefDocument {
        name: "language",
        server_path: "/api/preferences/language",
    },
];

/// Le document de ce nom, s'il est de ceux que le cœur connaît d'office.
pub fn account_pref_document(name: &str) -> Option<&'static PrefDocument> {
    ACCOUNT_PREF_DOCUMENTS.iter().find(|document| document.name == name)
}

/// Un nom de document qui ne peut pas servir de clé.
pub const REFUSAL_PREF_DOCUMENT_INVALID: &str = "accounts_pref_document_invalid";
/// Retirer un document ne se fait qu'en direct : le serveur garde les siens.
pub const REFUSAL_PREF_CLEAR_UNSUPPORTED: &str = "accounts_pref_clear_unsupported";

fn checked(document: &PrefDocument) -> Result<&PrefDocument, Refusal> {
    if is_pref_document_name(document.name) {
        Ok(document)
    } else {
        Err(Refusal(REFUSAL_PREF_DOCUMENT_INVALID))
    }
}

/// Qui garde les préférences du compte de cette session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Keeper {
    /// Le serveur Tentacle : ses routes `/api/preferences/*`.
    Server,
    /// Le compte chez Jellyfin, et l'appareil quand Jellyfin refuse.
    Account,
}

pub(super) fn keeper(context: &CoreContext) -> Result<Keeper, Refusal> {
    // Sans session, il n'y a pas de compte dont garder les préférences.
    context.session.current().ok_or(Refusal("no_session"))?;
    match context.capabilities.provider_of(&ACCOUNT_PREFERENCES, context) {
        Some(Provider::Tentacle) => Ok(Keeper::Server),
        Some(Provider::Jellyfin | Provider::Local) => Ok(Keeper::Account),
        None => Err(Refusal("no_session")),
    }
}

/// Le rangement du compte chez Jellyfin, tel qu'il le rend.
async fn drawer(context: &CoreContext, jellyfin: &JellyfinClient) -> Result<Value, JellyfinError> {
    let user_id = context.session.user_id().ok_or(JellyfinError::NoSession)?;
    jellyfin
        .get(
            ACCOUNT_PREFS_PATH,
            &[("userId", user_id.as_str()), ("client", ACCOUNT_PREFS_CLIENT)],
        )
        .await
}

/// Écrit ou retire UN document chez Jellyfin, à partir de ce qu'on vient d'y lire.
async fn store_jellyfin(context: &CoreContext, name: &str, value: Option<&Value>) -> Result<(), JellyfinError> {
    let jellyfin = context.jellyfin().map_err(|_| JellyfinError::NoSession)?;
    let user_id = context.session.user_id().ok_or(JellyfinError::NoSession)?;
    let body = account_pref_write_body(&drawer(context, &jellyfin).await?, name, value);
    let request = JellyfinRequest::post(ACCOUNT_PREFS_PATH)
        .query("userId", user_id)
        .query("client", ACCOUNT_PREFS_CLIENT)
        .json(&body);
    jellyfin.execute(request).await
}

/// Écrit ou retire UN document du compte : chez Jellyfin, et sur l'appareil
/// s'il refuse de le garder. Une écriture que Jellyfin accepte retire la copie
/// de l'appareil — le document revit chez lui.
pub(super) async fn store_account(context: &CoreContext, name: &str, value: Option<&Value>) -> Result<(), Refusal> {
    // Une écriture à la fois : lire puis réécrire le rangement ne s'entrelace pas.
    let _turn = pref_write_turn(context).await;
    match store_jellyfin(context, name, value).await {
        Ok(()) => set_device_pref(context, name, None).await,
        Err(error) if jellyfin_declines(error) => set_device_pref(context, name, value).await,
        Err(error) => Err(error.into()),
    }
}

/// Un document du compte : la copie de l'appareil s'il en garde une (Jellyfin
/// a refusé la dernière écriture), sinon le rangement chez Jellyfin.
async fn read_account(context: &CoreContext, name: &str) -> Result<Option<Value>, Refusal> {
    if let Some(kept) = device_pref(context, name).await? {
        return Ok(Some(kept));
    }
    let jellyfin = context.jellyfin()?;
    match drawer(context, &jellyfin).await {
        Ok(drawer) => Ok(read_account_pref(&drawer, name)),
        Err(error) if jellyfin_declines(error) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Lit un document de préférences du compte. Rien : le compte n'en a pas
/// (en direct ; le serveur, lui, rend toujours ses défauts).
pub async fn read_pref_document(context: &CoreContext, document: &PrefDocument) -> Result<Option<Value>, Refusal> {
    let document = checked(document)?;
    match keeper(context)? {
        Keeper::Server => Ok(Some(context.tentacle()?.get::<Value>(document.server_path).await?)),
        Keeper::Account => read_account(context, document.name).await,
    }
}

/// Écrit un document de préférences du compte ; rend ce qui est gardé — la
/// réponse du serveur (qui valide et complète), ou le document tel qu'écrit.
pub async fn write_pref_document(
    context: &CoreContext,
    document: &PrefDocument,
    value: &Value,
) -> Result<Value, Refusal> {
    let document = checked(document)?;
    match keeper(context)? {
        Keeper::Server => put_server(context, document.server_path, value).await,
        Keeper::Account => {
            store_account(context, document.name, Some(value)).await?;
            Ok(value.clone())
        }
    }
}

/// Retire un document du rangement (en direct seulement).
pub async fn clear_pref_document(context: &CoreContext, document: &PrefDocument) -> Result<(), Refusal> {
    let document = checked(document)?;
    match keeper(context)? {
        Keeper::Server => Err(Refusal(REFUSAL_PREF_CLEAR_UNSUPPORTED)),
        Keeper::Account => store_account(context, document.name, None).await,
    }
}

/// `PUT chemin` chez le serveur Tentacle, sa réponse lue en JSON.
pub(super) async fn put_server(context: &CoreContext, path: &str, body: &Value) -> Result<Value, Refusal> {
    let server = context.tentacle()?;
    let request = server.request(HttpMethod::Put, path, &[]).json(body);
    Ok(server
        .send(request, path)
        .await?
        .json()
        .ok_or(TentacleError::Unreadable)?)
}
