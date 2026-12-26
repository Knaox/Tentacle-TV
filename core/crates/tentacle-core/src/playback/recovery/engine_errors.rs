//! Les erreurs des lecteurs d'un téléphone, lues dans leur propre vocabulaire et rendues dans celui du modèle : un
//! statut HTTP s'il se devine, une nature d'échec, et ce qui ira dans « Détails » (le lecteur, son code).
//!
//! Portage à l'identique de `mpvFailure` et `nativeVideoFailure` (`problems/engineErrors.ts`, shared) : mpv par son
//! message, AVPlayer et ExoPlayer par l'objet que rend react-native-video.

use serde_json::Value;

use super::diagnosis_types::{PlaybackEngineFailure, PlaybackFailureKind as Kind};
use super::js_text::{contains_ignore_case, is_word_byte, negative_codes};
use crate::playback::js_number::js_number_string;
use crate::playback::problems::kind_from_text;

const MPV_ENGINE: [&str; 5] = [
    "output initialization failed",
    "rendu impossible",
    "render context",
    "vo_init",
    "ao_init",
];
const MPV_DECODE: [&str; 5] = [
    "unrecognized file format",
    "no audio or video data played",
    "nothing to play",
    "could not decode",
    "codec",
];
/// `/…\s+(?:Not Found|Forbidden|…)/i`.
const HTTP_REASONS: [&str; 6] = [
    "Not Found",
    "Forbidden",
    "Unauthorized",
    "Internal Server Error",
    "Bad Gateway",
    "Service Unavailable",
];

fn says(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| contains_ignore_case(text, word))
}

/// Un statut de trois chiffres au début de `text`, d'une des familles permises, fini là.
fn status_at(text: &[u8], families: std::ops::RangeInclusive<u8>) -> Option<f64> {
    let digits = text.get(..3)?;
    let whole = digits.iter().all(u8::is_ascii_digit) && !text.get(3).copied().is_some_and(is_word_byte);
    (whole && families.contains(&(digits[0] - b'0'))).then(|| {
        digits
            .iter()
            .fold(0.0, |value, digit| value * 10.0 + f64::from(digit - b'0'))
    })
}

fn starts(text: &[u8], word: &str) -> bool {
    text.get(..word.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(word.as_bytes()))
}

fn skip(text: &[u8], also: &[u8]) -> usize {
    text.iter()
        .take_while(|byte| byte.is_ascii_whitespace() || also.contains(byte))
        .count()
}

/// « HTTP 404 », « HTTP error: 500 ».
fn http_status(text: &[u8]) -> Option<f64> {
    if !starts(text, "HTTP") {
        return None;
    }
    let rest = &text[4..];
    let spaces = skip(rest, b"");
    let after_error = (spaces > 0 && starts(&rest[spaces..], "error")).then(|| &rest[spaces + 5..]);
    after_error
        .into_iter()
        .chain([rest])
        .find_map(|rest| status_at(&rest[skip(rest, b":")..], 1..=5))
}

/// Le statut qu'un message porte : « HTTP 404 », « Response code: 500 », « 403 Forbidden ».
pub fn status_from_text(text: &str) -> Option<f64> {
    let bytes = text.as_bytes();
    (0..bytes.len()).find_map(|at| {
        // Au début d'un mot.
        if !is_word_byte(bytes[at]) || (at > 0 && is_word_byte(bytes[at - 1])) {
            return None;
        }
        let here = &bytes[at..];
        let code = || {
            let rest = here
                .get("Response code:".len()..)
                .filter(|_| starts(here, "Response code:"))?;
            status_at(&rest[skip(rest, b"")..], 1..=5)
        };
        let reason = || {
            let status = status_at(here, 4..=5)?;
            let spaces = skip(&here[3..], b"");
            let rest = &here[3 + spaces..];
            (spaces > 0 && HTTP_REASONS.iter().any(|reason| starts(rest, reason))).then_some(status)
        };
        http_status(here).or_else(code).or_else(reason)
    })
}

fn joined(parts: [Option<&str>; 2]) -> String {
    let told = parts.into_iter().flatten().filter(|part| !part.is_empty());
    told.collect::<Vec<_>>().join(" — ")
}

/// Le message d'une fin de fichier en erreur, ou d'un rendu qui ne démarre pas. « loading failed » ne dit pas
/// POURQUOI : ni statut, ni nature — la sonde du flux tranchera.
pub fn mpv_failure(message: &str) -> PlaybackEngineFailure {
    let kind = if says(message, &MPV_ENGINE) {
        Some(Kind::Engine)
    } else if says(message, &MPV_DECODE) || super::js_text::contains_whole_word(message, "unsupported") {
        Some(Kind::Decode)
    } else {
        kind_from_text(Some(message), None)
    };
    PlaybackEngineFailure {
        status: status_from_text(message),
        kind,
        engine: "mpv".to_owned(),
        code: None,
        message: Some(message.to_owned()),
    }
}

/// `NSURLErrorDomain`, CoreMedia et AVFoundation → nature.
fn av_kind(code: f64) -> Option<Kind> {
    let is = |codes: &[f64]| codes.contains(&code);
    if is(&[-1009.0, -1004.0, -1003.0, -1005.0, -1006.0, -1018.0, -1020.0]) {
        Some(Kind::Network)
    } else if is(&[-1001.0]) {
        Some(Kind::Timeout)
    } else if is(&[-1022.0]) {
        Some(Kind::Cleartext)
    } else if is(&[-1100.0]) {
        Some(Kind::NotFound)
    } else if (-1206.0..=-1200.0).contains(&code) {
        Some(Kind::Tls)
    } else if is(&[-12889.0, -12971.0]) {
        Some(Kind::Timeout)
    } else if is(&[
        -11828.0, -11829.0, -11821.0, -11833.0, -11838.0, -11839.0, -12642.0, -16170.0, -16172.0,
    ]) {
        Some(Kind::Decode)
    } else {
        None
    }
}

/// Les refus HTTP d'une ressource HLS, selon CoreMedia.
fn av_status(code: f64) -> Option<f64> {
    [(-12938.0, 404.0), (-12660.0, 403.0), (-12937.0, 401.0)]
        .into_iter()
        .find(|(known, _)| *known == code)
        .map(|(_, status)| status)
}

fn field<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload.get(key).and_then(Value::as_str)
}

fn av_player_failure(payload: &Value) -> PlaybackEngineFailure {
    let said = field(payload, "localizedDescription").or_else(|| field(payload, "error"));
    let message = joined([said, field(payload, "localizedFailureReason")]);
    let code = payload.get("code").and_then(Value::as_f64);
    // Le sien, et ceux du texte : l'OSStatus d'origine voyage souvent dans la raison d'un -11800.
    let codes: Vec<f64> = code.into_iter().chain(negative_codes(&message)).collect();
    let status = status_from_text(&message).or_else(|| codes.iter().find_map(|code| av_status(*code)));
    let kind = codes.iter().find_map(|code| av_kind(*code));
    PlaybackEngineFailure {
        status,
        kind: kind.or_else(|| kind_from_text(Some(&message), None)),
        engine: "AVPlayer".to_owned(),
        code: code.map(|code| {
            let domain = field(payload, "domain").unwrap_or_default();
            format!("{domain} {}", js_number_string(code)).trim().to_owned()
        }),
        message: Some(message),
    }
}

/// « 22004 » → 2004 : react-native-video préfixe d'un « 2 » le code de `PlaybackException`.
fn exo_code(raw: &str) -> Option<u32> {
    if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let own = raw.strip_prefix('2').filter(|_| raw.len() == 5).unwrap_or(raw);
    own.parse().ok()
}

fn exo_kind(code: Option<u32>, message: &str) -> Option<Kind> {
    let by_code = code.and_then(|code| match code {
        1003 | 2002 => Some(Kind::Timeout),
        2001 => Some(Kind::Network),
        2005 => Some(Kind::NotFound),
        2007 => Some(Kind::Cleartext),
        3001..=3004 | 4001..=4005 | 5001 | 5002 => Some(Kind::Decode),
        _ => None,
    });
    let named = |names: &[&str]| names.iter().any(|name| message.contains(name));
    by_code.or_else(|| {
        if named(&["ERROR_CODE_IO_NETWORK_CONNECTION_FAILED"]) {
            Some(Kind::Network)
        } else if named(&["ERROR_CODE_IO_NETWORK_CONNECTION_TIMEOUT", "ERROR_CODE_TIMEOUT"]) {
            Some(Kind::Timeout)
        } else if named(&["ERROR_CODE_IO_FILE_NOT_FOUND"]) {
            Some(Kind::NotFound)
        } else if named(&["ERROR_CODE_IO_CLEARTEXT_NOT_PERMITTED"]) {
            Some(Kind::Cleartext)
        } else if named(&["ERROR_CODE_PARSING_", "ERROR_CODE_DECOD", "ERROR_CODE_AUDIO_TRACK"]) {
            Some(Kind::Decode)
        } else {
            None
        }
    })
}

fn exo_player_failure(payload: &Value) -> PlaybackEngineFailure {
    let message = joined([field(payload, "errorString"), field(payload, "errorException")]);
    let code = field(payload, "errorCode");
    let kind = exo_kind(code.and_then(exo_code), &message);
    PlaybackEngineFailure {
        status: status_from_text(&message),
        kind: kind.or_else(|| kind_from_text(Some(&message), None)),
        engine: "ExoPlayer".to_owned(),
        code: code.map(str::to_owned),
        message: Some(message),
    }
}

/// Une erreur de react-native-video, quel que soit le système : la forme d'Android (`errorCode`, `errorString`) ou
/// celle d'iOS (`code`, `domain`).
pub fn system_player_failure(event: &Value) -> PlaybackEngineFailure {
    let payload = event.get("error").filter(|inner| !inner.is_null()).unwrap_or(event);
    if field(payload, "errorCode").is_some() || field(payload, "errorString").is_some() {
        exo_player_failure(payload)
    } else {
        av_player_failure(payload)
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;

    #[test]
    fn a_status_is_read_in_three_ways_of_writing_it() {
        for (text, status) in [
            ("HTTP 404", Some(404.0)),
            ("https: HTTP error 503 (x)", Some(503.0)),
            ("Response code: 500", Some(500.0)),
            ("le serveur a dit 403 Forbidden", Some(403.0)),
            ("403 fois", None),
            ("HTTP 4045", None),
            ("XHTTP 404", None),
        ] {
            assert_eq!(status_from_text(text), status, "{text}");
        }
    }

    #[derive(Deserialize)]
    struct Input {
        #[serde(default)]
        mpv: Option<String>,
        #[serde(default)]
        video: Value,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("playback/recovery.engineErrors.cases.json");
        assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
        for case in cases {
            let failure = match &case.input.mpv {
                Some(message) => mpv_failure(message),
                None => system_player_failure(&case.input.video),
            };
            let told = serde_json::to_value(failure).unwrap_or_default();
            assert!(
                parity::same_json_lenient(&told, &case.expected),
                "{}\n  moteur  : {told}\n  attendu : {}",
                case.name,
                case.expected
            );
        }
    }
}
