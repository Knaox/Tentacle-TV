//! LES SONDES d'un échec : qui ne répond pas, et un octet du flux et du fichier source. Elles ne partent qu'à l'échec,
//! jamais en lecture normale. ⚠️ Les adresses portent le jeton : jamais journalisées.

use serde_json::Value;

use crate::connectivity::{self, ConnectivityIntent};
use crate::context::CoreContext;
use crate::host::{HttpRequest, HttpResponse, TransportError};
use crate::offline::rules::connectivity::OfflineReason;
use crate::playback::address::MediaAddressing;
use crate::playback::device::PlaybackRefusal;
use crate::playback::problems::{
    Reachability, STREAM_PROBE_DEPTH, STREAM_PROBE_TIMEOUT_MS, StreamProbe, first_playlist_entry, is_playlist,
};
use crate::playback::recovery::PlaybackFailureKind;
use crate::playback::url::StreamUrlOptions;

/// Une liste HLS tient largement dessous ; un serveur qui ignore la plage demandée, et rendrait le film entier, est
/// arrêté là — il a répondu, c'est tout ce qu'on voulait savoir.
const PROBE_BYTES: usize = 512 * 1024;

/// Une sonde complète des serveurs : joignable, Jellyfin seul muet, ou le serveur Tentacle.
pub(super) async fn probe_servers(context: &CoreContext) -> Option<Reachability> {
    connectivity::handle(context, ConnectivityIntent::Probe).await.ok()?;
    let view = connectivity::current(context);
    Some(match (view.reachable, view.reason) {
        (Some(false), Some(OfflineReason::Jellyfin)) => Reachability::Jellyfin,
        (Some(false), _) => Reachability::Backend,
        _ => Reachability::Ok,
    })
}

/// L'adresse du FICHIER source, tel quel.
pub(super) fn source_url(context: &CoreContext, item_id: &str, version: &str) -> Option<String> {
    let options = StreamUrlOptions {
        media_source_id: Some(version.to_owned()),
        direct_play: Some(true),
        ..StreamUrlOptions::default()
    };
    Some(MediaAddressing::of(context).ok()?.stream_url(item_id, &options))
}

fn answered() -> StreamProbe {
    StreamProbe {
        answered: Some(true),
        ..StreamProbe::default()
    }
}

/// Le corps d'un 403 dit-il que ce sont les droits de lecture du compte (`{ code }`) ?
fn refusal_of(body: &[u8]) -> Option<PlaybackRefusal> {
    let body = serde_json::from_slice::<Value>(body).ok()?;
    serde_json::from_value(body.get("code")?.clone()).ok()
}

fn refused(response: &HttpResponse) -> StreamProbe {
    StreamProbe {
        status: Some(f64::from(response.status)),
        refusal: (response.status == 403).then(|| refusal_of(&response.body)).flatten(),
        ..StreamProbe::default()
    }
}

fn silent(kind: PlaybackFailureKind) -> StreamProbe {
    StreamProbe {
        kind: Some(kind),
        ..StreamProbe::default()
    }
}

/// Un octet du flux, en suivant ses listes HLS. Une erreur après une première liste : le flux existe, c'est sa suite
/// qui ne vient pas.
pub(super) async fn probe_stream(context: &CoreContext, url: String) -> StreamProbe {
    #[allow(clippy::cast_possible_truncation)]
    let timeout = STREAM_PROBE_TIMEOUT_MS as u32;
    let mut target = url;
    for depth in 0..STREAM_PROBE_DEPTH {
        let request = HttpRequest::get(target.as_str())
            .header("Range", "bytes=0-0")
            .timeout(timeout)
            .max_response(PROBE_BYTES);
        let response = match context.host.http.send(request).await {
            Ok(response) => response,
            Err(TransportError::TooLarge) => return answered(),
            Err(_) if depth > 0 => return answered(),
            Err(TransportError::Timeout) => return silent(PlaybackFailureKind::Timeout),
            Err(_) => return silent(PlaybackFailureKind::Network),
        };
        if !response.is_success() {
            return refused(&response);
        }
        if !is_playlist(&target, response.header("content-type")) {
            return answered();
        }
        match first_playlist_entry(&String::from_utf8_lossy(&response.body), &target) {
            Some(next) => target = next,
            None => return answered(),
        }
    }
    answered()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::HttpMethod;
    use crate::host::testing::TestHost;

    fn probe(host: &TestHost, url: &str) -> StreamProbe {
        let context = host.context();
        host.block_on(probe_stream(&context, url.to_owned()))
    }

    #[test]
    fn a_stream_is_followed_through_its_playlists() {
        let host = TestHost::new();
        let master = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\nmain.m3u8\n";
        host.http.json(HttpMethod::Get, "/v/master.m3u8", 200, master);
        host.http.json(HttpMethod::Get, "/v/main.m3u8", 500, "");
        let found = probe(&host, "http://jf.test/v/master.m3u8");
        assert_eq!(found.status, Some(500.0), "la conversion elle-même échoue");
        host.http.fail(HttpMethod::Get, "/v/main.m3u8", TransportError::Timeout);
        assert_eq!(probe(&host, "http://jf.test/v/master.m3u8"), answered());
    }

    #[test]
    fn silence_a_refusal_and_a_whole_film_are_told_apart() {
        let host = TestHost::new();
        host.http.fail(HttpMethod::Get, "/muet", TransportError::Unreachable);
        assert_eq!(
            probe(&host, "http://jf.test/muet").kind,
            Some(PlaybackFailureKind::Network)
        );
        host.http.fail(HttpMethod::Get, "/lent", TransportError::Timeout);
        assert_eq!(
            probe(&host, "http://jf.test/lent").kind,
            Some(PlaybackFailureKind::Timeout)
        );
        host.http
            .json(HttpMethod::Get, "/refus", 403, r#"{"code":"conversion_not_allowed"}"#);
        let refused = probe(&host, "http://jf.test/refus");
        assert_eq!(refused.refusal, Some(PlaybackRefusal::ConversionNotAllowed));
        host.http.fail(HttpMethod::Get, "/film", TransportError::TooLarge);
        assert_eq!(probe(&host, "http://jf.test/film"), answered());
        let range = host
            .http
            .last()
            .and_then(|request| request.header_value("range").map(str::to_owned));
        assert_eq!(range.as_deref(), Some("bytes=0-0"));
    }
}
