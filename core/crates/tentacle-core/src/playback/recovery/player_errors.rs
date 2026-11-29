//! Les erreurs du lecteur natif d'Apple TV (AVPlayer), classées.
//!
//! Portage à l'identique de `player/playerErrors.ts` (tv-core). Une erreur
//! AUDIO PASSAGÈRE n'est pas un refus du flux : la sortie a changé sous la
//! lecture (HDMI, AirPlay, ampli rallumé) ou le serveur audio a redémarré.
//! Prise pour un master refusé, elle faisait descendre la lecture en forme
//! muxée, puis en transcodage serveur — mesuré au simulateur sur un -66681.
//! Elle se rejoue à la MÊME forme ; une descente de qualité ne rendrait pas
//! la sortie audio.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_text::{contains_ignore_case, negative_codes};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AvPlayerErrorKind {
    AudioTransient,
    MasterRejected,
    Format,
    Other,
}

/// La sortie audio passagèrement indisponible.
const TRANSIENT_AUDIO_CODES: [f64; 5] = [
    -66681.0, // kAudioQueueErr_CannotStart : le périphérique audio reconfiguré
    -66680.0, // kAudioQueueErr_InvalidDevice : la sortie a changé sous la file audio
    -66671.0, // kAudioQueueErr_QueueInvalidated : le serveur audio a redémarré
    -66665.0, // kAudioQueueErr_CannotStartYet : la session audio n'est pas encore prête
    -11819.0, // AVErrorMediaServicesWereReset : les services média ont redémarré
];

/// Format ou conteneur illisible (-11828), opération refusée (-11800).
const FORMAT_CODES: [f64; 2] = [-11828.0, -11800.0];
/// `/format|codec|cannot open|decode/i`.
const FORMAT_TEXT: [&str; 4] = ["format", "codec", "cannot open", "decode"];

/// - `audioTransient` : à rejouer à la même forme (`AUDIO_RETRY_DELAYS_MS`) ;
/// - `masterRejected` : le flux de PrismCore (bouclage local) refusé — la
///   forme muxée, puis le transcodage. Quel que soit le code : la règle tenait
///   une LISTE (-11868 / -11848 / -1002), et un 4K Dolby Vision dont les deux
///   pistes audio passent par le pont EAC3 échouait en -16170, qui n'y
///   figurait pas. On ne sait pas d'avance ce qu'AVPlayer reproche à un flux
///   qu'on fabrique soi-même ; la boucle est bornée en aval ;
/// - `format` : hors PrismCore, un codec ou un conteneur illisible (-11828),
///   une opération refusée (-11800) — le transcodage ;
/// - `other` : le reste, dit tel quel.
///
/// Les codes que porte une erreur : le sien, et ceux du texte — AVFoundation
/// enrobe d'ordinaire l'OSStatus d'origine dans un -11800 et ne le dit que
/// dans la raison (« An unknown error occurred (-66681) »).
pub fn classify_av_player_error(code: Option<f64>, text: &str, loopback: bool) -> AvPlayerErrorKind {
    let transient = |candidate: &f64| TRANSIENT_AUDIO_CODES.contains(candidate);
    if code.iter().any(transient) || negative_codes(text).iter().any(transient) {
        return AvPlayerErrorKind::AudioTransient;
    }
    if loopback {
        return AvPlayerErrorKind::MasterRejected;
    }
    let format_code = code.is_some_and(|code| FORMAT_CODES.contains(&code));
    if format_code || FORMAT_TEXT.iter().any(|word| contains_ignore_case(text, word)) {
        return AvPlayerErrorKind::Format;
    }
    AvPlayerErrorKind::Other
}

/// Le marqueur d'une erreur audio passagère, de la surface au gestionnaire.
pub const AUDIO_TRANSIENT_ERROR: &str = "AUDIO_TRANSIENT";

pub fn is_audio_transient_error(error: &str) -> bool {
    error.starts_with(AUDIO_TRANSIENT_ERROR)
}

/// Les nouvelles tentatives d'un même incident audio, à la même forme : leurs
/// délais. Jamais tout de suite : le périphérique reste absent quelques
/// secondes (mesuré : la forme muxée ouverte 1 s après l'erreur a échoué à
/// son tour, 3 s plus tard). Au-delà, l'erreur est DITE — une sortie qui ne
/// revient pas n'est pas l'affaire du flux. L'incident se clôt quand la
/// lecture avance.
pub const AUDIO_RETRY_DELAYS_MS: [f64; 3] = [1500.0, 4000.0, 8000.0];

/// Le délai de la tentative `attempt` (0 pour la première), ou `None` : budget
/// épuisé. Un rang qui n'est pas un entier ne désigne aucune tentative
/// (JavaScript y lit une case absente).
pub fn audio_retry_delay(attempt: f64) -> Option<f64> {
    AUDIO_RETRY_DELAYS_MS
        .iter()
        .zip([0.0, 1.0, 2.0])
        .find(|(_, rank)| *rank == attempt)
        .map(|(delay, _)| *delay)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    use AvPlayerErrorKind::{AudioTransient, Format, MasterRejected, Other};

    #[test]
    fn a_transient_audio_error_is_replayed_even_wrapped_in_a_generic_code() {
        let trace = "The operation couldn’t be completed. (CoreMediaErrorDomain error -66681.)";
        assert_eq!(classify_av_player_error(Some(-66681.0), trace, true), AudioTransient);
        let wrapped = "The operation could not be completed — An unknown error occurred (-66681)";
        assert_eq!(classify_av_player_error(Some(-11800.0), wrapped, false), AudioTransient);
        for code in [-66680.0, -66671.0, -66665.0, -11819.0] {
            assert_eq!(classify_av_player_error(Some(code), "", true), AudioTransient);
        }
    }

    #[test]
    fn the_rest_does_not_change() {
        assert_eq!(classify_av_player_error(Some(-16170.0), "", true), MasterRejected);
        assert_eq!(classify_av_player_error(Some(-11828.0), "", false), Format);
        assert_eq!(classify_av_player_error(None, "Cannot Open", false), Format);
        let refused = "Could not connect to the server.";
        assert_eq!(classify_av_player_error(Some(-1004.0), refused, false), Other);
        // Un nombre du texte qui n'est pas un code ne trompe pas.
        assert_eq!(
            classify_av_player_error(Some(-1004.0), "port 66681 refused", false),
            Other
        );
    }

    #[test]
    fn the_marker_is_recognised_and_three_spaced_retries_then_the_error_is_said() {
        assert!(is_audio_transient_error("AUDIO_TRANSIENT code=-66681"));
        assert!(!is_audio_transient_error("PRISM_MASTER_REJECTED"));
        assert_eq!(audio_retry_delay(0.0), Some(1500.0));
        assert_eq!(audio_retry_delay(2.0), Some(8000.0));
        assert_eq!(audio_retry_delay(3.0), None);
        assert_eq!(audio_retry_delay(-1.0), None);
        assert_eq!(audio_retry_delay(0.5), None);
    }

    #[derive(Deserialize)]
    struct Input {
        #[serde(default)]
        code: Option<f64>,
        text: String,
        loopback: bool,
        attempt: f64,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.playerErrors.cases.json");
        assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let actual = json!({
                "kind": classify_av_player_error(input.code, &input.text, input.loopback),
                "transient": is_audio_transient_error(&input.text),
                "delay": audio_retry_delay(input.attempt),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
