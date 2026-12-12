//! D'OÙ vient une installation de BOUTIQUE d'Apple, et ce que cela change (K-13, vague 4K).
//!
//! Le MÊME binaire arrive par deux chemins : TestFlight (les builds de test) et le Mac App
//! Store — la reprise (`promote`) envoie même au Store un binaire d'abord testé. Ce qui est
//! COMPILÉ ne suffit donc pas : l'app tranche à l'EXÉCUTION, par son reçu
//! (`Contents/_MASReceipt/receipt`, attribut 0 : l'environnement — relevé le 04/12/2026 sur
//! un build TestFlight de macOS : « ProductionSandbox » ; l'App Store pose « Production »).
//!
//! - **TestFlight**, sur le canal `dev` : le flux dit le build que TestFlight SERT
//!   (`stores.testflight`) ; à version égale, un build supérieur est une mise à jour normale.
//!   Le bouton ouvre TestFlight, et l'avis offre le retour à la version stable (« Installer
//!   la version App Store »). L'app ne s'installe jamais elle-même.
//! - **App Store** (reçu « Production », ou tout reçu qu'on ne sait pas lire) : JAMAIS un mot
//!   de TestFlight — l'installation lit la liste publique des boutiques, comme tout paquet de
//!   boutique, même si un flux `dev` est compilé dans son binaire.
//! - **Sans reçu** (un paquet construit et signé à la main) : traité comme TestFlight, sur le
//!   canal `dev` seulement — l'App Store pose toujours le sien.
//!
//! Hors du canal `dev` (crans test et store), rien ne change : une installation de boutique
//! reste « mac-app-store », quel que soit son reçu.

use super::kinds::InstallChannel;
use super::release::DEV_CHANNEL;
use super::store_listing::APP_STORE_ID;

/// Le Mac App Store, tel que le paquet le compile (`TENTACLE_UPDATE_MANAGED_BY`).
pub const MAC_APP_STORE: &str = "mac-app-store";
/// TestFlight : la clé de son entrée dans `stores` du flux `dev`, et le nom de la boutique
/// d'une installation de test.
pub const TESTFLIGHT: &str = "testflight";
/// L'environnement du reçu d'un build de test (TestFlight) — et de lui seul.
pub const TESTFLIGHT_ENVIRONMENT: &str = "ProductionSandbox";

/// D'où vient cette installation, d'après son reçu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppleOrigin {
    /// Le Mac App Store — ou un reçu qu'on ne sait pas lire : dans le doute, jamais TestFlight.
    AppStore,
    TestFlight,
    /// Aucun reçu : un paquet posé à la main.
    NoReceipt,
}

/// `receipt` : `None` sans fichier de reçu ; sinon l'environnement qu'on y a lu (vide : illisible).
pub fn apple_origin(receipt: Option<&str>) -> AppleOrigin {
    match receipt {
        None => AppleOrigin::NoReceipt,
        Some(TESTFLIGHT_ENVIRONMENT) => AppleOrigin::TestFlight,
        Some(_) => AppleOrigin::AppStore,
    }
}

/// Une installation de TEST d'Apple : paquet du Mac App Store, flux `dev` compilé, et pas une
/// installation de l'App Store.
fn is_test_install(managed: &str, origin: AppleOrigin, feed_channel: &str) -> bool {
    managed == MAC_APP_STORE && feed_channel == DEV_CHANNEL && origin != AppleOrigin::AppStore
}

/// La boutique qui met cette installation à jour : `managed` (ce qui est compilé), ou TestFlight.
pub fn store_of<'a>(managed: &'a str, origin: AppleOrigin, feed_channel: &str) -> &'a str {
    if is_test_install(managed, origin, feed_channel) {
        TESTFLIGHT
    } else {
        managed
    }
}

/// Un binaire du canal `dev` arrivé par l'APP STORE : il oublie son flux de développement et
/// lit la liste publique des boutiques (`store_listing.rs`), comme s'il n'en portait aucun.
pub fn reads_public_listing(managed: &str, origin: AppleOrigin, feed_channel: &str) -> bool {
    managed == MAC_APP_STORE && feed_channel == DEV_CHANNEL && origin == AppleOrigin::AppStore
}

/// L'avis offre-t-il le retour à la version stable (« Installer la version App Store ») ?
/// Sur une installation de test seulement.
pub fn offers_stable_exit(install: &InstallChannel) -> bool {
    matches!(install, InstallChannel::Store { store } if store == TESTFLIGHT)
}

/// La fiche du Mac App Store (schéma de l'App Store, adresse FIGÉE — `id` : 5 à 12 chiffres).
pub fn mac_app_store_url(id: &str) -> String {
    format!("macappstore://apps.apple.com/app/id{id}?mt=12")
}

/// La page de l'app dans TestFlight (schéma de l'app TestFlight, adresse FIGÉE : jamais lue du flux).
pub fn testflight_url() -> String {
    format!("itms-beta://beta.itunes.apple.com/v1/app/{APP_STORE_ID}")
}

/// Ce que le bouton d'une boutique ouvre : TestFlight à son adresse figée, sinon la fiche que
/// le flux (ou la liste) donne.
pub fn store_page(store: &str, listed: Option<&str>) -> Option<String> {
    if store == TESTFLIGHT {
        return Some(testflight_url());
    }
    listed.filter(|url| !url.is_empty()).map(str::to_owned)
}
