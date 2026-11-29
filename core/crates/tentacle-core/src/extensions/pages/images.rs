//! Les IMAGES d'une vue servies par l'extension (`ViewImage.auth` : un chemin du serveur, sous la
//! racine de l'extension) rendues AFFICHABLES pour un hôte qui ne joint ni cookie ni en-tête à une
//! image (le bureau GPUI : ses images partent d'un client HTTP à lui) : l'adresse devient absolue,
//! avec le jeton du compte en paramètre — que le relais des extensions accepte sur un GET et retire
//! avant de servir (`relayQueryAuth.ts`).
//!
//! Le jeton ne part QUE vers le serveur de la session et QUE sous `/api/plugins/` : une image d'un
//! hôte déclaré (`imageHosts`) ou tout autre texte est rendu tel quel. Ces adresses ne se
//! journalisent jamais. Aucune ligne propre à une extension.

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{normalize_base_url, with_direct_api_key};

/// Au-delà, le reste de la demande est ignoré (une vue porte 1 500 nœuds au plus).
pub const MAX_IMAGES: usize = 400;

/// La racine sous laquelle une image d'extension est servie par le serveur.
const PLUGINS_ROOT: &str = "/api/plugins/";

/// Une adresse d'image rendue affichable contre `base` et son jeton — règle pure.
pub fn displayable_image(url: &str, base: &str, token: Option<&str>) -> String {
    if !url.starts_with(PLUGINS_ROOT) {
        return url.to_owned();
    }
    let absolute = format!("{base}{url}");
    match token {
        Some(token) if !token.is_empty() => with_direct_api_key(&absolute, token),
        _ => absolute,
    }
}

/// Les adresses, dans l'ordre reçu. Sans serveur Tentacle : refus (`no_server`) — jamais un chemin
/// relatif rendu tel quel, que l'app garderait.
pub fn displayable_images(context: &CoreContext, urls: &[String]) -> Result<Vec<String>, Refusal> {
    let server = context.tentacle()?;
    let access = server.access();
    let base = normalize_base_url(&access.server_url).to_owned();
    Ok(urls
        .iter()
        .take(MAX_IMAGES)
        .map(|url| displayable_image(url, &base, access.token.as_deref()))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::displayable_image;

    const BASE: &str = "http://192.0.2.1:3001";

    #[test]
    fn a_plugin_route_becomes_absolute_with_the_account_token() {
        assert_eq!(
            displayable_image("/api/plugins/demo/logos/8.png", BASE, Some("jeton")),
            "http://192.0.2.1:3001/api/plugins/demo/logos/8.png?ApiKey=jeton"
        );
        assert_eq!(
            displayable_image("/api/plugins/demo/cover?size=2", BASE, Some("j t")),
            "http://192.0.2.1:3001/api/plugins/demo/cover?size=2&ApiKey=j%20t"
        );
    }

    #[test]
    fn the_token_never_leaves_the_plugin_root_nor_the_session_server() {
        let declared = "https://images.example.org/t/p/w342/m.jpg";
        assert_eq!(displayable_image(declared, BASE, Some("jeton")), declared);
        assert_eq!(
            displayable_image("/api/music/artwork/a", BASE, Some("jeton")),
            "/api/music/artwork/a"
        );
        assert_eq!(
            displayable_image("//evil.example/api/plugins/x", BASE, Some("jeton")),
            "//evil.example/api/plugins/x"
        );
    }

    #[test]
    fn without_a_token_the_address_is_only_made_absolute() {
        assert_eq!(
            displayable_image("/api/plugins/demo/a.png", BASE, None),
            "http://192.0.2.1:3001/api/plugins/demo/a.png"
        );
        assert_eq!(
            displayable_image("/api/plugins/demo/a.png", BASE, Some("")),
            "http://192.0.2.1:3001/api/plugins/demo/a.png"
        );
    }
}
