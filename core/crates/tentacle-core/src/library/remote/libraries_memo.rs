//! LES BIBLIOTHÈQUES GARDÉES (D-32) — le `staleTime` de 5 min de `useLibraries` (api-client) : la
//! barre du haut, l'accueil, la page d'une bibliothèque et les rangées de l'accueil d'un compte
//! demandent la même liste ; le web la tenait du cache de React Query, partagée. Sans elle, chaque
//! page d'une bibliothèque jamais ouverte la redemandait et l'ATTENDAIT : `Views`, puis un compte
//! et cinq titres au hasard par bibliothèque — deux allers-retours en série, 230 ms au banc.
//!
//! Gardée par compte et par SESSION — pas par route : avec un serveur, la même liste vient du
//! relais ou de Jellyfin en direct selon que la sonde de la route a fini ou non (au lancement,
//! l'accueil part pendant la sonde : relue sur l'autre route, elle était demandée deux fois).
//! Oubliée quand Jellyfin dit sa bibliothèque changée (comme `recently_added` → `["libraries"]`
//! de `useHomeWebSocket.ts`), et à la session suivante (clé). Une liste en échec n'est jamais gardée.

use super::fetch::Remote;
use super::libraries::LibraryEntry;

/// `staleTime` de `useLibraries`.
const FRESH_MS: i64 = 5 * 60 * 1000;

#[derive(Default)]
struct LibrariesMemo {
    kept: Option<(String, i64, Vec<LibraryEntry>)>,
}

fn key_of(remote: &Remote) -> String {
    // L'adresse de la SESSION (le serveur ou, en direct, Jellyfin), jamais celle de la route.
    let session = remote.context.session.current();
    let base = session
        .as_ref()
        .map_or("", |session| session.jellyfin.base_url.as_str());
    format!("{}|{base}", remote.user_id)
}

/// La liste gardée, si elle a moins de 5 min pour ce compte.
pub(super) fn recall(remote: &Remote) -> Option<Vec<LibraryEntry>> {
    let (key, now) = (key_of(remote), remote.context.now_ms());
    remote.context.read_state(|memo: &LibrariesMemo| {
        let (kept_key, at, entries) = memo.kept.as_ref()?;
        (*kept_key == key && (0..FRESH_MS).contains(&(now - at))).then(|| entries.clone())
    })
}

pub(super) fn keep(remote: &Remote, entries: &[LibraryEntry]) {
    let (key, now) = (key_of(remote), remote.context.now_ms());
    remote
        .context
        .with_state(|memo: &mut LibrariesMemo| memo.kept = Some((key, now, entries.to_vec())));
}

/// Jellyfin dit sa bibliothèque changée : la liste (et ses comptes) se relira.
pub fn forget(context: &crate::context::CoreContext) {
    context.with_state(|memo: &mut LibrariesMemo| memo.kept = None);
}
