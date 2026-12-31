//! OUVRIR le moteur : la base locale et le dossier des médias que le CLIENT
//! désigne, puis le démarrage au nom du compte de l'appareil — par la
//! session du cœur, jamais par un jeton que le client passerait.
//!
//! La base reste `tentacle-local.db`, À L'IDENTIQUE : son schéma est figé et
//! piloté par `user_version` — les appareils d'aujourd'hui l'ont déjà, avec
//! leurs titres gardés. Une base existante n'est pas touchée à l'ouverture.
//!
//! ⚠️ Tant que le cœur tient cette base, l'hôte ne l'ouvre plus lui-même :
//! deux SQLite dans le même processus ne voient pas les verrous l'un de
//! l'autre.

use std::rc::Rc;

use super::local::with_base;
use super::provider::declared;
use super::step::{CLOSED, deliver, step};
use super::{device, follow, owner};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinError;
use crate::offline::engine::engine::OfflineEngine;
use crate::offline::engine::engine_types::EngineLimits;
use crate::offline::engine::error::EngineError;
use crate::offline::engine::files::{FileStore, StdFiles, Volume};
use crate::offline::engine::opening::{self, OpenFailure, OpenPlace, open_at};
use crate::offline::engine::paths::ensure_layout;
use crate::offline::state::{OfflineOpened, OfflineOwnership, OfflineState};

/// Le moteur est déjà ouvert AILLEURS (autre base, autre dossier) : le fermer d'abord.
const ALREADY_OPEN: Refusal = Refusal("offline_already_open");
/// La base locale ne s'ouvre pas, ou n'est pas celle du hors ligne.
const STORAGE: Refusal = Refusal("offline_storage");
/// Plus un octet libre, et la base ne se lit pas sans en prendre.
const DISK_FULL: Refusal = Refusal("disk-full");
const INVALID_PATH: Refusal = Refusal("invalid-path");

/// Combien de temps le démarrage attend ce que le serveur déclare — plus que
/// le délai d'une requête : passé cela, il part sans préparation du serveur.
const DECLARATION_WAIT_MS: u64 = 20_000;
const DECLARATION_POLL_MS: u64 = 100;
/// La copie du jour ne se fait pas pendant que l'app se dessine.
const COPY_DELAY_MS: u64 = 20_000;

/// Le disque : le vrai, ou celui que les essais ont posé.
fn file_store(context: &CoreContext) -> Rc<dyn FileStore> {
    #[cfg(test)]
    if let Some(files) = context.read_state(|state: &OfflineState| state.memory_files.clone()) {
        return files;
    }
    let _ = context;
    Rc::new(StdFiles)
}

/// Ouvre le moteur sur `db_path` et `media_root`, pose ses réglages, puis le
/// démarre au nom du compte de l'appareil. Rouvrir à l'identique ne fait que
/// reposer les réglages et recaler le fournisseur.
pub async fn open(
    context: &CoreContext,
    db_path: String,
    media_root: &str,
    limits: EngineLimits,
) -> Result<(), Refusal> {
    // Sans session : personne au nom de qui garder, ni dont montrer les titres.
    if context.session.current().is_none() {
        return Err(JellyfinError::NoSession.into());
    }
    // La racine ne porte pas de séparateur final.
    let media_root = media_root.trim_end_matches('/').to_owned();
    if media_root.is_empty() || db_path.is_empty() {
        return Err(INVALID_PATH);
    }
    // Lu AVANT de regarder si le moteur est ouvert : plus rien n'attend ensuite, deux ouvertures à la
    // fois n'ouvriraient pas la base deux fois.
    let account = device_account(context).await;
    // Un appareil qu'on emporte a déjà dit son réseau : c'est lui qui règle, avant que rien ne parte.
    let limits = device::limits(context, limits);
    let same = context.read_state(|state: &OfflineState| {
        state
            .opened
            .as_ref()
            .map(|opened| opened.db_path == db_path && opened.media_root == media_root)
    });
    match same {
        Some(true) => {
            step(context, |opened, now_ms| {
                Ok(((), opened.engine.set_limits(limits, now_ms)?))
            })?;
        }
        Some(false) => return Err(ALREADY_OPEN),
        None => {
            let volume = Volume {
                files: file_store(context),
                root: media_root.clone(),
            };
            ensure_layout(&volume).map_err(EngineError::from)?;
            let (connection, report) = open_at(&OpenPlace {
                path: &db_path,
                volume: &volume,
                account: account.as_deref(),
                now_ms: context.now_ms(),
            })
            .map_err(|failure| match failure {
                OpenFailure::Storage => STORAGE,
                OpenFailure::DiskFull => DISK_FULL,
            })?;
            let mut engine = OfflineEngine::new(connection, volume.clone());
            // L'aléa de l'hôte, pour les sessions de transcodage du direct.
            let random = context.random.clone();
            engine.set_session_ids(move || random.hex(16));
            // Les réglages AVANT le démarrage : un réseau interdit ne laisse rien partir.
            let pulls = limits.pulls;
            let mut asked = engine.set_limits(limits, context.now_ms())?;
            // Ouvert en mode hors ligne MANUEL (gardé d'une séance à l'autre) : rien ne part (I-11).
            if context.net.is_silenced() {
                asked.extend(engine.suspend_for_system(context.now_ms())?);
            }
            context.with_state(|state: &mut OfflineState| {
                state.opened = Some(OfflineOpened {
                    engine,
                    volume,
                    db_path: db_path.clone(),
                    media_root,
                    opening: report,
                    seen_user: None,
                    ownership: OfflineOwnership::Session,
                    started_for: None,
                    unheard: false,
                    prepare_tag: None,
                    pulls,
                });
                // Ce qu'un tirage d'avant rapporterait ne concerne plus personne.
                state.openings = state.openings.wrapping_add(1);
            });
            deliver(context, asked);
            keep_a_copy(context, db_path);
        }
    }
    refresh(context).await?;
    device::opened(context);
    Ok(())
}

/// Le compte de l'appareil : la session, ou celui que l'app a mis de côté le temps d'un profil. C'est à
/// lui que reviennent les titres retrouvés sur le disque quand la base est à refaire.
async fn device_account(context: &CoreContext) -> Option<String> {
    match owner::read(context).await {
        OfflineOwnership::Session => context.session.user_id(),
        OfflineOwnership::Account(owner) => Some(owner.user_id),
        OfflineOwnership::Nobody => None,
    }
}

/// La copie du jour de la base, une fois l'app ouverte et au calme.
fn keep_a_copy(context: &CoreContext, db_path: String) {
    if opening::in_memory(&db_path) {
        return;
    }
    let background = context.clone();
    context.tasks.spawn(async move {
        background.timers.wait(COPY_DELAY_MS).await;
        let now_ms = background.now_ms();
        let _ = with_base(&background, |opened| {
            opening::refresh_daily(&opening::base_path(&db_path), opened.engine.db(), now_ms);
            Ok(())
        });
    });
}

/// Recale le moteur sur la session du cœur, MAINTENANT — à l'ouverture, et
/// quand la session change (connexion, autre compte, profil ouvert ou
/// refermé) : à qui appartient le hors ligne est RELU dans le stockage de
/// l'app, puis le fournisseur suit. Si le serveur n'a pas encore dit ce qu'il
/// sait faire, le démarrage l'attend en tâche de fond, et s'annonce par
/// `changed`.
pub async fn refresh(context: &CoreContext) -> Result<(), Refusal> {
    if !context.read_state(|state: &OfflineState| state.opened.is_some()) {
        return Err(CLOSED);
    }
    // La session d'AVANT la lecture : si elle change pendant qu'on lit, la
    // prochaine intention relira.
    let seen_user = context.session.user_id();
    let ownership = owner::read(context).await;
    context.with_state(|state: &mut OfflineState| {
        if let Some(opened) = state.opened.as_mut() {
            opened.seen_user = seen_user;
            opened.ownership = ownership;
            opened.unheard = false;
        }
    });
    step(context, |_, _| Ok(((), Vec::new())))?;
    follow::owner_changed(context);
    device::first_seen(context).await;
    let waiting = context
        .read_state(|state: &OfflineState| state.opened.as_ref().is_some_and(|opened| !declared(context, opened)));
    let background = context.clone();
    let starter = waiting.then(|| {
        context.tasks.spawn(async move {
            let mut waited_ms = 0;
            while waited_ms < DECLARATION_WAIT_MS && !heard(&background) {
                background.timers.wait(DECLARATION_POLL_MS).await;
                waited_ms += DECLARATION_POLL_MS;
            }
            // Rien entendu à temps : le moteur part quand même, sans préparation du serveur.
            let silent = !heard(&background);
            background.with_state(|state: &mut OfflineState| {
                state.starter = None;
                if let Some(opened) = state.opened.as_mut() {
                    opened.unheard = silent;
                }
            });
            // Le pas recale le fournisseur : c'est lui qui démarre le moteur.
            let _ = step(&background, |_, _| Ok(((), Vec::new())));
        })
    });
    let previous = context.with_state(|state: &mut OfflineState| std::mem::replace(&mut state.starter, starter));
    if let Some(previous) = previous {
        previous.cancel();
    }
    Ok(())
}

/// La session a changé depuis qu'on a lu à qui appartient le hors ligne : on
/// le relit AVANT d'agir — une intention ne garde ni ne montre jamais au nom
/// du compte d'avant. Moteur fermé, session inchangée : rien.
pub async fn follow_session(context: &CoreContext) {
    let stale = context.read_state(|state: &OfflineState| {
        state
            .opened
            .as_ref()
            .is_some_and(|opened| opened.seen_user != context.session.user_id())
    });
    if stale {
        // Fermé entre-temps : l'intention le dira elle-même.
        let _ = refresh(context).await;
        device::account_changed(context);
    }
}

/// Le serveur a-t-il parlé (ou le moteur est-il fermé : plus rien à attendre) ?
fn heard(context: &CoreContext) -> bool {
    context.read_state(|state: &OfflineState| state.opened.as_ref().is_none_or(|opened| declared(context, opened)))
}

/// Ferme le moteur : ce qui est en vol est arrêté comme à une suspension du
/// système (la prochaine ouverture le remettra en file), les tâches de fond
/// s'arrêtent, la base est rendue. Déjà fermé : rien.
pub fn close(context: &CoreContext) -> Result<(), Refusal> {
    let now_ms = context.now_ms();
    let asked = context.with_state(|state: &mut OfflineState| {
        state.cancel_tasks();
        let mut opened = state.opened.take()?;
        // Au mieux : une base qui refuse n'empêche pas de fermer.
        opened.engine.suspend_for_system(now_ms).ok()
    });
    deliver(context, asked.unwrap_or_default());
    Ok(())
}
