//! La fabrication des ADRESSES : une base, un chemin, des paramètres.
//!
//! ⚠️ Un jeton ne se met JAMAIS dans les paramètres d'une requête : il va
//! dans un en-tête. Rien ici ne l'empêche — c'est à l'appelant de s'y tenir.

use crate::text::encode_uri_component;

/// L'adresse d'un serveur sans barre finale, prête à recevoir un chemin.
pub fn normalize_base_url(base_url: &str) -> &str {
    base_url.trim().trim_end_matches('/')
}

/// `a=1&b=x%20y` — chaque nom et chaque valeur encodés comme
/// `encodeURIComponent` (le `buildQuery` du moteur d'avant, sûr sous Hermes).
pub fn query_string<K: AsRef<str>, V: AsRef<str>>(query: &[(K, V)]) -> String {
    query
        .iter()
        .map(|(name, value)| {
            format!(
                "{}={}",
                encode_uri_component(name.as_ref()),
                encode_uri_component(value.as_ref())
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// `base` + `path` (+ `?paramètres`). `path` commence par `/`.
pub fn build_url<K: AsRef<str>, V: AsRef<str>>(base_url: &str, path: &str, query: &[(K, V)]) -> String {
    let mut url = format!("{}{path}", normalize_base_url(base_url));
    if !query.is_empty() {
        url.push(if path.contains('?') { '&' } else { '?' });
        url.push_str(&query_string(query));
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trailing_slash_never_doubles_the_path_separator() {
        assert_eq!(
            normalize_base_url(" https://jellyfin.test/jellyfin/ "),
            "https://jellyfin.test/jellyfin"
        );
    }

    #[test]
    fn parameters_are_encoded_like_encode_uri_component() {
        let query = [("SearchTerm", "l'été & moi"), ("Fields", "Genres,Overview")];
        assert_eq!(
            build_url("http://j.test/", "/Items", &query),
            "http://j.test/Items?SearchTerm=l'%C3%A9t%C3%A9%20%26%20moi&Fields=Genres%2COverview"
        );
        let none: [(&str, &str); 0] = [];
        assert_eq!(
            build_url("http://j.test", "/System/Info/Public", &none),
            "http://j.test/System/Info/Public"
        );
        assert_eq!(
            build_url("http://j.test", "/Items?a=1", &[("b", "2")]),
            "http://j.test/Items?a=1&b=2"
        );
    }
}
