//! Codes de langue : ISO 639-1 (« fr »), 639-2/B (« fre ») et 639-2/T
//! (« fra ») ramenés les uns aux autres.
//!
//! Portage à l'identique de `playback/langSubtags.ts` (offline-core). Les
//! lecteurs natifs (mpv, AVPlayer, ExoPlayer) rendent des codes à trois
//! lettres ; les préférences de l'utilisateur en portent d'autres. Une seule
//! table, partagée.

/// Chaque groupe : le code ISO 639-1 d'abord, le canonique 639-2/T en dernier.
pub const LANGUAGE_CODE_GROUPS: [&[&str]; 59] = [
    &["ja", "jpn"],
    &["fr", "fre", "fra"],
    &["en", "eng"],
    &["de", "ger", "deu"],
    &["es", "spa"],
    &["it", "ita"],
    &["pt", "por"],
    &["ru", "rus"],
    &["zh", "chi", "zho"],
    &["ko", "kor"],
    &["ar", "ara"],
    &["nl", "dut", "nld"],
    &["pl", "pol"],
    &["cs", "cze", "ces"],
    &["hu", "hun"],
    &["ro", "rum", "ron"],
    &["el", "gre", "ell"],
    &["tr", "tur"],
    &["he", "heb"],
    &["th", "tha"],
    &["vi", "vie"],
    &["hi", "hin"],
    &["uk", "ukr"],
    &["sv", "swe"],
    &["no", "nor"],
    &["da", "dan"],
    &["fi", "fin"],
    &["hr", "hrv"],
    &["sk", "slo", "slk"],
    &["sr", "srp", "scc"],
    &["bg", "bul"],
    &["sl", "slv"],
    &["is", "ice", "isl"],
    &["cy", "wel", "cym"],
    &["eu", "baq", "eus"],
    &["sq", "alb", "sqi"],
    &["hy", "arm", "hye"],
    &["ka", "geo", "kat"],
    &["mk", "mac", "mkd"],
    &["ms", "may", "msa"],
    &["my", "bur", "mya"],
    &["fa", "per", "fas"],
    &["bo", "tib", "bod"],
    &["la", "lat"],
    &["nb", "nob"],
    &["nn", "nno"],
    &["ta", "tam"],
    &["te", "tel"],
    &["id", "ind"],
    &["ca", "cat"],
    &["lt", "lit"],
    &["lv", "lav"],
    &["et", "est"],
    &["ml", "mal"],
    &["bn", "ben"],
    &["ur", "urd"],
    &["tl", "tgl", "fil"],
    &["sw", "swa"],
    &["af", "afr"],
];

/// Sous-tag primaire à 2 lettres d'un code de langue (« fre » / « fra » →
/// « fr »). `None` si le code est inconnu de la table et n'a pas deux lettres.
pub fn primary_lang_subtag(code: Option<&str>) -> Option<String> {
    let lower = code.filter(|code| !code.is_empty())?.to_lowercase();
    // Comme la table du TypeScript, écrite groupe après groupe : le dernier qui cite le code l'emporte.
    let listed = LANGUAGE_CODE_GROUPS
        .iter()
        .rev()
        .find(|group| group.contains(&lower.as_str()));
    match listed.and_then(|group| group.first()) {
        Some(primary) => Some((*primary).to_owned()),
        None => (lower.len() == 2 && lower.bytes().all(|byte| byte.is_ascii_lowercase())).then_some(lower),
    }
}
