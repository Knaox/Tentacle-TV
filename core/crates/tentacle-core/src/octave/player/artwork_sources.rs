//! L'adresse AFFICHABLE d'une pochette pour un hôte qui ne joint ni cookie ni en-tête à une image
//! (le bureau GPUI : ses images partent d'un client HTTP à lui) — `artworkSrcOf` du web, côté bureau
//! (`music/octave/components/artworkSrc.ts`) :
//!
//! - un chemin du serveur de la session (`/api/music/artwork/<id>?tag=…`) devient ABSOLU, avec le
//!   jeton en `ApiKey` (une `<img>` du bureau CEF fait de même : `elementSourceUrl`) ;
//! - une adresse absolue de la racine de la session reçoit aussi le jeton ;
//! - une adresse d'un AUTRE hôte reste telle quelle, SANS jeton (il ne quitte jamais la session) ;
//! - un autre schéma (`data:`, `file:`, `tentacle:`) reste tel quel.

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{normalize_base_url, with_direct_api_key};
use crate::octave::net::{MusicProvider, music_provider};

/// La racine de la musique de la session et son jeton (absent : rien à joindre).
fn root(context: &CoreContext) -> Option<(String, Option<String>)> {
    match music_provider(context).ok()? {
        MusicProvider::Jellyfin => {
            let jellyfin = context.jellyfin().ok()?;
            let access = jellyfin.access();
            Some((normalize_base_url(&access.base_url).to_owned(), access.token.clone()))
        }
        MusicProvider::Tentacle => {
            let server = context.tentacle().ok()?;
            let access = server.access();
            Some((normalize_base_url(&access.server_url).to_owned(), access.token.clone()))
        }
    }
}

/// Une adresse rendue affichable contre `base` (et son jeton) — règle pure.
pub fn displayable(url: &str, base: &str, token: Option<&str>) -> String {
    let scheme = url
        .split_once(':')
        .map(|(scheme, _)| scheme.to_ascii_lowercase())
        .filter(|scheme| !scheme.is_empty() && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c)));
    let absolute = match scheme.as_deref() {
        Some("http" | "https") => url.to_owned(),
        Some(_) => return url.to_owned(),
        None if url.starts_with('/') && !url.starts_with("//") => format!("{base}{url}"),
        None => return url.to_owned(),
    };
    let ours = absolute.starts_with(&format!("{base}/"));
    match token {
        Some(token) if ours && !token.is_empty() => with_direct_api_key(&absolute, token),
        _ => absolute,
    }
}

/// Les adresses, dans l'ordre reçu. Sans séance prête (pas de session, ou serveur dont les
/// capacités ne sont pas encore lues) : REFUS `no_session` — jamais un chemin relatif rendu tel
/// quel, que le bureau gardait pour toujours (D-48, « plus aucune pochette »).
pub fn artwork_sources(context: &CoreContext, urls: Vec<String>) -> Result<Vec<String>, Refusal> {
    let (base, token) = root(context).ok_or(Refusal("no_session"))?;
    Ok(urls
        .iter()
        .map(|url| displayable(url, &base, token.as_deref()))
        .collect())
}

/// De quoi rendre affichables les pochettes d'une vue, la racine de la session lue une fois ; sans séance prête : rien.
pub fn shown_artwork(context: &CoreContext) -> impl Fn(&str) -> Option<String> {
    let root = root(context);
    move |url| {
        let (base, token) = root.as_ref()?;
        (!url.is_empty()).then(|| displayable(url, base, token.as_deref()))
    }
}

#[cfg(test)]
mod tests {
    use super::displayable;

    const BASE: &str = "http://192.0.2.1:3001";

    #[test]
    fn un_chemin_du_serveur_devient_absolu_avec_le_jeton() {
        assert_eq!(
            displayable("/api/music/artwork/abc?tag=t1", BASE, Some("jeton")),
            "http://192.0.2.1:3001/api/music/artwork/abc?tag=t1&ApiKey=jeton"
        );
    }

    #[test]
    fn un_autre_hote_ne_recoit_jamais_le_jeton() {
        let other = "https://images.example.org/a.jpg";
        assert_eq!(displayable(other, BASE, Some("jeton")), other);
    }

    #[test]
    fn la_racine_de_la_session_recoit_le_jeton_et_les_autres_schemas_restent() {
        assert_eq!(
            displayable("http://192.0.2.1:3001/Items/x/Images/Primary?tag=t", BASE, Some("j")),
            "http://192.0.2.1:3001/Items/x/Images/Primary?tag=t&ApiKey=j"
        );
        assert_eq!(
            displayable("data:image/png;base64,AA", BASE, Some("j")),
            "data:image/png;base64,AA"
        );
        assert_eq!(displayable("/api/x", BASE, None), "http://192.0.2.1:3001/api/x");
    }
}
