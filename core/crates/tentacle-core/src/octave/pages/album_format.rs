//! La QUALITÉ d'une parution — `shared/octave/pages/albumModel.ts` › `bestFormat` : la meilleure des formats
//! de ses titres (`MusicAudioFormat`) — sans perte d'abord, puis la profondeur, la fréquence, le débit ; à
//! égalité, le premier.

use serde_json::Value;

fn score(format: &Value) -> f64 {
    let number = |key: &str| format[key].as_f64().unwrap_or(0.0);
    (if format["lossless"].as_bool().unwrap_or(false) {
        1e9
    } else {
        0.0
    }) + number("bitDepth") * 1e6
        + number("sampleRate")
        + number("bitrate") / 1e3
}

/// Les formats des titres (`null` pour un titre sans format) → le meilleur, ou rien.
pub fn best_format(formats: &[Value]) -> Option<Value> {
    let mut best: Option<&Value> = None;
    for format in formats.iter().filter(|format| format.is_object()) {
        if best.is_none_or(|best| score(format) > score(best)) {
            best = Some(format);
        }
    }
    best.cloned()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::best_format;

    #[test]
    fn sans_perte_puis_profondeur_frequence_debit_et_le_premier_a_egalite() {
        let mp3 = json!({ "codec": "mp3", "lossless": false, "bitrate": 320_000, "sampleRate": 44_100 });
        let flac = json!({ "codec": "flac", "lossless": true, "bitDepth": 16, "sampleRate": 44_100 });
        let hires = json!({ "codec": "flac", "lossless": true, "bitDepth": 24, "sampleRate": 96_000 });
        assert_eq!(
            best_format(&[mp3.clone(), json!(null), flac.clone()]),
            Some(flac.clone())
        );
        assert_eq!(best_format(&[flac.clone(), hires.clone(), mp3]), Some(hires));
        let twin = json!({ "codec": "alac", "lossless": true, "bitDepth": 16, "sampleRate": 44_100 });
        assert_eq!(best_format(&[flac.clone(), twin]), Some(flac));
        assert_eq!(best_format(&[json!(null)]), None);
    }
}
