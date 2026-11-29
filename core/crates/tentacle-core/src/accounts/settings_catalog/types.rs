//! Les FORMES du catalogue des réglages — pendant de `settingsCatalogTypes.ts`
//! et de `wideSettingsTypes.ts`. Deux catalogues, une grammaire : des
//! rubriques, des groupes, des entrées, leurs conditions et leur portée.
//! ⚠️ Les identifiants nomment des routes, des ancres et des clés i18n : ils
//! ne se renomment jamais. Un champ absent du TypeScript reste ABSENT ici.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Un libellé : sa clé et son espace i18n.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct SettingsI18nRef {
    pub ns: String,
    pub key: String,
}

/// Ce qu'une entrée exige pour paraître — les conditions du catalogue du
/// mobile, puis celles que seul le web large connaît.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SettingsRequirement {
    Online,
    Admin,
    OfflineVisible,
    CanGoOffline,
    Family,
    FamilyEntry,
    CanSwitchProfile,
    LaunchAsked,
    LiquidGlass,
    AdvancedEngine,
    EngineOptions,
    BootIntro,
    LiveTransfers,
    Personal,
    // Les droits de la session (`SettingsAbility`).
    Tickets,
    ManageAccount,
    PairDevices,
    Push,
    Invites,
    // Le web large et le bureau.
    DesktopApp,
    GlassToggle,
    Octave,
    Downloads,
    BackgroundTransfers,
    HardwareDecoding,
    HdrAuto,
    LinuxSession,
    /// Les recommandations hors bibliothèque d'une extension de demande (nom du catalogue partagé).
    #[serde(rename = "vigieReco")]
    ExtensionReco,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SettingsEntryKind {
    Control,
    Pane,
    Screen,
    Action,
    Block,
}

/// Une entrée du catalogue du mobile et du web étroit.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SettingsCatalogEntry {
    pub kind: SettingsEntryKind,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<SettingsI18nRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub destructive: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub requires: Option<Vec<SettingsRequirement>>,
    /// Le serveur doit déclarer cette capacité.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub capability: Option<String>,
    /// Les clients où l'entrée existe ; absent = tous.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub platforms: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct SettingsCatalogGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<SettingsI18nRef>,
    /// La phrase sous la carte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub caption: Option<SettingsI18nRef>,
    /// La portée commune du groupe (`account` ou `device`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scope: Option<String>,
    pub entries: Vec<SettingsCatalogEntry>,
}

/// Le résumé d'une rubrique sous son nom : le premier dont les conditions tiennent.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct SettingsSectionSummary {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub requires: Option<Vec<SettingsRequirement>>,
    pub label: SettingsI18nRef,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct SettingsCatalogSection {
    pub id: String,
    pub icon: String,
    pub label: SettingsI18nRef,
    pub summaries: Vec<SettingsSectionSummary>,
    pub groups: Vec<SettingsCatalogGroup>,
}

/// La portée et le type de contrôle d'un réglage sur place.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct SettingsControlSpec {
    /// `account`, `device`, ou rien : pas un réglage (une information, un geste, un renvoi).
    pub scope: Option<String>,
    #[serde(rename = "type")]
    pub control_type: String,
}

/// Un réglage du web large : son identifiant est aussi son ancre (`#<id>`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct WideSettingEntry {
    pub id: String,
    /// `account`, `device`, `octave`, ou rien : pas un réglage.
    pub scope: Option<String>,
    pub label: SettingsI18nRef,
    /// La phrase qui dit ce que fait le réglage.
    pub description: SettingsI18nRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub keywords: Option<SettingsI18nRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub requires: Option<Vec<SettingsRequirement>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub capability: Option<String>,
    /// Un réglage RARE : sa page le replie sous « Avancé ».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub advanced: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct WideSettingsGroup {
    /// L'ancre du groupe, unique dans sa rubrique.
    pub id: String,
    pub title: SettingsI18nRef,
    pub entries: Vec<WideSettingEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WideSettingsSection {
    /// Le segment d'URL (`/settings/<id>`).
    pub id: String,
    pub rail_group: String,
    pub label: SettingsI18nRef,
    pub intro: SettingsI18nRef,
    pub groups: Vec<WideSettingsGroup>,
}

/// Ce que le client sait de l'appareil, du compte et du serveur — le contexte
/// des deux catalogues (les faits du web large à la fin, absents : faux).
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct SettingsCatalogContext {
    /// `mobile` ou `web`.
    pub platform: String,
    /// Ce que le serveur déclare.
    pub capabilities: Vec<String>,
    pub offline: bool,
    pub is_admin: bool,
    pub offline_visible: bool,
    pub can_go_offline: bool,
    pub family: bool,
    /// Absent : oui (le comportement d'avant).
    #[ts(optional)]
    pub family_entry: Option<bool>,
    pub can_switch_profile: bool,
    /// Absent : oui (serveur d'avant).
    #[ts(optional)]
    pub launch_asked: Option<bool>,
    pub liquid_glass: bool,
    pub advanced_engine: bool,
    pub engine_options: bool,
    /// Les droits de cette session (vides tant qu'ils ne sont pas connus).
    pub abilities: Vec<SettingsRequirement>,
    pub boot_intro: bool,
    pub live_transfers: bool,
    /// L'app est ouverte au nom d'un autre profil de la famille.
    pub profile_session: bool,
    pub desktop_app: bool,
    pub glass_toggle: bool,
    pub octave: bool,
    pub downloads: bool,
    /// Absent : la coquille ne le dit pas — la ligne n'existe pas.
    #[ts(optional)]
    pub background_transfers: Option<bool>,
    pub hardware_decoding: bool,
    pub hdr_auto: bool,
    pub linux_session: bool,
    /// Absent : pas encore su — la ligne reste.
    #[ts(optional)]
    #[serde(rename = "vigieReco")]
    pub extension_reco: Option<bool>,
}
