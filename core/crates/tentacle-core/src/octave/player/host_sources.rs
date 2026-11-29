//! Les SOURCES telles qu'un hôte sans relais les lit — le bureau Dioxus : son
//! moteur audio (libmpv) ne résout pas un chemin et ne joint aucun cookie. Un
//! hôte qui s'attache avec `absoluteSources` reçoit, dans chaque ordre qui
//! porte une source (`play`, `setNext`, `swapSource`), l'adresse ABSOLUE et
//! les en-têtes qui l'ouvrent (`headers` : `[[nom, valeur]]`), fabriqués ICI :
//! en direct, Jellyfin et l'en-tête `Authorization` du compte ; avec un
//! serveur Tentacle, le serveur et son `Bearer`.
//!
//! Jamais un en-tête vers un autre hôte : une source d'ailleurs (le flux direct
//! d'une extension, `open: "direct"`) part telle quelle. Les autres hôtes (le
//! mobile, le web) ne s'attachent pas ainsi : leurs ordres ne changent pas.

use serde_json::{Value, json};

use super::model::EngineCommand;
use crate::context::CoreContext;
use crate::jellyfin::{auth_header, normalize_base_url};
use crate::octave::net::{MusicProvider, music_provider};

/// La racine de la musique de cette session, et les en-têtes qui l'ouvrent.
fn root(context: &CoreContext) -> Option<(String, Vec<(String, String)>)> {
    match music_provider(context).ok()? {
        MusicProvider::Jellyfin => {
            let jellyfin = context.jellyfin().ok()?;
            let access = jellyfin.access();
            let header = auth_header(&access.identity, access.token.as_deref());
            Some((
                normalize_base_url(&access.base_url).to_owned(),
                vec![("Authorization".to_owned(), header)],
            ))
        }
        MusicProvider::Tentacle => {
            let server = context.tentacle().ok()?;
            let access = server.access();
            let headers = access
                .token
                .iter()
                .map(|token| ("Authorization".to_owned(), format!("Bearer {token}")))
                .collect();
            Some((normalize_base_url(&access.server_url).to_owned(), headers))
        }
    }
}

/// La source, absolue, avec ses en-têtes quand elle vise la racine de la session.
fn resolve(source: &Value, root: &(String, Vec<(String, String)>)) -> Value {
    let Some(url) = source.get("url").and_then(Value::as_str) else {
        return source.clone();
    };
    if source.get("open").and_then(Value::as_str) == Some("direct") {
        return source.clone();
    }
    let (base, headers) = root;
    let absolute = if url.starts_with('/') && !url.starts_with("//") {
        format!("{base}{url}")
    } else {
        url.to_owned()
    };
    let ours = absolute.starts_with(&format!("{base}/"));
    let mut resolved = source.clone();
    resolved["url"] = Value::from(absolute);
    resolved["headers"] = if ours {
        Value::Array(headers.iter().map(|(name, value)| json!([name, value])).collect())
    } else {
        json!([])
    };
    resolved
}

/// L'ordre, ses sources rendues lisibles par l'hôte.
pub fn for_host(context: &CoreContext, command: EngineCommand) -> EngineCommand {
    let Some(root) = root(context) else { return command };
    match command {
        EngineCommand::Play {
            track,
            source,
            start_ms,
        } => EngineCommand::Play {
            track,
            source: resolve(&source, &root),
            start_ms,
        },
        EngineCommand::SetNext {
            track,
            source,
            crossfade_ms,
        } => EngineCommand::SetNext {
            crossfade_ms,
            track,
            source: source.map(|source| resolve(&source, &root)),
        },
        EngineCommand::SwapSource { track_key, source } => EngineCommand::SwapSource {
            track_key,
            source: resolve(&source, &root),
        },
        other => other,
    }
}
