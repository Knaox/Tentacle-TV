//! L'ADRESSE D'UN SERVEUR, DITE À L'ÉCRAN (H-16) : là où l'on dit à quel serveur on est relié
//! (connexion, « Qui regarde ? », Réglages, menu du compte), l'adresse EXACTE — l'hôte ET son
//! chemin (`maison.fr/jellyfin`), sans le protocole ni la barre finale. L'hôte seul
//! (`new URL(url).host`, l'écran d'avant) cachait le chemin : deux serveurs du même domaine se
//! confondaient, et l'on ne savait plus à quel serveur on était relié.

/// `https://maison.fr/jellyfin/` → `maison.fr/jellyfin` ; `http://192.168.1.20:8096` →
/// `192.168.1.20:8096`. Ni requête ni ancre (elles ne désignent pas le serveur) ; les
/// identifiants d'une adresse (`user:pass@`) ne s'affichent jamais.
pub fn server_address_label(url: &str) -> String {
    let url = url.trim();
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let rest = rest.split(['?', '#']).next().unwrap_or(rest);
    let (authority, path) = rest.split_once('/').map_or((rest, ""), |(host, path)| (host, path));
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let path = path.trim_end_matches('/');
    if path.is_empty() {
        host.to_owned()
    } else {
        format!("{host}/{path}")
    }
}

#[cfg(test)]
mod tests {
    use super::server_address_label;

    #[test]
    fn the_exact_address_keeps_its_path_and_drops_the_protocol() {
        assert_eq!(server_address_label("https://maison.fr/jellyfin"), "maison.fr/jellyfin");
        assert_eq!(
            server_address_label("https://maison.fr/jellyfin/"),
            "maison.fr/jellyfin"
        );
        assert_eq!(server_address_label("http://192.168.1.20:8096"), "192.168.1.20:8096");
        assert_eq!(server_address_label("http://192.168.1.20:8096/"), "192.168.1.20:8096");
        assert_eq!(
            server_address_label("https://tentacle.example.com/a/b//"),
            "tentacle.example.com/a/b"
        );
        assert_eq!(server_address_label("  maison.fr/tv  "), "maison.fr/tv");
    }

    #[test]
    fn neither_query_fragment_nor_credentials_are_shown() {
        assert_eq!(server_address_label("https://maison.fr/jf?x=1#y"), "maison.fr/jf");
        assert_eq!(server_address_label("https://moi:secret@maison.fr/jf"), "maison.fr/jf");
        assert_eq!(server_address_label("https://[::1]:8096/jf"), "[::1]:8096/jf");
    }

    #[test]
    fn a_list_of_servers_is_labelled_through_the_door() {
        let reply = crate::host::testing::TestHost::new().ask(serde_json::json!({ "domain": "session",
            "type": "serverAddressLabels", "urls": ["https://maison.fr/jellyfin/", "http://192.168.1.20:8096"] }));
        assert_eq!(
            reply["data"],
            serde_json::json!(["maison.fr/jellyfin", "192.168.1.20:8096"]),
            "{reply}"
        );
    }
}
