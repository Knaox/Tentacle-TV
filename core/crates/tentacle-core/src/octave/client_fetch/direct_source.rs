//! Le flux DIRECT d'un titre que l'appareil a résolu lui-même (requêtes
//! déléguées) — le port de `directSource.ts` (mobile) et de
//! `direct_source.h` (coquille) : l'URL de la source ne vaut que depuis la
//! connexion qui l'a obtenue, le serveur ne peut pas la relayer. L'hôte la lit
//! donc en direct (`open: "direct"`), SANS les en-têtes du serveur, et garde le
//! flux du serveur en repli (`fallbackUrl`, marqué `direct=failed` :
//! l'extension y oublie la source de l'appareil).
//!
//! Adopté seulement si : l'hôte sait le lire (`direct_streams`), la source
//! vient d'une extension, l'hôte du flux est dans les `mediaHosts` qu'ELLE
//! déclare, en https, et l'URL vit encore 30 s au moins. Sinon `direct` est
//! retiré : le serveur joue, comme avant. Pur : manifestes et heure donnés.

use serde_json::Value;
use url::Url;

use super::policy::{ClientFetchManifest, allowed_url};

const MIN_LIFE_MS: f64 = 30_000.0;

/// `ext:<extension>:<identifiant>` → l'extension ; rien pour la bibliothèque.
pub fn plugin_of_track(track_key: &str) -> Option<&str> {
    let rest = track_key.strip_prefix("ext:")?;
    let (plugin, _) = rest.split_once(':')?;
    let shaped = (1..=64).contains(&plugin.len())
        && plugin
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte));
    shaped.then_some(plugin)
}

/// Le signal d'échec du flux direct (`PlaybackSource.direct`) sur l'adresse du serveur —
/// `searchParams.set("direct", "failed")` : la première `direct` prend la valeur à sa place,
/// les autres partent ; sans elle, ajoutée au bout.
pub fn with_direct_failed(url: &str) -> Option<String> {
    let mut parsed = Url::parse(url).ok()?;
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut placed = false;
    for (name, value) in parsed.query_pairs() {
        if name != "direct" {
            pairs.push((name.into_owned(), value.into_owned()));
        } else if !placed {
            placed = true;
            pairs.push(("direct".to_owned(), "failed".to_owned()));
        }
    }
    if !placed {
        pairs.push(("direct".to_owned(), "failed".to_owned()));
    }
    parsed.query_pairs_mut().clear().extend_pairs(pairs);
    Some(parsed.to_string())
}

/// La source adoptée en flux direct, rendue au serveur : son adresse de repli, les en-têtes d'origine.
pub fn through_the_server(source: &Value) -> Value {
    let mut back = source.clone();
    if let Some(fields) = back.as_object_mut() {
        fields.remove("open");
        if let Some(url) = fields.remove("fallbackUrl") {
            fields.insert("url".to_owned(), url);
        }
    }
    back
}

/// L'adresse du flux direct que porte cette source, si elle en est un.
pub fn direct_url(source: &Value) -> Option<&str> {
    (source.get("open").and_then(Value::as_str) == Some("direct"))
        .then(|| source.get("url").and_then(Value::as_str))
        .flatten()
}

/// La source, passée en flux direct quand il est adopté ; `direct` retiré dans tous les cas.
pub fn with_direct_source(
    source: &Value,
    track_key: Option<&str>,
    direct_streams: bool,
    manifest: impl Fn(&str) -> Option<ClientFetchManifest>,
    now_ms: f64,
) -> Value {
    let Some(fields) = source.as_object() else {
        return source.clone();
    };
    let Some(direct) = fields.get("direct") else {
        return source.clone();
    };
    let mut rest = fields.clone();
    rest.remove("direct");
    let server_url = rest.get("url").and_then(Value::as_str).unwrap_or("");
    let from_plugin = rest.get("origin").and_then(Value::as_str) == Some("plugin");
    let plugin = track_key.and_then(plugin_of_track);
    // `expiresAt === null || expiresAt > now + 30 s` : absente, elle ne vaut pas « sans fin ».
    let fresh = match direct.get("expiresAt") {
        Some(Value::Null) => true,
        at => at.and_then(Value::as_f64).is_some_and(|at| at > now_ms + MIN_LIFE_MS),
    };
    let lower = server_url.to_ascii_lowercase();
    let absolute = lower.starts_with("https://") || lower.starts_with("http://");
    let direct_url = direct.get("url").and_then(Value::as_str);
    let adopted = match (direct_streams && from_plugin && fresh && absolute, plugin, direct_url) {
        (true, Some(plugin), Some(url)) => manifest(plugin)
            .filter(|manifest| allowed_url(url, &manifest.media_hosts).is_some())
            .and_then(|_| Some((url.to_owned(), with_direct_failed(server_url)?))),
        _ => None,
    };
    if let Some((url, fallback)) = adopted {
        rest.insert("url".to_owned(), Value::from(url));
        rest.insert("open".to_owned(), Value::from("direct"));
        rest.insert("fallbackUrl".to_owned(), Value::from(fallback));
    }
    Value::Object(rest)
}
