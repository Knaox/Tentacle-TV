//! COMMENT « JUMELER » SE PRÉSENTE (F-19) — d'après QUI rend la fonction `account.pairTv`
//! (le registre : `capabilities/features` › `provider`).
//!
//! - Un serveur Tentacle : « Jumeler la TV », le code de quatre caractères de la TV — inchangé.
//! - Jellyfin, en direct : c'est la fonction Quick Connect de Jellyfin, sous le NOM que Jellyfin
//!   lui donne dans chaque langue (jellyfin-web : `QuickConnect` — « Connexion rapide », « Quick
//!   Connect »), et elle connecte N'IMPORTE QUEL appareil au compte (TV, téléphone, autre
//!   ordinateur, tout client Jellyfin) : le code de six chiffres qu'il affiche, approuvé ici.
//!
//! Règle PURE : les clés i18n de l'entrée du menu et de la page. Les clients n'ont qu'à lire le
//! fournisseur de la fonction ; ils ne décident ni du nom ni de la longueur du code.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::approve_code::QUICK_CONNECT_CODE_LENGTH;
use super::pair_server::PAIR_CODE_LENGTH;
use crate::session::Provider;

/// Ce que l'entrée fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PairEntryKind {
    /// Le jumelage d'une TV par le serveur Tentacle (`pair_server`).
    PairTv,
    /// Quick Connect de Jellyfin, pour tout appareil (`approve_code`).
    QuickConnect,
}

/// Les mots de l'entrée et de sa page (des clés i18n), et la longueur du code attendu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PairEntry {
    pub kind: PairEntryKind,
    /// L'entrée du menu du compte.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub menu_key: crate::wire::FixedStr,
    /// Le titre de la page.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub title_key: crate::wire::FixedStr,
    /// Ce que la fonction permet, en une phrase ; rien : le titre suffit.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub lead_key: Option<crate::wire::FixedStr>,
    /// Quoi faire, sous le titre.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub hint_key: crate::wire::FixedStr,
    /// Le bouton, au repos puis pendant l'envoi.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub submit_key: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub busy_key: crate::wire::FixedStr,
    /// Sous le code : combien de temps il vit.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub expire_key: crate::wire::FixedStr,
    pub code_length: usize,
}

const PAIR_TV: PairEntry = PairEntry {
    kind: PairEntryKind::PairTv,
    menu_key: "nav:pairDevice",
    title_key: "pairing:pairYourTV",
    lead_key: None,
    hint_key: "pairing:enterTVCode",
    submit_key: "pairing:pairTV",
    busy_key: "pairing:pairing",
    expire_key: "pairing:codeExpireNote",
    code_length: PAIR_CODE_LENGTH,
};

/// Le Quick Connect de JELLYFIN (direct) : jamais nommé comme la connexion rapide de Tentacle (H-15) —
/// « Quick Connect de Jellyfin » au menu et en titre ; ses phrases disent « Connexion rapide », le nom
/// que l'utilisateur lit dans les applications Jellyfin.
const QUICK_CONNECT: PairEntry = PairEntry {
    kind: PairEntryKind::QuickConnect,
    menu_key: "nav:quickConnectJellyfin",
    title_key: "pairing:quick.nameJellyfin",
    lead_key: Some("pairing:quick.lead"),
    hint_key: "pairing:quick.hint",
    submit_key: "pairing:quick.submit",
    busy_key: "pairing:quick.busy",
    expire_key: "pairing:quick.expireNote",
    code_length: QUICK_CONNECT_CODE_LENGTH,
};

/// La « Connexion rapide » d'un SERVEUR Tentacle (F-23, `rapid`) : n'importe quel appareil, son code
/// de six chiffres (ou de huit signes par le relais), validé depuis la page `/pair-device`.
const SERVER_QUICK_CONNECT: PairEntry = PairEntry {
    kind: PairEntryKind::QuickConnect,
    menu_key: "nav:quickConnect",
    title_key: "quickConnect:title",
    lead_key: None,
    hint_key: "quickConnect:approveIntro",
    submit_key: "quickConnect:connect",
    busy_key: "auth:connecting",
    // Ce que vit le code, vrai sur TOUT appareil (H-17) : « visez le QR code » promettait, sur un
    // ordinateur, un QR qui ne s'affiche que sur l'AUTRE appareil.
    expire_key: "quickConnect:approveExpireNote",
    code_length: QUICK_CONNECT_CODE_LENGTH,
};

/// L'entrée d'après le registre : `pair_tv` rend `account.pairTv`, `quick_connect` rend
/// `account.quickConnect` (`rapide`, F-23). Un serveur qui déclare la connexion rapide : son entrée ;
/// sinon celle de `pair_entry` (« Jumeler la TV », ou Quick Connect de Jellyfin en direct).
pub fn pair_entry_with(pair_tv: Option<Provider>, quick_connect: Option<Provider>) -> Option<PairEntry> {
    match quick_connect {
        Some(Provider::Tentacle) => Some(SERVER_QUICK_CONNECT),
        _ => pair_entry(pair_tv),
    }
}

/// L'entrée telle qu'elle se présente quand `provider` rend `account.pairTv` ; rien si personne
/// ne la rend (aucune entrée, aucune page).
pub fn pair_entry(provider: Option<Provider>) -> Option<PairEntry> {
    match provider? {
        Provider::Tentacle => Some(PAIR_TV),
        Provider::Jellyfin => Some(QUICK_CONNECT),
        Provider::Local => None,
    }
}

/// La clé i18n de ce qu'est devenu un code Quick Connect approuvé (`ApproveOutcome`), dans les
/// mots de la « Connexion rapide » : l'appareil, jamais « la TV ».
pub fn quick_connect_outcome_key(outcome: super::approve_code::ApproveOutcome) -> &'static str {
    use super::approve_code::ApproveOutcome;
    match outcome {
        ApproveOutcome::Approved => "pairing:quick.approved",
        ApproveOutcome::AlreadyApproved => "pairing:quick.already",
        ApproveOutcome::BadCode => "pairing:quick.badCode",
        ApproveOutcome::UnknownCode => "pairing:quick.unknown",
        ApproveOutcome::Disabled => "pairing:quick.off",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::approve_code::ApproveOutcome;

    #[test]
    fn avec_un_serveur_jumeler_la_tv_reste_tel_quel() {
        let entry = pair_entry(Some(Provider::Tentacle)).expect("une entrée");
        assert_eq!(entry.kind, PairEntryKind::PairTv);
        assert_eq!(
            (entry.menu_key, entry.title_key),
            ("nav:pairDevice", "pairing:pairYourTV")
        );
        assert_eq!((entry.code_length, entry.lead_key), (4, None));
    }

    #[test]
    fn en_direct_c_est_la_connexion_rapide_de_jellyfin_pour_tout_appareil() {
        let entry = pair_entry(Some(Provider::Jellyfin)).expect("une entrée");
        assert_eq!(entry.kind, PairEntryKind::QuickConnect);
        assert_eq!(entry.menu_key, "nav:quickConnectJellyfin");
        assert_eq!(entry.title_key, "pairing:quick.nameJellyfin");
        assert_eq!(entry.code_length, 6);
        assert!(
            entry.lead_key.is_some(),
            "elle dit qu'elle connecte n'importe quel appareil"
        );
        // Quick Connect coupé sur le Jellyfin : dit en mots simples, jamais « la TV ».
        assert_eq!(quick_connect_outcome_key(ApproveOutcome::Disabled), "pairing:quick.off");
        assert_eq!(
            quick_connect_outcome_key(ApproveOutcome::Approved),
            "pairing:quick.approved"
        );
    }

    #[test]
    fn a_server_that_offers_quick_connect_names_the_entry_after_it() {
        let entry = pair_entry_with(Some(Provider::Tentacle), Some(Provider::Tentacle)).expect("une entrée");
        assert_eq!(
            (entry.menu_key, entry.title_key),
            ("nav:quickConnect", "quickConnect:title")
        );
        // Sous le code : ce qu'il vit, jamais un QR absent de l'écran (H-17).
        assert_eq!(entry.expire_key, "quickConnect:approveExpireNote");
        // Un serveur d'avant : « Jumeler la TV » ; en direct : le Quick Connect de Jellyfin, inchangé.
        let before = pair_entry_with(Some(Provider::Tentacle), None).expect("une entrée");
        assert_eq!(before.menu_key, "nav:pairDevice");
        let direct = pair_entry_with(Some(Provider::Jellyfin), Some(Provider::Jellyfin)).expect("une entrée");
        // Jamais confondu avec la connexion rapide du serveur (H-15).
        assert_eq!(direct.title_key, "pairing:quick.nameJellyfin");
        assert_ne!(direct.menu_key, entry.menu_key);
    }

    #[test]
    fn sans_fournisseur_aucune_entree() {
        assert_eq!(pair_entry(None), None);
        assert_eq!(pair_entry(Some(Provider::Local)), None);
    }

    /// Les clés nommées ici existent dans les deux langues (la source i18n partagée).
    #[test]
    fn les_cles_existent_dans_les_locales() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../packages/shared/src/i18n/locales");
        for lang in ["fr", "en"] {
            let pairing = std::fs::read_to_string(format!("{root}/{lang}/pairing.ts")).expect("pairing.ts");
            let nav = std::fs::read_to_string(format!("{root}/{lang}/nav.ts")).expect("nav.ts");
            assert!(nav.contains("quickConnect:") && nav.contains("pairDevice:"), "{lang}");
            let quick = pairing.split("quick: {").nth(1).expect("le bloc quick");
            for key in [
                "name",
                "lead",
                "hint",
                "submit",
                "busy",
                "expireNote",
                "approved",
                "already",
                "badCode",
                "unknown",
                "off",
            ] {
                assert!(quick.contains(&format!("{key}:")), "{lang} : pairing:quick.{key}");
            }
        }
    }
}
