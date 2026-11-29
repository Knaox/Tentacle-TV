//! Les ENTRÉES et les SORTIES du modèle d'attention — portage de
//! `packages/shared/src/adminAttention/attentionModel.ts`.
//!
//! Une source a TROIS états, comme dans le TypeScript : absente (pas encore
//! répondu, `undefined`), `null` (échec, ou inconnue de ce serveur), ou sa
//! valeur. En Rust : `None`, `Some(None)`, `Some(Some(v))` — le champ absent
//! du JSON vaut `None`, un `null` explicite vaut `Some(None)` (`present`).

use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

/// Garde la différence entre « absent » et « `null` » (voir l'en-tête).
pub(crate) fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(deserializer).map(Some)
}

/// Ce qui est cassé — jamais masquable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminBlockingId")]
pub enum BlockingId {
    JellyfinNotConfigured,
    JellyfinUnreachable,
    JellyfinKeyRejected,
    DatabaseDown,
    JellyfinIncompatible,
    ServerUpdateRequired,
    ExtensionsRefused,
    DatabaseSourceChanged,
    DatabaseNeverMigrated,
}

/// Ce qui rendrait Tentacle meilleur — masquable par le compte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminRecommendationId")]
pub enum RecommendationId {
    PublicUrl,
    TmdbKey,
    Jellyfin,
    SegmentPlugins,
    DirectPlay,
    RemoveMariadb,
}

impl RecommendationId {
    /// L'ordre de lecture : la sécurité, puis ce que voient tous les comptes, puis le confort.
    pub const ORDER: [RecommendationId; 6] = [
        Self::PublicUrl,
        Self::TmdbKey,
        Self::Jellyfin,
        Self::SegmentPlugins,
        Self::DirectPlay,
        Self::RemoveMariadb,
    ];

    /// Le rappel qui la masque (`help/dismissibleHints.ts`, liste FERMÉE —
    /// ces clés traversent le réseau : elles ne se renomment jamais).
    pub fn hint(self) -> &'static str {
        match self {
            Self::PublicUrl => "adminPublicUrl",
            Self::TmdbKey => "adminTmdbKey",
            Self::Jellyfin => "adminJellyfin",
            Self::SegmentPlugins => "adminSegmentPlugins",
            Self::DirectPlay => "adminDirectPlay",
            Self::RemoveMariadb => "adminRemoveMariadb",
        }
    }
}

/// Jellyfin vu du serveur (`state` + son détail).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "kebab-case")]
#[ts(export, rename = "AdminJellyfinLink")]
pub enum JellyfinLink {
    Connected,
    NotConfigured {
        missing: Vec<String>,
    },
    Unreachable {
        #[serde(default)]
        #[ts(optional)]
        health: Option<String>,
    },
    Rejected {
        reason: String,
    },
}

/// Une adresse vérifiée (`serverLinksVerdict.ts`) — seuls son rôle et ses soucis comptent ici.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminLinkEndpoint")]
pub struct LinkEndpoint {
    pub role: String,
    pub issues: Vec<String>,
}

/// Une ligne de vérification des adresses (`publicUrl`, `directPlay`…).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminLinkCheck")]
pub struct LinkCheck {
    pub id: String,
    pub state: String,
    pub endpoints: Vec<LinkEndpoint>,
}

/// Un réglage de Jellyfin, résumé à ce que le tableau de bord en lit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminSetupCheckState")]
pub struct SetupCheckState {
    pub id: String,
    pub level: String,
    pub state: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminJellyfinSetup")]
pub struct JellyfinSetup {
    pub restart_pending: bool,
    pub checks: Vec<SetupCheckState>,
}

/// La migration MariaDB → SQLite vue du tableau de bord.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminDatabaseMigration")]
pub struct DatabaseMigrationAttention {
    pub legacy: String,
    pub source_configured: bool,
    pub source_changed: Option<String>,
    pub cache_done: bool,
    pub removal: String,
}

/// Masquée par le compte ? Absent : pas encore lu — la recommandation attend.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, rename = "AdminDismissed")]
pub struct Dismissed {
    #[ts(optional)]
    pub public_url: Option<bool>,
    #[ts(optional)]
    pub tmdb_key: Option<bool>,
    #[ts(optional)]
    pub jellyfin: Option<bool>,
    #[ts(optional)]
    pub segment_plugins: Option<bool>,
    #[ts(optional)]
    pub direct_play: Option<bool>,
    #[ts(optional)]
    pub remove_mariadb: Option<bool>,
}

impl Dismissed {
    pub fn get(&self, id: RecommendationId) -> Option<bool> {
        match id {
            RecommendationId::PublicUrl => self.public_url,
            RecommendationId::TmdbKey => self.tmdb_key,
            RecommendationId::Jellyfin => self.jellyfin,
            RecommendationId::SegmentPlugins => self.segment_plugins,
            RecommendationId::DirectPlay => self.direct_play,
            RecommendationId::RemoveMariadb => self.remove_mariadb,
        }
    }
}

/// Les lectures, déjà résumées. Voir l'en-tête pour les trois états.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminAttentionSources")]
pub struct AttentionSources {
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<JellyfinLink>", optional = nullable)]
    pub jellyfin: Option<Option<JellyfinLink>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<String>", optional = nullable)]
    pub admin_key: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<bool>", optional = nullable)]
    pub database_down: Option<Option<bool>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<bool>", optional = nullable)]
    pub tmdb_configured: Option<Option<bool>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<Vec<LinkCheck>>", optional = nullable)]
    pub links: Option<Option<Vec<LinkCheck>>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<JellyfinSetup>", optional = nullable)]
    pub jellyfin_setup: Option<Option<JellyfinSetup>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<String>", optional = nullable)]
    pub jellyfin_version: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<String>", optional = nullable)]
    pub server_update: Option<Option<String>>,
    /// `microsoft-store` : l'app Windows (variante `store`, sans commande).
    #[serde(default)]
    #[ts(optional)]
    pub server_update_channel: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<Vec<String>>", optional = nullable)]
    pub refused_extensions: Option<Option<Vec<String>>>,
    /// Ce que le serveur sait faire (`serverCapabilities.ts`).
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Absent (serveur d'avant 1.25) : rien à attendre.
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<DatabaseMigrationAttention>", optional = nullable)]
    pub database_migration: Option<Option<DatabaseMigrationAttention>>,
    #[serde(default)]
    pub dismissed: Dismissed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminBlockingEntry")]
pub struct BlockingEntry {
    pub id: BlockingId,
    /// La cause précise, pour le texte ; `null` : une seule cause possible.
    pub variant: Option<String>,
    /// Ce que l'entrée nomme (les extensions refusées) ; vide le plus souvent.
    pub items: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminRecommendationEntry")]
pub struct RecommendationEntry {
    pub id: RecommendationId,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub hint: crate::wire::FixedStr,
    pub variant: Option<String>,
    pub items: Vec<String>,
}

/// Ce que montre la vue d'ensemble, en tête.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminAttention {
    /// Toutes les sources ont répondu (ou échoué) : l'état en une ligne peut se dire.
    pub settled: bool,
    pub blocking: Vec<BlockingEntry>,
    pub recommendations: Vec<RecommendationEntry>,
    /// Les recommandations masquées par le compte, à « Afficher ».
    pub hidden: Vec<RecommendationEntry>,
}
