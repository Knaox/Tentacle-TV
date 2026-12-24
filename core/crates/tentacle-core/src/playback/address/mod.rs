//! Les ADRESSES de média fabriquées par le moteur : images d'un titre,
//! planches de vignettes (trickplay), sous-titres — d'après la route de la
//! session (`context.jellyfin()` : Jellyfin en direct, ou le relais du serveur).
//!
//! Une adresse de média part dans une balise (`<img>`, `<video>`, mpv) qui ne
//! sait pas poser d'en-tête : en DIRECT, elle porte le jeton du compte
//! (`with_direct_api_key`, jamais journalisée) ; par le RELAIS, elle reste celle
//! du serveur (le web y est connu par son cookie). Portage de `buildImageUrl`
//! (api-client `urlBuilder.ts`) et de la résolution des adresses de média.

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinAccess, JellyfinRoute, with_direct_api_key};
use crate::playback::js_number::js_number_string;
use crate::playback::trickplay::build_trickplay_tile_url;
use crate::playback::url::{StreamUrlContext, StreamUrlOptions, build_stream_url, build_subtitle_url};
use crate::text::encode_uri_component;

/// Les types d'image d'un titre chez Jellyfin (valeurs de son API).
const IMAGE_TYPES: [&str; 8] = [
    "Primary",
    "Backdrop",
    "Logo",
    "Thumb",
    "Banner",
    "Art",
    "Screenshot",
    "Box",
];

/// Une image demandée. Les dimensions sont en points de l'écran ;
/// `density` (pixels par point, le budget d'images compris) les convertit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct MediaImageRequest {
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub quality: Option<f64>,
    pub tag: Option<String>,
    pub index: Option<f64>,
    /// 1 par défaut ; 0,65 en économie de données.
    pub density: Option<f64>,
    /// 100 par défaut ; 60 en économie de données.
    pub max_quality: Option<f64>,
}

/// Comment joindre les médias de la session : l'adresse, la route, le jeton.
#[derive(Clone, Debug)]
pub struct MediaAddressing {
    access: JellyfinAccess,
}

impl MediaAddressing {
    pub fn of(context: &CoreContext) -> Result<Self, Refusal> {
        Ok(Self {
            access: context.jellyfin()?.access().clone(),
        })
    }

    pub fn from_access(access: JellyfinAccess) -> Self {
        Self { access }
    }

    fn direct_token(&self) -> Option<&str> {
        match self.access.route {
            JellyfinRoute::Direct => self.access.token.as_deref(),
            JellyfinRoute::TentacleProxy => None,
        }
    }

    /// L'adresse de la session, sans rien d'autre.
    pub fn base_url(&self) -> &str {
        &self.access.base_url
    }

    /// L'adresse d'un chemin de Jellyfin pour une balise de média.
    pub fn resolve(&self, path_and_query: &str) -> String {
        let url = format!("{}{path_and_query}", self.access.base_url);
        match self.direct_token() {
            Some(token) => with_direct_api_key(&url, token),
            None => url,
        }
    }

    /// L'image d'un titre (`buildImageUrl`). `None` : un type ou un
    /// identifiant qui ne doit pas entrer dans un chemin.
    pub fn image_url(&self, item_id: &str, image_type: &str, request: &MediaImageRequest) -> Option<String> {
        if !IMAGE_TYPES.contains(&image_type) || !is_path_id(item_id) {
            return None;
        }
        let density = request.density.unwrap_or(1.0);
        let mut query: Vec<(String, String)> = Vec::new();
        let truthy = |value: Option<f64>| value.filter(|value| *value != 0.0 && !value.is_nan());
        if let Some(width) = truthy(request.width) {
            query.push(("maxWidth".into(), js_number_string((width * density).round())));
        }
        if let Some(height) = truthy(request.height) {
            query.push(("maxHeight".into(), js_number_string((height * density).round())));
        }
        if let Some(quality) = truthy(request.quality) {
            let max = request.max_quality.unwrap_or(100.0);
            query.push(("quality".into(), js_number_string(quality.min(max))));
        }
        if let Some(tag) = request.tag.as_deref().filter(|tag| !tag.is_empty()) {
            query.push(("tag".into(), tag.to_owned()));
        }
        let index = request.index.unwrap_or(0.0);
        let suffix = if index > 0.0 {
            format!("/{}", js_number_string(index))
        } else {
            String::new()
        };
        let query: Vec<String> = query
            .iter()
            .map(|(name, value)| format!("{}={}", encode_uri_component(name), encode_uri_component(value)))
            .collect();
        Some(self.resolve(&format!(
            "/Items/{item_id}/Images/{image_type}{suffix}?{}",
            query.join("&")
        )))
    }

    /// Un sous-titre servi à côté du flux (`getSubtitleUrl`) : en direct, chez
    /// Jellyfin avec le jeton ; par le relais, celui du serveur (le web par son
    /// cookie, une app native avec son jeton en `api_key`).
    pub fn subtitle_url(&self, item_id: &str, media_source_id: &str, stream_index: f64, format: &str) -> String {
        match self.access.route {
            JellyfinRoute::Direct => {
                let path = build_subtitle_url("", item_id, media_source_id, stream_index, format, None, true);
                self.resolve(&path)
            }
            JellyfinRoute::TentacleProxy => build_subtitle_url(
                &self.access.base_url,
                item_id,
                media_source_id,
                stream_index,
                format,
                self.access.token.as_deref(),
                self.access.with_credentials,
            ),
        }
    }

    /// L'adresse d'un flux qu'un lecteur fabrique lui-même (`getStreamUrl` :
    /// lecture directe, remux progressif ou HLS), d'après la route : en direct,
    /// la clé du compte en `ApiKey` (Jellyfin 12 refuse `api_key`).
    pub fn stream_url(&self, item_id: &str, options: &StreamUrlOptions) -> String {
        let context = StreamUrlContext {
            base_url: self.access.base_url.clone(),
            device_id: self.access.identity.device_id.clone(),
            access_token: self.access.token.clone(),
            use_credentials: self.access.with_credentials,
        };
        let built = build_stream_url(&context, item_id, Some(options));
        match self.direct_token() {
            Some(token) => with_direct_api_key(&built, token),
            None => built,
        }
    }

    /// La planche de vignettes `tile_index` à cette largeur.
    pub fn trickplay_tile_url(&self, item_id: &str, media_source_id: &str, width: f64, tile_index: f64) -> String {
        // En DIRECT c'est Jellyfin qui sert la planche, par SA route (`/Videos/…/Trickplay/…`) :
        // `/items/…/trickplay/…` est celle du relais de Tentacle (Jellyfin y répond 404). La clé
        // part en `ApiKey`, comme celle des flux (`resolve`) : `api_key` est l'authentification
        // HÉRITÉE, qu'un Jellyfin 10.11 neuf (ou 12) refuse — 401 sur chaque vignette (D-19).
        if self.access.route == JellyfinRoute::Direct {
            return self.resolve(&format!(
                "/Videos/{item_id}/Trickplay/{}/{}.jpg?mediaSourceId={}",
                js_number_string(width),
                js_number_string(tile_index),
                encode_uri_component(media_source_id)
            ));
        }
        let token = match self.access.route {
            JellyfinRoute::Direct => self.access.token.as_deref(),
            // Le relais d'une app native : le jeton du compte en paramètre ;
            // le web : son cookie suffit (aucun jeton gardé dans la page).
            JellyfinRoute::TentacleProxy if !self.access.with_credentials => self.access.token.as_deref(),
            JellyfinRoute::TentacleProxy => None,
        };
        build_trickplay_tile_url(
            &self.access.base_url,
            token,
            item_id,
            media_source_id,
            width,
            tile_index,
        )
    }
}

/// Un identifiant qui entre dans un chemin (`^[A-Za-z0-9-]{1,64}$`).
pub fn is_path_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}
