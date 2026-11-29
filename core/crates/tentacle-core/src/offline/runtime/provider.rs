//! Le FOURNISSEUR du moteur, lu dans la SESSION du cœur — jamais un jeton
//! passé par le client — et tenu au nom du compte de l'appareil (`owner.rs`) :
//!
//! - session par le serveur Tentacle : ses routes `/api/downloads/…`, avec la
//!   préparation de l'Allégé (`prepare`) si le serveur déclare la capacité
//!   `offline.serverPrepare` ;
//! - session en direct : Jellyfin, avec le jeton de l'UTILISATEUR dans
//!   l'en-tête `Authorization` que la session fabrique.
//!
//! Les identifiants ne vivent qu'EN MÉMOIRE, dans le moteur : jamais en base,
//! jamais dans un journal.

use crate::context::CoreContext;
use crate::host::Random;
use crate::jellyfin::{auth_header, normalize_base_url};
use crate::offline::direct::provider::DirectCreds;
use crate::offline::engine::db::{setting_get, setting_set};
use crate::offline::engine::engine_types::{EngineOutput, Provider};
use crate::offline::engine::error::EngineResult;
use crate::offline::engine::provider::{ServerCreds, ServerPrepare};
use crate::offline::state::{OfflineOpened, OfflineOwnership};
use crate::session::SessionMode;

/// La capacité du serveur : il prépare l'Allégé lui-même.
const SERVER_PREPARE: &str = "offline.serverPrepare";

/// ⚠️ Clé de la base locale (`settings`) : les téléphones d'aujourd'hui l'ont
/// déjà (`serverPrepare.ts`, mobile) — elle ne se renomme pas.
const TAG_KEY: &str = "prepare_tag";
const TAG_ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";

/// `^[A-Za-z0-9_-]{8,64}$` : ce que le serveur accepte comme étiquette.
fn valid_tag(tag: &str) -> bool {
    (8..=64).contains(&tag.len())
        && tag
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

fn fresh_tag(random: &Random) -> String {
    let mut tag = String::from("m");
    for _ in 0..23 {
        tag.push(char::from(TAG_ALPHABET[random.below(TAG_ALPHABET.len())]));
    }
    tag
}

/// L'étiquette de CET appareil : née une fois, au hasard, gardée dans la base
/// locale (elle survit comme les titres eux-mêmes). Le serveur ne reprend par
/// plage d'octets qu'une préparation que cet appareil a déjà lue. Base
/// indisponible : pas d'étiquette, donc le chemin d'avant (`/light`).
fn device_tag(context: &CoreContext, opened: &mut OfflineOpened) -> Option<String> {
    if let Some(tag) = &opened.prepare_tag {
        return Some(tag.clone());
    }
    let db = opened.engine.db();
    let stored = setting_get(db, TAG_KEY).ok()?.filter(|tag| valid_tag(tag));
    let tag = match stored {
        Some(tag) => tag,
        None => {
            let created = fresh_tag(&context.random);
            setting_set(db, TAG_KEY, &created).ok()?;
            created
        }
    };
    opened.prepare_tag = Some(tag.clone());
    Some(tag)
}

/// Le fournisseur que la session donne au moteur ; `None` : personne au nom
/// de qui tirer (pas de session, ou pas de jeton en main — le client web).
/// L'ADRESSE est celle de la session ; le JETON aussi, sauf pendant un
/// profil : celui du compte de l'appareil, mis de côté (`owner.rs`).
fn provider_of(context: &CoreContext, opened: &mut OfflineOpened) -> Option<Provider> {
    let session = context.session.current()?;
    let filled = |token: &Option<String>| match &opened.ownership {
        OfflineOwnership::Session => token.clone().filter(|token| !token.is_empty()),
        OfflineOwnership::Account(owner) => owner.token.clone().filter(|token| !token.is_empty()),
        OfflineOwnership::Nobody => None,
    };
    if let (SessionMode::Server, Some(server)) = (session.mode, &session.server) {
        let server_url = normalize_base_url(&server.server_url).to_owned();
        let token = filled(&server.token)?;
        let prepare = if context.capabilities.known() {
            if context.capabilities.server_has(SERVER_PREPARE) {
                device_tag(context, opened).map(|tag| ServerPrepare { tag })
            } else {
                None
            }
        } else {
            // Le serveur n'a pas répondu (pas encore, ou plus) : son dernier
            // mot tient. Passer d'une préparation au transcodage en direct
            // ferait JETER le `.part` déjà reçu.
            match opened.engine.provider() {
                Some(Provider::Tentacle { creds, prepare }) if creds.server_url == server_url => prepare.clone(),
                _ => None,
            }
        };
        return Some(Provider::Tentacle {
            creds: ServerCreds { server_url, token },
            prepare,
        });
    }
    let access = &session.jellyfin;
    let token = filled(&access.token)?;
    Some(Provider::Jellyfin(DirectCreds {
        base_url: normalize_base_url(&access.base_url).to_owned(),
        authorization: auth_header(&access.identity, Some(&token)),
    }))
}

/// Le même fournisseur, à son jeton et à sa préparation près ?
fn same_source(current: Option<&Provider>, wanted: &Provider) -> bool {
    match (current, wanted) {
        (Some(Provider::Tentacle { creds: current, .. }), Provider::Tentacle { creds: wanted, .. }) => {
            current.server_url == wanted.server_url
        }
        (Some(Provider::Jellyfin(current)), Provider::Jellyfin(wanted)) => current.base_url == wanted.base_url,
        _ => false,
    }
}

/// Le serveur a-t-il dit ce qu'il sait faire — ou a-t-on assez attendu ? En
/// direct, il n'y a personne à attendre. Démarrer avant ferait partir un
/// Allégé par le transcodage en direct alors que le serveur le préparait.
pub(super) fn declared(context: &CoreContext, opened: &OfflineOpened) -> bool {
    context.session.mode() != Some(SessionMode::Server) || context.capabilities.settled() || opened.unheard
}

/// Recale le moteur sur la session du cœur, avant chaque pas :
/// - la session a changé et personne n'a relu à qui appartient le hors ligne
///   (`refresh`) : RIEN n'est adopté — ni le jeton d'un profil, ni un autre
///   compte ; la prochaine intention le relira ;
/// - plus de session, plus de jeton : rien de neuf ne part ;
/// - le même compte chez le même fournisseur : le jeton renouvelé, la
///   capacité apprise — sans re-normaliser la file (`setCreds`) ;
/// - un premier démarrage, un autre compte, un autre serveur : `start`, qui
///   normalise la file et la relance.
pub(super) fn sync(context: &CoreContext, opened: &mut OfflineOpened, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
    if context.session.user_id() != opened.seen_user {
        return Ok(Vec::new());
    }
    let account = opened.account().map(str::to_owned);
    let Some(provider) = provider_of(context, opened) else {
        opened.engine.clear_provider();
        opened.started_for = None;
        return Ok(Vec::new());
    };
    let same_account = opened.started_for.is_some() && opened.started_for == account;
    if same_account && same_source(opened.engine.provider(), &provider) {
        if opened.engine.provider() != Some(&provider) {
            opened.engine.set_provider(provider);
        }
        return Ok(Vec::new());
    }
    if !declared(context, opened) {
        // Rien ne part avec les identifiants d'un autre en attendant.
        opened.engine.clear_provider();
        opened.started_for = None;
        return Ok(Vec::new());
    }
    opened.started_for = account;
    opened.engine.start(provider, now_ms)
}
