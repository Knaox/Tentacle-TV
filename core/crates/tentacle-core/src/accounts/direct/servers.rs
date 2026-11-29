//! Les SERVEURS que cet appareil connaît — comme le font Swiftfin et
//! jellyfin-androidtv (lus dans leurs sources) : un serveur garde son nom, sa
//! version et les adresses par lesquelles on l'a joint ; ses comptes lui sont
//! rattachés. De quoi proposer d'abord un serveur déjà connu à qui ajoute un
//! compte, et retenter une autre adresse connue quand la dernière ne répond plus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{DeviceAccounts, KnownServer};
use crate::family::rules::fold_user_id;

/// Les adresses gardées par serveur.
const MAX_URLS: usize = 5;

fn same_server(a: &str, b: &str) -> bool {
    fold_user_id(a) == fold_user_id(b)
}

/// Une adresse sans barre finale : deux écritures de la même adresse n'en font qu'une.
fn tidy(url: &str) -> &str {
    url.trim_end_matches('/')
}

/// Ce qu'on vient d'apprendre d'un serveur en s'y connectant.
#[derive(Clone, Debug, Default)]
pub struct ServerSeen<'a> {
    pub server_id: &'a str,
    pub url: &'a str,
    pub name: Option<&'a str>,
    pub version: Option<&'a str>,
}

/// Retient un serveur : son adresse passe en tête (la plus récemment
/// employée), son nom et sa version se mettent à jour quand ils sont dits.
pub fn note_server(accounts: &mut DeviceAccounts, seen: &ServerSeen, now: i64) {
    let url = tidy(seen.url).to_owned();
    let at = accounts
        .servers
        .iter()
        .position(|server| same_server(&server.server_id, seen.server_id));
    let server = match at {
        Some(at) => &mut accounts.servers[at],
        None => {
            accounts.servers.push(KnownServer {
                server_id: seen.server_id.to_owned(),
                name: None,
                version: None,
                urls: Vec::new(),
                last_used_at: now,
            });
            accounts.servers.last_mut().expect("le serveur vient d'être ajouté")
        }
    };
    server.urls.retain(|known| tidy(known) != url);
    server.urls.insert(0, url);
    server.urls.truncate(MAX_URLS);
    server.last_used_at = now;
    if let Some(name) = seen.name.filter(|name| !name.is_empty()) {
        server.name = Some(name.to_owned());
    }
    if let Some(version) = seen.version.filter(|version| !version.is_empty()) {
        server.version = Some(version.to_owned());
    }
}

/// Un Jellyfin connu de cet appareil, tel que l'écran de connexion le propose.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DirectServer {
    pub server_id: String,
    pub name: Option<String>,
    pub version: Option<String>,
    /// Sa dernière adresse connue, puis les autres par lesquelles on l'a joint.
    pub server_url: String,
    pub other_urls: Vec<String>,
    /// Les comptes que l'appareil y retient.
    pub accounts: usize,
    pub last_used_at: i64,
}

/// Les serveurs connus : le plus récemment employé d'abord, puis par nom
/// (l'ordre de jellyfin-androidtv). Un document d'avant les serveurs les tire
/// de ses comptes.
pub fn direct_servers(accounts: &DeviceAccounts) -> Vec<DirectServer> {
    let mut known = accounts.servers.clone();
    for account in &accounts.accounts {
        match known
            .iter_mut()
            .find(|server| same_server(&server.server_id, &account.server_id))
        {
            Some(server) => server.last_used_at = server.last_used_at.max(account.last_used_at),
            None => known.push(KnownServer {
                server_id: account.server_id.clone(),
                name: None,
                version: None,
                urls: vec![tidy(&account.server_url).to_owned()],
                last_used_at: account.last_used_at,
            }),
        }
    }
    let mut servers: Vec<DirectServer> = known
        .into_iter()
        .filter_map(|server| {
            let mut urls = server.urls.into_iter();
            Some(DirectServer {
                server_url: urls.next()?,
                other_urls: urls.collect(),
                accounts: accounts
                    .accounts
                    .iter()
                    .filter(|account| same_server(&account.server_id, &server.server_id))
                    .count(),
                server_id: server.server_id,
                name: server.name,
                version: server.version,
                last_used_at: server.last_used_at,
            })
        })
        .collect();
    servers.sort_by(|a, b| b.last_used_at.cmp(&a.last_used_at).then_with(|| a.name.cmp(&b.name)));
    servers
}

/// Oublie un serveur et rend les comptes qui s'y rattachaient (à oublier avec lui).
pub fn forget_server(accounts: &mut DeviceAccounts, server_id: &str) -> Vec<super::model::AccountRef> {
    accounts
        .servers
        .retain(|server| !same_server(&server.server_id, server_id));
    let gone = accounts
        .accounts
        .iter()
        .filter(|account| same_server(&account.server_id, server_id));
    gone.map(super::model::DeviceAccount::reference).collect()
}
