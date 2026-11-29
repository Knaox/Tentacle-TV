//! La recherche de GIF du chat (`useGifSearch.ts`) : le relais du serveur (`/api/gifs`, la clé Klipy
//! ne quitte jamais le serveur) — une requête vide rend les tendances, sinon la recherche. Un serveur
//! sans la route, un refus, une coupure : « non configuré », comme le web.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::session::SessionMode;

/// Un GIF de la grille : l'adresse du petit GIF (~220 px) sert d'aperçu ET de charge de `wt:gif`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtGifItem")]
pub struct GifItem {
    pub id: String,
    pub url: String,
    #[serde(default)]
    pub w: f64,
    #[serde(default)]
    pub h: f64,
}

/// La réponse du relais ; `error` : Klipy en panne (distinct d'une recherche sans résultat).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtGifsPayload")]
pub struct GifsPayload {
    #[serde(default)]
    pub configured: bool,
    #[serde(default)]
    pub results: Vec<GifItem>,
    #[serde(default)]
    pub error: bool,
}

/// La langue de Klipy d'après celle de l'interface (« fr », « en-US »…).
pub fn locale_of(language: &str) -> &'static str {
    if language.to_lowercase().starts_with("fr") {
        "fr_FR"
    } else {
        "en_US"
    }
}

/// L'adresse du relais pour cette recherche (requête déjà débarrassée de ses blancs).
pub fn path_of(query: &str, language: &str) -> String {
    let locale = locale_of(language);
    if query.is_empty() {
        format!("/api/gifs/featured?locale={locale}")
    } else {
        format!(
            "/api/gifs/search?q={}&locale={locale}",
            crate::text::encode_uri_component(query)
        )
    }
}

/// Les GIF de cette recherche ; en direct ou sans réponse lisible : « non configuré ».
pub async fn search(context: &CoreContext, query: &str, language: &str) -> GifsPayload {
    if context.session.mode() != Some(SessionMode::Server) {
        return GifsPayload::default();
    }
    let Ok(tentacle) = context.tentacle() else {
        return GifsPayload::default();
    };
    let path = path_of(crate::text::js_trim(query), language);
    tentacle.get::<GifsPayload>(&path).await.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requete_vide_tendances_sinon_recherche_encodee() {
        assert_eq!(path_of("", "fr"), "/api/gifs/featured?locale=fr_FR");
        assert_eq!(
            path_of("chat noir", "en-US"),
            "/api/gifs/search?q=chat%20noir&locale=en_US"
        );
        assert_eq!(locale_of("FR-ca"), "fr_FR");
        assert_eq!(locale_of("de"), "en_US");
    }

    #[test]
    fn reponse_du_relais() {
        let payload: GifsPayload = serde_json::from_value(serde_json::json!({
            "configured": true,
            "results": [{ "id": "a", "url": "https://x/a.gif", "w": 220, "h": 124 }]
        }))
        .unwrap();
        assert!(payload.configured && !payload.error);
        assert_eq!(payload.results[0].w, 220.0);
    }
}
