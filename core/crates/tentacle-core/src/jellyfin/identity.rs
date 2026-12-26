//! L'IDENTITÉ présentée à Jellyfin : l'en-tête `MediaBrowser`.
//!
//! Jellyfin indexe ses sessions sur le `DeviceId`. À chaque authentification
//! il RÉVOQUE les jetons qui portent ce `DeviceId` sans appartenir au couple
//! (compte, appareil) courant. D'où deux règles, déjà payées côté serveur
//! (`apps/backend/src/services/jellyfinIdentity.ts`) :
//!
//! - jamais un `DeviceId` en dur : il part de la graine de CET appareil
//!   (`tentacle_device_id`, tirée au hasard à la première installation) ;
//! - en direct, le COMPTE entre dans l'identifiant : deux comptes sur le
//!   même appareil ne doivent pas s'entre-déconnecter.

use crate::host::DeviceInfo;

/// Ce qu'un client annonce de lui dans chaque requête.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JellyfinIdentity {
    /// `Client="…"` — « Tentacle TV - Mobile ».
    pub client: String,
    /// `Device="…"` — « Tentacle-iOS », « Apple TV ».
    pub device: String,
    /// `DeviceId="…"`.
    pub device_id: String,
    /// `Version="…"`.
    pub version: String,
}

impl JellyfinIdentity {
    pub fn new(device: &DeviceInfo, device_id: impl Into<String>) -> Self {
        Self {
            client: device.client_name.clone(),
            device: device.device_name.clone(),
            device_id: device_id.into(),
            version: device.app_version.clone(),
        }
    }
}

/// Retire ce qui casserait l'en-tête : hors de l'ASCII imprimable (Kestrel,
/// le serveur de Jellyfin, rejette la requête en 400) et guillemets (ils
/// refermeraient la valeur). Les espaces restent.
fn ascii_label(value: &str) -> String {
    value
        .chars()
        .filter(|c| matches!(c, '\u{20}'..='\u{7E}') && *c != '"')
        .collect()
}

/// L'alphabet d'un identifiant : celui que produit `encodeURIComponent`,
/// espaces exclus — une valeur brute ne peut ni refermer le guillemet ni
/// greffer un `Token="…"`.
fn ascii_id(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || "%._~!*'()-".contains(*c))
        .collect()
}

/// `MediaBrowser Client="…", Device="…", DeviceId="…", Version="…"`, suivi de
/// `, Token="…"` quand on porte un jeton — le gabarit de `buildAuthHeader`
/// (serveur) et de `getAuthHeader` (clients), dans cet ordre.
///
/// ⚠️ La valeur rendue porte le jeton : elle ne se journalise jamais.
pub fn auth_header(identity: &JellyfinIdentity, token: Option<&str>) -> String {
    let mut header = format!(
        r#"MediaBrowser Client="{}", Device="{}", DeviceId="{}", Version="{}""#,
        ascii_label(&identity.client),
        ascii_label(&identity.device),
        ascii_id(&identity.device_id),
        ascii_label(&identity.version),
    );
    if let Some(token) = token.filter(|token| !token.is_empty()) {
        header.push_str(&format!(r#", Token="{}""#, ascii_label(token)));
    }
    header
}

/// Le `DeviceId` d'un compte en mode DIRECT : la graine de l'appareil, suivie
/// d'une empreinte du nom du compte (sans égard à la casse, comme Jellyfin).
///
/// Le même compte retrouve le même identifiant à chaque connexion (Jellyfin
/// réémet alors son jeton) ; un autre compte en a un autre (il ne révoque
/// rien). L'empreinte n'a rien de secret — elle ne fait que distinguer.
pub fn direct_device_id(seed: &str, username: &str) -> String {
    format!("{seed}-{:016x}", fnv1a_64(username.to_lowercase().as_bytes()))
}

/// FNV-1a sur 64 bits : une empreinte courte et stable, sans dépendance.
pub(crate) fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;

    fn identity() -> JellyfinIdentity {
        JellyfinIdentity {
            client: "Tentacle TV - TV".to_owned(),
            device: "Apple TV".to_owned(),
            device_id: "1b4e28ba-2fa1-41d2-883f-0016d3cca427".to_owned(),
            version: "1.11.0".to_owned(),
        }
    }

    #[test]
    fn the_header_follows_the_template_with_and_without_a_token() {
        assert_eq!(
            auth_header(&identity(), None),
            r#"MediaBrowser Client="Tentacle TV - TV", Device="Apple TV", DeviceId="1b4e28ba-2fa1-41d2-883f-0016d3cca427", Version="1.11.0""#
        );
        assert!(auth_header(&identity(), Some("abc123")).ends_with(r#"Version="1.11.0", Token="abc123""#));
        assert!(!auth_header(&identity(), Some("")).contains("Token"));
    }

    #[test]
    fn nothing_can_close_the_quote_or_break_the_header() {
        let hostile = JellyfinIdentity {
            client: "Salon \"été\"\r\n".to_owned(),
            device: "Télé".to_owned(),
            device_id: r#"x", Token="volé"#.to_owned(),
            version: "1".to_owned(),
        };
        assert_eq!(
            auth_header(&hostile, Some("a\"b\nc")),
            r#"MediaBrowser Client="Salon t", Device="Tl", DeviceId="xTokenvol", Version="1", Token="abc""#
        );
    }

    #[test]
    fn each_account_has_its_own_device_id_whatever_the_case() {
        let seed = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";
        let first = direct_device_id(seed, "Knaoxtest");
        assert_eq!(first, direct_device_id(seed, "KNAOXTEST"));
        assert_ne!(first, direct_device_id(seed, "Knaoxtest2"));
        assert!(first.starts_with("1b4e28ba-2fa1-41d2-883f-0016d3cca427-"));
        assert_eq!(first.len(), seed.len() + 17);
        assert_eq!(fnv1a_64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    /// Les entrées de `buildAuthHeader` (serveur), telles que le harnais les écrit.
    #[derive(Deserialize)]
    struct HeaderParts {
        device: String,
        #[serde(rename = "deviceId")]
        device_id: String,
        client: String,
        version: String,
        token: Option<String>,
    }

    #[test]
    fn matches_the_server_rule_on_the_shared_cases() {
        let cases = parity::load::<HeaderParts, String>("jellyfin/auth_header.cases.json");
        assert!(cases.len() >= 8, "le jeu de cas communs est trop mince");
        for case in cases {
            let identity = JellyfinIdentity {
                client: case.input.client,
                device: case.input.device,
                device_id: case.input.device_id,
                version: case.input.version,
            };
            assert_eq!(
                auth_header(&identity, case.input.token.as_deref()),
                case.expected,
                "{}",
                case.name
            );
        }
    }
}
