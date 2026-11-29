//! Les FONCTIONS du cœur — pour chacune : disponible ICI ou non, et par quel
//! fournisseur. C'est ce qu'un client lit pour décider d'afficher un bouton,
//! une section, une route : ce que le mode en cours ne sait pas faire
//! n'apparaît pas — ni bouton, ni erreur.
//!
//! Chaque domaine DÉCLARE ses fonctions dans son dossier :
//!
//! ```ignore
//! // library/features.rs
//! pub const FEATURES: &[Feature] = &[
//!     // Jellyfin sait le faire seul : disponible dans les deux modes.
//!     Feature::new("library.home", &[Supply::Jellyfin]),
//!     // Le serveur d'abord s'il le déclare, sinon le calcul du cœur.
//!     Feature::new("reco.forYou", &[Supply::TentacleWith("reco.moviesRow"), Supply::Local]),
//!     // Serveur seulement, et seulement s'il le déclare.
//!     Feature::new("reco.trending", &[Supply::TentacleWith("reco.trending")]),
//! ];
//! ```
//!
//! et le cœur les rassemble (`registry`, une ligne par domaine).
//!
//! Les clés de `Supply::TentacleWith` sont celles de `serverCapabilities.ts` :
//! elles gardent exactement leur rôle, et ne se renomment pas. Les clés des
//! fonctions (`domaine.fonction`) traversent la porte : elles non plus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::resolve::is_known_capability;
use crate::session::{Provider, SessionMode};

/// Qui peut rendre une fonction, et à quelle condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    /// Jellyfin, avec le jeton de l'utilisateur : dès qu'une session existe.
    Jellyfin,
    /// Le cœur seul, sur l'appareil : toujours, même sans session.
    Local,
    /// Le serveur Tentacle, quel que soit son âge.
    Tentacle,
    /// Le serveur Tentacle, s'il DÉCLARE cette capacité.
    TentacleWith(&'static str),
    /// Jellyfin, en session DIRECTE seulement : avec un serveur Tentacle, c'est lui qui tient la fonction (un
    /// serveur sans elle, ou qui la refuse au compte, ne la voit pas rendue par le relais de Jellyfin).
    JellyfinDirect,
}

/// Une fonction du cœur et ses fournisseurs, dans l'ordre de préférence : le
/// premier disponible la rend.
#[derive(Clone, Copy, Debug)]
pub struct Feature {
    pub key: &'static str,
    pub supplies: &'static [Supply],
}

impl Feature {
    pub const fn new(key: &'static str, supplies: &'static [Supply]) -> Self {
        Self { key, supplies }
    }
}

/// Ce qu'un client lit d'une fonction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FeatureState {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    pub available: bool,
    /// Qui la rend ; `null` si elle n'est pas disponible.
    pub provider: Option<Provider>,
}

/// De quoi décider : le mode de la session et ce que le serveur déclare.
#[derive(Clone, Copy, Debug)]
pub struct Situation<'a> {
    /// `None` : personne n'est connecté.
    pub mode: Option<SessionMode>,
    /// Les capacités déclarées par le serveur Tentacle (vide en direct, et
    /// tant qu'il n'a pas répondu).
    pub server_capabilities: &'a [&'static str],
}

/// Règle PURE : qui rend `feature` dans cette situation.
pub fn provider_of(feature: &Feature, situation: &Situation<'_>) -> Option<Provider> {
    feature.supplies.iter().find_map(|supply| match supply {
        Supply::Local => Some(Provider::Local),
        Supply::Jellyfin => situation.mode.map(|_| Provider::Jellyfin),
        Supply::Tentacle => (situation.mode == Some(SessionMode::Server)).then_some(Provider::Tentacle),
        Supply::TentacleWith(capability) => (situation.mode == Some(SessionMode::Server)
            && situation.server_capabilities.contains(capability))
        .then_some(Provider::Tentacle),
        Supply::JellyfinDirect => (situation.mode == Some(SessionMode::Direct)).then_some(Provider::Jellyfin),
    })
}

pub fn state_of(feature: &Feature, situation: &Situation<'_>) -> FeatureState {
    let provider = provider_of(feature, situation);
    FeatureState {
        key: feature.key,
        available: provider.is_some(),
        provider,
    }
}

/// Toutes les fonctions du cœur : une ligne par domaine, ajoutée ici quand le
/// domaine pose son `FEATURES`.
pub fn registry() -> Vec<&'static Feature> {
    [
        crate::accounts::FEATURES,
        crate::community::FEATURES,
        crate::discovery::FEATURES,
        crate::extensions::FEATURES,
        crate::library::FEATURES,
        crate::octave::FEATURES,
        crate::offline::FEATURES,
        crate::playback::FEATURES,
        crate::session::FEATURES,
        crate::watch_together::FEATURES,
        crate::family::FEATURES,
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Ce qu'une liste de fonctions a de mal formé ; vide : tout va bien. Le test
/// du registre s'en sert, et un domaine peut y passer la sienne.
pub fn problems(features: &[&Feature]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, feature) in features.iter().enumerate() {
        let (domain, name) = feature.key.split_once('.').unwrap_or((feature.key, ""));
        if domain.is_empty() || name.is_empty() {
            problems.push(format!("« {} » : une clé s'écrit domaine.fonction", feature.key));
        }
        if features[..index].iter().any(|earlier| earlier.key == feature.key) {
            problems.push(format!("« {} » est déclarée deux fois", feature.key));
        }
        if feature.supplies.is_empty() {
            problems.push(format!("« {} » n'a aucun fournisseur", feature.key));
        }
        for supply in feature.supplies {
            if let Supply::TentacleWith(capability) = supply
                && !is_known_capability(capability)
            {
                problems.push(format!(
                    "« {} » : « {capability} » n'est pas une capacité du serveur",
                    feature.key
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: Feature = Feature::new("library.home", &[Supply::Jellyfin]);
    const FOR_YOU: Feature = Feature::new("reco.forYou", &[Supply::TentacleWith("reco.moviesRow"), Supply::Local]);
    const TRENDING: Feature = Feature::new("reco.trending", &[Supply::TentacleWith("reco.trending")]);
    const PAIRING: Feature = Feature::new("session.pairing", &[Supply::Tentacle]);

    fn situation(mode: Option<SessionMode>, server_capabilities: &'static [&'static str]) -> Situation<'static> {
        Situation {
            mode,
            server_capabilities,
        }
    }

    #[test]
    fn in_direct_mode_what_only_the_server_does_is_not_there() {
        let direct = situation(Some(SessionMode::Direct), &[]);
        assert_eq!(provider_of(&HOME, &direct), Some(Provider::Jellyfin));
        assert_eq!(provider_of(&FOR_YOU, &direct), Some(Provider::Local));
        assert_eq!(provider_of(&TRENDING, &direct), None);
        assert_eq!(provider_of(&PAIRING, &direct), None);
        assert_eq!(
            state_of(&TRENDING, &direct),
            FeatureState {
                key: "reco.trending",
                available: false,
                provider: None
            }
        );
    }

    #[test]
    fn with_a_server_the_declared_capability_decides_and_the_first_supplier_wins() {
        let recent = situation(Some(SessionMode::Server), &["reco.moviesRow", "reco.trending"]);
        assert_eq!(provider_of(&FOR_YOU, &recent), Some(Provider::Tentacle));
        assert_eq!(provider_of(&TRENDING, &recent), Some(Provider::Tentacle));
        assert_eq!(provider_of(&PAIRING, &recent), Some(Provider::Tentacle));
        // Un serveur d'avant, ou qui n'a pas encore répondu : le repli, ou rien.
        let older = situation(Some(SessionMode::Server), &[]);
        assert_eq!(provider_of(&FOR_YOU, &older), Some(Provider::Local));
        assert_eq!(provider_of(&TRENDING, &older), None);
        assert_eq!(provider_of(&HOME, &older), Some(Provider::Jellyfin));
    }

    #[test]
    fn without_a_session_only_the_core_itself_answers() {
        let nobody = situation(None, &[]);
        assert_eq!(provider_of(&HOME, &nobody), None);
        assert_eq!(provider_of(&FOR_YOU, &nobody), Some(Provider::Local));
    }

    #[test]
    fn the_registry_is_well_formed() {
        assert_eq!(problems(&registry()), Vec::<String>::new());
    }

    #[test]
    fn a_malformed_declaration_is_named() {
        const BAD: [Feature; 4] = [
            Feature::new("sansdomaine", &[Supply::Local]),
            Feature::new("reco.x", &[Supply::TentacleWith("reco.inconnue")]),
            Feature::new("reco.x", &[]),
            HOME,
        ];
        let found = problems(&BAD.iter().collect::<Vec<_>>());
        assert_eq!(found.len(), 4, "{found:?}");
    }
}
