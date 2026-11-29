//! Ce qu'est une nouveauté — `apps/web/src/whatsNew/types.ts`, sans la scène
//! React : la scène est NOMMÉE, l'interface la dessine.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WhatsNewKind")]
pub enum Kind {
    New,
    Improved,
    Fixed,
}

/// Une nouveauté d'une version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Feature {
    /// Le préfixe de ses clés i18n (`v1_29_0` : celui du fichier de sa version).
    pub key_prefix: &'static str,
    /// Unique dans sa version.
    pub id: &'static str,
    pub kind: Kind,
    /// La scène qui la montre.
    pub scene: &'static str,
    /// « Voir dans l'app » : un chemin absolu de l'app.
    pub route: Option<&'static str>,
    /// La capacité du serveur sans laquelle la fonction n'existe pas.
    pub capability: Option<&'static str>,
    /// Le trait de l'appareil sans lequel la fonction n'existe pas ici.
    pub requires: Option<&'static str>,
    /// Montrée aux administrateurs seulement.
    pub admin_only: bool,
}

impl Feature {
    pub const fn new(key_prefix: &'static str, id: &'static str, kind: Kind, scene: &'static str) -> Self {
        Self {
            key_prefix,
            id,
            kind,
            scene,
            route: None,
            capability: None,
            requires: None,
            admin_only: false,
        }
    }

    pub const fn route(mut self, route: &'static str) -> Self {
        self.route = Some(route);
        self
    }

    pub const fn capability(mut self, capability: &'static str) -> Self {
        self.capability = Some(capability);
        self
    }

    pub const fn requires(mut self, trait_name: &'static str) -> Self {
        self.requires = Some(trait_name);
        self
    }

    pub const fn admin_only(mut self) -> Self {
        self.admin_only = true;
        self
    }
}

/// Une version et ses nouveautés (vide : « rien à montrer », en connaissance de cause).
#[derive(Clone, Copy, Debug)]
pub struct Release {
    pub version: &'static str,
    pub features: &'static [Feature],
}

impl Release {
    pub const fn new(version: &'static str, features: &'static [Feature]) -> Self {
        Self { version, features }
    }
}

/// Une nouveauté retenue pour l'écran, telle que la porte la rend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WhatsNewFeature")]
pub struct SelectedFeature {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub id: crate::wire::FixedStr,
    pub kind: Kind,
    /// Clés de l'espace `whatsNew`.
    pub title_key: String,
    pub body_key: String,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub scene: crate::wire::FixedStr,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub route: Option<crate::wire::FixedStr>,
    /// La version qui l'a livrée.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub version: crate::wire::FixedStr,
}

/// Les nouveautés à montrer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WhatsNewSelection")]
pub struct Selection {
    pub features: Vec<SelectedFeature>,
    /// La version vue dont on part (`null` : tout le registre).
    pub from: Option<String>,
    /// La plus récente version retenue.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub to: Option<crate::wire::FixedStr>,
    /// Plusieurs versions ont des nouveautés : l'en-tête dit « depuis la version… ».
    pub spans_releases: bool,
}
