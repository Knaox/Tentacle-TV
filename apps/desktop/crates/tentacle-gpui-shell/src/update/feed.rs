//! Le FLUX des mises à jour du bureau Rust et le réseau : lire l'enveloppe signée,
//! télécharger l'archive en la vérifiant (taille SIGNÉE, SHA-256).
//!
//! Le flux est COMPILÉ (`TENTACLE_UPDATE_FEED`, `TENTACLE_UPDATE_PUBLIC_KEYS=id:base64[,…]`,
//! `TENTACLE_UPDATE_CHANNEL`) : sans lui, le moteur est éteint. Un flux en boucle locale
//! (`http://127.0.0.1…`, bancs) n'accepte QUE la clé de test (`TENTACLE_UPDATE_TEST_PUBKEY`),
//! et la clé de test n'est acceptée qu'avec lui — jamais dans un paquet livré.
//!
//! Sans flux signé, une installation de BOUTIQUE (`TENTACLE_UPDATE_MANAGED_BY`) lit la liste
//! publique des boutiques (`updates/store-versions.json` ; `TENTACLE_UPDATE_LISTING` la change
//! à la compilation, banc compris) : elle ne fait qu'ouvrir la fiche, rien ne s'y télécharge
//! (I-17, comme le bureau Electron — `tentacle-core` `app_update/store_listing.rs`).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tentacle_core::app_update::manifest::{acceptable_url, is_loopback_url};
use tentacle_core::app_update::{AppUpdateAsset, FeedTold};
use tentacle_updater::crypto::{Sha256, same_digest};
use tentacle_updater::envelope::{TrustedKey, open_envelope, parse_keys};

/// Le flux fait 1 Mio au plus.
const MAX_FEED_BYTES: usize = 1 << 20;
/// La liste des boutiques que le veilleur `store-watch.yml` tient (celle du bureau Electron).
pub const DEFAULT_LISTING: &str =
    "https://raw.githubusercontent.com/Knaox/Tentacle-TV/main/updates/store-versions.json";

#[derive(Clone)]
pub struct Feed {
    pub url: String,
    pub channel: String,
    pub keys: Vec<TrustedKey>,
    /// Flux de banc (boucle locale) : cadences courtes, archives en http local permises.
    pub local: bool,
    /// La liste publique des boutiques, lue telle quelle (aucune clé) : boutique seulement.
    pub listing: bool,
}

/// Les deux canaux de LIVRAISON : leurs flux sont frères (`updates/desktop/<canal>.json`).
const RELEASE_CHANNELS: [&str; 2] = ["stable", "beta"];

/// Le canal bêta n'existe que sous LINUX (12/12, Damien) : macOS et Windows passent par leurs boutiques
/// (TestFlight, App Store, Microsoft Store), qui gardent seules la main sur les versions de test.
const BETA_PLATFORM: bool = cfg!(target_os = "linux");

impl Feed {
    /// « Recevoir les versions bêta » s'offre à cette installation : Linux, et un flux qui a un frère.
    pub fn offers_beta(&self) -> bool {
        self.offers_beta_on(BETA_PLATFORM)
    }

    /// La même règle, le système donné (pur) : hors Linux, jamais, quel que soit le flux compilé.
    pub fn offers_beta_on(&self, linux: bool) -> bool {
        linux && self.sibling("beta").is_some()
    }

    /// Le flux du canal `channel`, à côté de celui-ci : `…/stable.json` ↔ `…/beta.json`, mêmes clés
    /// (pur). Ni le canal `dev`, ni la liste des boutiques, ni une adresse d'une autre forme n'en ont.
    pub fn sibling(&self, channel: &str) -> Option<Feed> {
        let release = |name: &str| RELEASE_CHANNELS.contains(&name);
        if self.listing || !release(channel) || !release(&self.channel) {
            return None;
        }
        let base = self.url.strip_suffix(&format!("/{}.json", self.channel))?;
        Some(Feed {
            url: format!("{base}/{channel}.json"),
            channel: channel.to_owned(),
            ..self.clone()
        })
    }
}

/// Le flux d'après ce qui est compilé (pur) ; `None` : moteur éteint.
pub fn feed_from(url: Option<&str>, keys: Option<&str>, test_key: Option<&str>, channel: Option<&str>) -> Option<Feed> {
    let url = url.filter(|url| !url.is_empty())?;
    let local = url.starts_with("http://") && is_loopback_url(url);
    let keys = parse_keys(if local { test_key? } else { keys? });
    (acceptable_url(url, local) && !keys.is_empty()).then(|| Feed {
        url: url.to_owned(),
        channel: channel.filter(|c| !c.is_empty()).unwrap_or("stable").to_owned(),
        keys,
        local,
        listing: false,
    })
}

/// La liste des boutiques, pour une installation de boutique (pur) ; `None` : hors boutique,
/// ou une adresse refusée (https, ou http en boucle locale pour un banc).
pub fn listing_from(managed: Option<&str>, url: Option<&str>) -> Option<Feed> {
    if !matches!(managed, Some("mac-app-store" | "microsoft-store")) {
        return None;
    }
    let url = url.filter(|url| !url.is_empty()).unwrap_or(DEFAULT_LISTING);
    let local = url.starts_with("http://") && is_loopback_url(url);
    acceptable_url(url, local).then(|| Feed {
        url: url.to_owned(),
        channel: "stable".to_owned(),
        keys: Vec::new(),
        local,
        listing: true,
    })
}

pub fn configured() -> Option<Feed> {
    feed_from(
        option_env!("TENTACLE_UPDATE_FEED"),
        option_env!("TENTACLE_UPDATE_PUBLIC_KEYS"),
        option_env!("TENTACLE_UPDATE_TEST_PUBKEY"),
        option_env!("TENTACLE_UPDATE_CHANNEL"),
    )
    .or_else(|| {
        listing_from(
            option_env!("TENTACLE_UPDATE_MANAGED_BY"),
            option_env!("TENTACLE_UPDATE_LISTING"),
        )
    })
}

/// Lit le flux (20 s au plus) et vérifie son enveloppe. Le texte du manifeste part au moteur.
pub async fn read(http: &reqwest::Client, feed: &Feed) -> FeedTold {
    let response = http.get(&feed.url).timeout(Duration::from_secs(20)).send().await;
    let Ok(response) = response else {
        return FeedTold::Unreachable;
    };
    if !response.status().is_success() || response.content_length().is_some_and(|n| n > MAX_FEED_BYTES as u64) {
        return FeedTold::Unreachable;
    }
    let Ok(body) = response.bytes().await else {
        return FeedTold::Unreachable;
    };
    if body.len() > MAX_FEED_BYTES {
        return FeedTold::Refused {
            code: "envelope_too_large",
        };
    }
    if feed.listing {
        // Aucune enveloppe : le moteur n'en tire que la version servie et ouvre une fiche figée.
        return FeedTold::Listing {
            listing: String::from_utf8_lossy(&body).into_owned(),
        };
    }
    match open_envelope(&String::from_utf8_lossy(&body), &feed.keys) {
        Ok(manifest) => FeedTold::Verified { manifest },
        Err(error) => FeedTold::Refused { code: error.code() },
    }
}

/// Pourquoi une archive n'est pas arrivée : le réseau, ou un refus (code fermé).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadError {
    Network,
    Refused(&'static str),
}

/// Télécharge l'archive dans `dir` en la vérifiant ; rien n'est gardé sinon. `progress` :
/// 0 à 1, à chaque pour-cent.
pub async fn download(
    http: &reqwest::Client,
    asset: &AppUpdateAsset,
    dir: &Path,
    local: bool,
    progress: &(dyn Fn(f64) + Send + Sync),
) -> Result<PathBuf, DownloadError> {
    if !acceptable_url(&asset.url, local) {
        return Err(DownloadError::Refused("bad-url"));
    }
    let target = dir.join("download.part");
    let response = http.get(&asset.url).send().await.map_err(|_| DownloadError::Network)?;
    let mut response = response.error_for_status().map_err(|_| DownloadError::Network)?;
    // La taille est SIGNÉE : un hôte qui en annonce ou en envoie plus est coupé.
    let announced = response.content_length().unwrap_or(0);
    if asset.size > 0 && announced > asset.size {
        return Err(DownloadError::Refused("size"));
    }
    let mut file = std::fs::File::create(&target).map_err(|_| DownloadError::Refused("disk"))?;
    let (mut hash, mut size, mut shown) = (Sha256::default(), 0_u64, 0.0_f64);
    let total = if asset.size > 0 { asset.size } else { announced };
    loop {
        let chunk = match response.chunk().await {
            Ok(Some(chunk)) => chunk,
            Ok(None) => break,
            Err(_) => {
                let _ = std::fs::remove_file(&target);
                return Err(DownloadError::Network);
            }
        };
        size += chunk.len() as u64;
        if asset.size > 0 && size > asset.size {
            let _ = std::fs::remove_file(&target);
            return Err(DownloadError::Refused("size"));
        }
        hash.update(&chunk);
        if file.write_all(&chunk).is_err() {
            let _ = std::fs::remove_file(&target);
            return Err(DownloadError::Refused("disk"));
        }
        let done = if total > 0 { size as f64 / total as f64 } else { 0.0 };
        if done - shown >= 0.01 {
            shown = done;
            progress(done.min(1.0));
        }
    }
    let complete = file.sync_all().is_ok() && (asset.size == 0 || asset.size == size);
    if !complete || !same_digest(&hash.hex(), &asset.sha256) {
        let _ = std::fs::remove_file(&target);
        // Coupée en route ou un octet retourné : on recommencera, plus tard.
        return Err(if complete {
            DownloadError::Refused("checksum")
        } else {
            DownloadError::Network
        });
    }
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "k:11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=";

    #[test]
    fn the_engine_is_off_without_a_feed_and_the_test_key_needs_a_local_feed() {
        assert!(feed_from(None, Some(KEY), Some(KEY), None).is_none());
        assert!(feed_from(Some("https://example.org/f.json"), None, Some(KEY), None).is_none());
        assert!(feed_from(Some("https://example.org/f.json"), Some("k:mauvaise"), None, None).is_none());
        let live = feed_from(Some("https://example.org/f.json"), Some(KEY), None, None).expect("allumé");
        assert_eq!(
            (live.channel.as_str(), live.local, live.keys.len()),
            ("stable", false, 1)
        );
        // La clé de TEST seule ne vaut rien face à un flux réel ; un flux local ne prend qu'elle.
        assert!(feed_from(Some("https://example.org/f.json"), None, Some(KEY), None).is_none());
        assert!(feed_from(Some("http://127.0.0.1:5550/f.json"), Some(KEY), None, None).is_none());
        let bench = feed_from(Some("http://127.0.0.1:5550/f.json"), None, Some(KEY), Some("beta")).expect("banc");
        assert_eq!((bench.channel.as_str(), bench.local), ("beta", true));
        // Jamais de http hors de la boucle locale.
        assert!(feed_from(Some("http://example.org/f.json"), Some(KEY), Some(KEY), None).is_none());
    }

    #[test]
    fn a_release_feed_has_a_beta_sibling_and_nothing_else_does() {
        let base = "https://raw.githubusercontent.com/Knaox/Tentacle-TV/main/updates/desktop";
        let stable = feed_from(Some(&format!("{base}/stable.json")), Some(KEY), None, None).expect("allumé");
        let beta = stable.sibling("beta").expect("le frère");
        assert_eq!(
            (beta.url.clone(), beta.channel.as_str()),
            (format!("{base}/beta.json"), "beta")
        );
        assert_eq!((beta.keys.len(), beta.local), (1, false), "mêmes clés, même réseau");
        assert_eq!(
            beta.sibling("stable").map(|f| f.url),
            Some(format!("{base}/stable.json"))
        );
        assert!(stable.offers_beta_on(true) && beta.offers_beta_on(true));
        // Hors Linux, jamais : macOS et Windows passent par leurs boutiques, même avec un flux frère compilé.
        assert!(!stable.offers_beta_on(false) && !beta.offers_beta_on(false));
        // Le canal `dev` (un asset de Release), une adresse d'une autre forme, la liste : aucun frère.
        let dev = "https://github.com/Knaox/Tentacle-TV/releases/download/desktop-dev/dev.json";
        assert!(
            !feed_from(Some(dev), Some(KEY), None, Some("dev"))
                .expect("dev")
                .offers_beta_on(true)
        );
        let odd = feed_from(Some("https://example.org/f.json"), Some(KEY), None, None).expect("allumé");
        assert!(!odd.offers_beta_on(true));
        assert!(stable.sibling("dev").is_none());
        assert!(
            !listing_from(Some("mac-app-store"), None)
                .expect("liste")
                .offers_beta_on(true)
        );
    }

    #[test]
    fn a_store_install_without_a_signed_feed_reads_the_public_listing_and_nothing_else_does() {
        for store in ["mac-app-store", "microsoft-store"] {
            let feed = listing_from(Some(store), None).expect("la liste");
            assert_eq!(
                (feed.url.as_str(), feed.listing, feed.local),
                (DEFAULT_LISTING, true, false)
            );
            assert!(feed.keys.is_empty());
        }
        // Hors boutique (paquet, remplacement par l'app) : jamais la liste non signée.
        for managed in [None, Some("deb"), Some("rpm"), Some("autre")] {
            assert!(listing_from(managed, None).is_none());
        }
        // Un banc la sert en boucle locale ; jamais de http ailleurs.
        let bench =
            listing_from(Some("mac-app-store"), Some("http://127.0.0.1:5551/store-versions.json")).expect("banc");
        assert!(bench.local && bench.listing);
        assert!(listing_from(Some("mac-app-store"), Some("http://example.org/l.json")).is_none());
        // Un flux signé l'emporte : il n'est pas une liste.
        let signed = feed_from(Some("https://example.org/f.json"), Some(KEY), None, None).expect("allumé");
        assert!(!signed.listing);
    }
}
