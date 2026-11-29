//! Lire un paramètre dans une `TranscodingUrl` de Jellyfin, quelle que soit
//! sa casse — les pendants des expressions rationnelles du TypeScript :
//! `[?&]nom=([^&]*)` et `[?&]nom=(\d+)`, sans casse.
//!
//! « Sans casse » vaut pour l'ASCII seulement, comme en JavaScript hors mode
//! Unicode : un caractère non ASCII ne s'y ramène jamais à une lettre ASCII.

use super::js_number_parse::js_number_from_text;
use super::js_uri::{MalformedUri, js_decode_uri_component};

/// Les valeurs brutes de chaque `?nom=` ou `&nom=` de l'URL, dans l'ordre :
/// de l'après-« = » jusqu'au « & » suivant (ou la fin).
fn raw_values<'a>(url: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    let bytes = url.as_bytes();
    (0..bytes.len()).filter_map(move |start| {
        if bytes[start] != b'?' && bytes[start] != b'&' {
            return None;
        }
        let equals = start + 1 + name.len();
        let found = bytes.get(start + 1..equals)?.eq_ignore_ascii_case(name.as_bytes());
        if !found || bytes.get(equals) != Some(&b'=') {
            return None;
        }
        let rest = url.get(equals + 1..)?;
        Some(rest.split('&').next().unwrap_or(rest))
    })
}

/// `/[?&]nom=([^&]*)/i.exec(url)?.[1]` : la valeur brute de la PREMIÈRE occurrence.
pub fn raw_param<'a>(url: &'a str, name: &'a str) -> Option<&'a str> {
    raw_values(url, name).next()
}

/// La valeur décodée de la première occurrence ; `None` : paramètre absent.
/// Une valeur vide reste une chaîne vide.
pub fn text_param(url: &str, name: &str) -> Result<Option<String>, MalformedUri> {
    raw_param(url, name).map(js_decode_uri_component).transpose()
}

/// `match?.[1] ? decodeURIComponent(match[1]) : null` : absent OU vide vaut `None`.
pub fn filled_param(url: &str, name: &str) -> Result<Option<String>, MalformedUri> {
    raw_param(url, name)
        .filter(|raw| !raw.is_empty())
        .map(js_decode_uri_component)
        .transpose()
}

/// `/[?&]nom=(\d+)/i` puis `Number(…)` : les chiffres de tête de la première
/// occurrence qui en a ; `None` : aucune.
pub fn digits_param(url: &str, name: &str) -> Option<f64> {
    raw_values(url, name).find_map(|raw| {
        let length = raw.bytes().take_while(u8::is_ascii_digit).count();
        (length > 0).then(|| js_number_from_text(raw.get(..length)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str =
        "/videos/x/master.m3u8?&DeviceId=d&videobitrate=1308000&AudioCodec=aac%2Cdts&Empty=&MaxWidth=12px";

    #[test]
    fn a_parameter_is_read_whatever_its_case_and_only_at_a_separator() {
        assert_eq!(raw_param(URL, "VideoBitrate"), Some("1308000"));
        assert_eq!(raw_param(URL, "DEVICEID"), Some("d"));
        assert_eq!(raw_param(URL, "Bitrate"), None);
        assert_eq!(raw_param(URL, "Codec"), None);
        assert_eq!(raw_param("/v?a=1&A=2", "a"), Some("1"));
        assert_eq!(raw_param("/v?xa=1&a", "a"), None);
    }

    #[test]
    fn text_is_decoded_and_an_empty_value_is_told_apart_from_a_missing_one() {
        assert_eq!(text_param(URL, "AudioCodec"), Ok(Some("aac,dts".to_owned())));
        assert_eq!(text_param(URL, "Empty"), Ok(Some(String::new())));
        assert_eq!(filled_param(URL, "Empty"), Ok(None));
        assert_eq!(text_param(URL, "Missing"), Ok(None));
        assert_eq!(text_param("/v?a=%E9", "a"), Err(MalformedUri));
        assert_eq!(filled_param("/v?a=%", "a"), Err(MalformedUri));
    }

    #[test]
    fn digits_are_the_leading_ones_of_the_first_occurrence_that_has_some() {
        assert_eq!(digits_param(URL, "VideoBitrate"), Some(1_308_000.0));
        assert_eq!(digits_param(URL, "MaxWidth"), Some(12.0));
        assert_eq!(digits_param(URL, "DeviceId"), None);
        assert_eq!(digits_param("/v?a=x&a=7&a=9", "a"), Some(7.0));
        assert_eq!(digits_param("/v?a=-5", "a"), None);
        assert_eq!(digits_param("/v?a=", "a"), None);
    }
}
