//! UNE POCHETTE PRÊTE : son adresse entière, et ce qu'il faut savoir pour la demander.
//!
//! - `uri` : l'adresse absolue, SANS jeton. C'est aussi sa clé : une session renouvelée, un démarrage hors ligne retrouvent
//!   l'image déjà vue. Rien de secret ne part donc sur le disque avec une rangée gardée ;
//! - `ours` : elle est au serveur de la session, `ArtworkAccess::signature` se joint à elle ; une image d'un autre hôte ne
//!   reçoit jamais rien ;
//! - `steps` : une pochette importée existe en plusieurs tailles, la plus petite qui couvre sa place suffit.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::normalize_base_url;
use crate::octave::mode::paths::encode_uri_component;
use crate::octave::player::artwork_sources::displayable;
use crate::session::SessionMode;

/// Une pochette importée : ses tailles, en pixels (`RELEASE_ART_SIZES`).
const RELEASE_STEPS: [u32; 3] = [300, 700, 1_200];
const RELEASE_ART: &str = "/music/releases/art/";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveRowArtworkStep")]
pub struct ArtworkStep {
    /// Elle couvre une place de tant de pixels réels.
    pub px: u32,
    pub uri: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveRowArtwork")]
pub struct RowArtwork {
    pub uri: String,
    /// Au serveur de la session : `octave.artworkAccess` dit ce qui se joint à l'adresse.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub ours: bool,
    /// De la plus petite à la plus grande ; aucune ne suffit : `uri`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ArtworkStep>>")]
    pub steps: Vec<ArtworkStep>,
}

/// Ce qui se joint à une adresse du serveur de la session (`octave.artworkAccess`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveArtworkAccess")]
pub struct ArtworkAccess {
    /// La racine du serveur de la session, sans barre finale.
    pub base: String,
    /// « nom=valeur », à joindre à une adresse `ours` ; `null` : rien.
    pub signature: Option<String>,
}

/// De la séance seule : un démarrage sans réseau ne sait pas encore ce que le serveur a, et l'appareil a déjà ses images.
fn access(context: &CoreContext) -> Option<ArtworkAccess> {
    let (base, name, token) = match context.session.mode()? {
        SessionMode::Direct => {
            let jellyfin = context.jellyfin().ok()?;
            let access = jellyfin.access();
            (access.base_url.clone(), "ApiKey", access.token.clone())
        }
        SessionMode::Server => {
            let server = context.tentacle().ok()?;
            let access = server.access();
            // Tous les âges du serveur lisent `api_key`.
            (access.server_url.clone(), "api_key", access.token.clone())
        }
    };
    Some(ArtworkAccess {
        base: normalize_base_url(&base).to_owned(),
        signature: token
            .filter(|token| !token.is_empty())
            .map(|token| format!("{name}={}", encode_uri_component(&token))),
    })
}

pub fn artwork_access(context: &CoreContext) -> Result<ArtworkAccess, Refusal> {
    access(context).ok_or(Refusal("no_session"))
}

/// Les tailles d'une pochette importée : son dernier segment dit la sienne. PUR.
fn steps(uri: &str) -> Option<(String, Vec<ArtworkStep>)> {
    let (_, tail) = uri.rsplit_once(RELEASE_ART)?;
    let (id, size) = tail.split_once('/')?;
    let known = !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
        && matches!(size, "300" | "700" | "1200" | "full");
    let root = uri.strip_suffix(size).filter(|_| known)?;
    let step = |px: u32| ArtworkStep {
        px,
        uri: format!("{root}{px}"),
    };
    Some((format!("{root}full"), RELEASE_STEPS.into_iter().map(step).collect()))
}

/// Une adresse telle que les listes la portent, rendue prête contre `base`. PUR.
pub fn ready(raw: &str, base: Option<&str>) -> RowArtwork {
    let uri = base.map_or_else(|| raw.to_owned(), |base| displayable(raw, base, None));
    let ours = base.is_some_and(|base| uri.starts_with(&format!("{base}/")));
    let (uri, steps) = steps(&uri).unwrap_or((uri, Vec::new()));
    RowArtwork { uri, ours, steps }
}

/// De quoi rendre prêtes les pochettes d'une réponse, la racine de la session lue une fois.
pub(super) fn ready_covers(context: &CoreContext) -> impl Fn(&Value) -> Value + use<> {
    let base = access(context).map(|access| access.base);
    move |raw| {
        raw.as_str().filter(|raw| !raw.is_empty()).map_or(Value::Null, |raw| {
            serde_json::to_value(ready(raw, base.as_deref())).unwrap_or(Value::Null)
        })
    }
}
