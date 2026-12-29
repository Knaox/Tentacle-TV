//! CE QUI JOUAIT quand un échec s'est montré : le lecteur, la façon de lire, la qualité, la session de Jellyfin. Le journal des
//! échecs (`problems/journal`) le demande ; jamais une adresse, jamais un nom de titre.

use super::order::PlayerEngine;
use super::setup::{MobileSystem, PlayerDevice};
use super::state::{PlayerSessions, Session};
use crate::context::CoreContext;
use crate::playback::problems::PlaybackEvidence;
use crate::playback::tracking::play_method;

/// Les raisons d'une conversion, que Jellyfin glisse dans l'adresse de son flux.
fn reasons_in(url: &str) -> Vec<String> {
    let query = url.split_once('?').map_or("", |(_, query)| query);
    let found = query.split('&').filter_map(|pair| pair.split_once('='));
    let reasons = found
        .filter(|(name, _)| name.eq_ignore_ascii_case("transcodereasons"))
        .flat_map(|(_, value)| value.split(',').flat_map(|part| part.split("%2C")));
    reasons.filter(|reason| !reason.is_empty()).map(str::to_owned).collect()
}

fn engine_name(session: &Session) -> &'static str {
    match (session.player(), session.setup.device) {
        (PlayerEngine::Mpv, _) => "mpv",
        (PlayerEngine::Cast, _) => "cast",
        (
            PlayerEngine::System,
            PlayerDevice::Mobile {
                system: MobileSystem::Ios,
                ..
            },
        ) => "AVPlayer",
        (PlayerEngine::System, PlayerDevice::Mobile { .. }) => "ExoPlayer",
        (PlayerEngine::System, PlayerDevice::Desktop) => "system",
    }
}

impl Session {
    fn evidence(&self) -> PlaybackEvidence {
        let stream = self.stream.as_ref();
        let play_method = match stream {
            _ if self.kept.is_some() => Some("Local".to_owned()),
            Some(stream) => {
                let method = play_method(stream.is_direct_play, Some(stream.is_direct_stream));
                Some(PlaybackEvidence::method(method))
            }
            None => None,
        };
        let quality = match self.tier {
            _ if self.auto => "auto".to_owned(),
            Some(tier) => format!("{:.0}", tier.bitrate),
            None => "original".to_owned(),
        };
        PlaybackEvidence {
            // Rien n'a été remis à un lecteur : aucun n'est en cause.
            engine: self.load.as_ref().map(|_| engine_name(self).to_owned()),
            play_method,
            transcode_reasons: stream.map(|stream| reasons_in(&stream.stream_url)).unwrap_or_default(),
            quality: Some(quality),
            play_session_id: stream.and_then(|stream| stream.play_session_id.clone()),
            item_id: Some(self.target.item_id.clone()),
        }
    }
}

/// La dernière séance ouverte ; `None` : rien ne joue.
pub(in crate::playback) fn evidence(context: &CoreContext) -> Option<PlaybackEvidence> {
    context.read_state(|sessions: &PlayerSessions| {
        let open = sessions.open.values().rev().find(|session| !session.closed);
        open.map(Session::evidence)
    })
}

#[cfg(test)]
mod tests {
    use super::reasons_in;

    #[test]
    fn the_reasons_of_a_conversion_are_read_from_its_address() {
        let url = "/videos/1/master.m3u8?api_key=x&TranscodeReasons=VideoCodecNotSupported,AudioCodecNotSupported";
        assert_eq!(reasons_in(url), ["VideoCodecNotSupported", "AudioCodecNotSupported"]);
        assert_eq!(reasons_in("/a?TranscodeReasons=A%2CB"), ["A", "B"]);
        assert!(reasons_in("/videos/1/stream?static=true").is_empty());
    }
}
