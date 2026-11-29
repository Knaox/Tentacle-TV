//! Ce qu'un lecteur NATIF (le mobile : AVPlayer, ExoPlayer, mpv) demande de
//! plus à l'adresse d'un flux transcodé — portage de la fin de `buildStreamUrl`
//! (`apps/mobile/src/hooks/usePlaybackInfoFetch.ts`) :
//!
//! - les sous-titres HORS du manifeste (le mobile les dessine lui-même ; dans le
//!   manifeste, AVPlayer les montrait aussi : doublés) ;
//! - le jeton dans l'adresse par le relais (AirPlay : l'Apple TV n'a pas de cookie) ;
//! - l'index du sous-titre demandé (une image se grave chez le serveur).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::playback::js_number::js_number_string;
use crate::text::encode_uri_component;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct NativeStreamOptions {
    /// `false` : `EnableSubtitlesInManifest=false` (posé ou remplacé).
    pub manifest_subtitles: Option<bool>,
    /// Par le relais : `api_key=<jeton>` posé s'il n'y en a pas déjà un.
    pub token_in_proxy_url: bool,
    /// L'index du sous-titre, posé s'il manque (`SubtitleStreamIndex`).
    pub subtitle_stream_index: Option<f64>,
}

fn has_param(url: &str, name: &str) -> bool {
    url.to_ascii_lowercase().contains(&name.to_ascii_lowercase())
}

fn append(url: &str, pair: &str) -> String {
    let joiner = if url.contains('?') { '&' } else { '?' };
    format!("{url}{joiner}{pair}")
}

/// Le chemin de la conversion, avant sa racine : le jeton du relais.
pub fn native_proxy_path(path: &str, options: &NativeStreamOptions, token: Option<&str>) -> String {
    match token.filter(|token| options.token_in_proxy_url && !token.is_empty()) {
        Some(token) if !has_param(path, "api_key") && !has_param(path, "ApiKey") => {
            append(path, &format!("api_key={}", encode_uri_component(token)))
        }
        _ => path.to_owned(),
    }
}

/// L'adresse entière : sous-titres du manifeste, index du sous-titre.
pub fn native_stream_url(url: &str, options: &NativeStreamOptions) -> String {
    let mut url = url.to_owned();
    if options.manifest_subtitles == Some(false) {
        let lowered = url.to_ascii_lowercase();
        if let Some(at) = lowered.find("enablesubtitlesinmanifest=true") {
            let end = at + "enablesubtitlesinmanifest=true".len();
            url.replace_range(at..end, "EnableSubtitlesInManifest=false");
        }
        if !has_param(&url, "EnableSubtitlesInManifest") {
            url = append(&url, "EnableSubtitlesInManifest=false");
        }
    }
    if let Some(index) = options.subtitle_stream_index.filter(|index| *index >= 0.0)
        && !has_param(&url, "SubtitleStreamIndex")
    {
        url = format!("{url}&SubtitleStreamIndex={}", js_number_string(index));
    }
    url
}

/// Le `StartTimeTicks` que Jellyfin a réellement posé dans la conversion, en
/// secondes (`extractActualStartTicks`) : 0 s'il n'y en a pas.
pub fn actual_start_seconds(transcoding_url: &str) -> f64 {
    let lowered = transcoding_url.to_ascii_lowercase();
    let Some(at) = lowered.find("starttimeticks=") else {
        return 0.0;
    };
    let digits: String = transcoding_url[at + "starttimeticks=".len()..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse::<f64>().map_or(0.0, |ticks| ticks / 10_000_000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HLS: &str = "https://j.test/videos/x/master.m3u8?EnableSubtitlesInManifest=true&StartTimeTicks=600000000";

    #[test]
    fn the_manifest_loses_its_subtitles_and_gets_the_chosen_one() {
        let options = NativeStreamOptions {
            manifest_subtitles: Some(false),
            subtitle_stream_index: Some(3.0),
            ..NativeStreamOptions::default()
        };
        assert_eq!(
            native_stream_url(HLS, &options),
            "https://j.test/videos/x/master.m3u8?EnableSubtitlesInManifest=false&StartTimeTicks=600000000&SubtitleStreamIndex=3"
        );
        assert_eq!(
            native_stream_url("https://j.test/a?b=1", &options),
            "https://j.test/a?b=1&EnableSubtitlesInManifest=false&SubtitleStreamIndex=3"
        );
        assert_eq!(native_stream_url(HLS, &NativeStreamOptions::default()), HLS);
    }

    #[test]
    fn the_relay_carries_the_token_only_when_asked_and_absent() {
        let options = NativeStreamOptions {
            token_in_proxy_url: true,
            ..NativeStreamOptions::default()
        };
        assert_eq!(
            native_proxy_path("/videos/x/master.m3u8?a=1", &options, Some("j t")),
            "/videos/x/master.m3u8?a=1&api_key=j%20t"
        );
        assert_eq!(native_proxy_path("/x?ApiKey=k", &options, Some("t")), "/x?ApiKey=k");
        assert_eq!(
            native_proxy_path("/x", &NativeStreamOptions::default(), Some("t")),
            "/x"
        );
    }

    #[test]
    fn the_actual_start_is_read_in_the_url() {
        assert_eq!(actual_start_seconds(HLS), 60.0);
        assert_eq!(actual_start_seconds("/x?a=1"), 0.0);
    }
}
