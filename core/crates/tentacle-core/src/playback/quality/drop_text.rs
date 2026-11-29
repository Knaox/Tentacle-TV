//! Les MOTS d'une baisse de qualité : sa clé (pour ne pas la redire), ses
//! débits écrits, ses phrases — et le message éphémère « Qualité réduite ».
//!
//! Portage à l'identique de la fin de `player/qualityDrop.ts` et de
//! `notices/qualityDropNotice.ts` (shared).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::drop::QualityDrop;
use super::js_locale_tag::is_structurally_valid_language_tag;
use super::js_number_format::{js_intl_fixed, js_to_fixed};
use crate::playback::js_number::{js_number_string, js_round};
use crate::playback::plan::Params;

/// Deux baisses de même cause et mêmes chiffres disent la même chose : on ne la répète pas.
pub fn quality_drop_key(drop: &QualityDrop) -> String {
    match drop {
        QualityDrop::Network { .. } => "network".to_owned(),
        QualityDrop::RemoteLimit { limit_bps } => {
            format!("remoteLimit:{}", js_number_string(js_round(limit_bps / 100_000.0)))
        }
        QualityDrop::Server { conversion } => format!("server:{}", conversion.as_str()),
    }
}

/// Mégabits par seconde, arrondis pour la lecture : une décimale sous 10,
/// aucune au-dessus — écrits dans la langue de l'interface (« 6,4 » en
/// français).
///
/// `locale` : la balise de langue de l'interface. Mal formée (« fr_FR »),
/// `Intl` la refuse et le nombre s'écrit par `toFixed`. Absente, JavaScript
/// prend la langue du système ; le cœur n'en a pas : il écrit à l'anglaise
/// (cf. `js_number_format`).
pub fn format_mbps(bps: f64, locale: Option<&str>) -> String {
    let value = bps / 1e6;
    let digits = if value >= 10.0 { 0 } else { 1 };
    match locale {
        Some(tag) if !is_structurally_valid_language_tag(tag) => js_to_fixed(value, digits),
        _ => js_intl_fixed(value, locale, digits),
    }
}

/// Les phrases d'une baisse — clés de l'espace i18n `player`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QualityDropText {
    /// La phrase du message éphémère.
    pub key: String,
    /// La ligne courte du menu Qualité, sous « Auto ».
    pub menu_key: String,
    #[ts(type = "Record<string, string>")]
    pub values: Params,
}

/// Les phrases de chaque cause — le message, et sa ligne relisible dans le menu.
pub fn quality_drop_text(drop: &QualityDrop, locale: Option<&str>) -> QualityDropText {
    let mut values = Params::default();
    let name = match drop {
        QualityDrop::Network {
            measured_bps,
            needed_bps,
        } => {
            values.set("measured", format_mbps(*measured_bps, locale));
            values.set("source", format_mbps(*needed_bps, locale));
            "network".to_owned()
        }
        QualityDrop::RemoteLimit { limit_bps } => {
            values.set("limit", format_mbps(*limit_bps, locale));
            "remoteLimit".to_owned()
        }
        QualityDrop::Server { conversion } => format!("server_{}", conversion.as_str()),
    };
    QualityDropText {
        key: format!("player:qualityDrop.{name}"),
        menu_key: format!("player:qualityDropMenu.{name}"),
        values,
    }
}

/// Le rappel du COMPTE qui masque le message pour de bon (liste fermée
/// `help/dismissibleHints.ts`). ⚠️ Traverse le réseau : ne se renomme pas.
pub const QUALITY_DROP_HINT: &str = "autoQuality";

/// Le temps de lecture : celui de toute info surgissante (`NOTICE_AUTO_HIDE_MS`).
pub const QUALITY_DROP_NOTICE_MS: f64 = 6000.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QualityDropNoticeInput {
    pub drop: Option<QualityDrop>,
    /// La première image est affichée.
    pub started: bool,
    /// Le compte l'a masqué pour de bon ? Absent tant que ses rappels ne sont
    /// pas lus : on attend, plutôt qu'un message qui paraît puis disparaît.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub dismissed: Option<bool>,
    /// Les baisses déjà dites pendant cette lecture (`quality_drop_key`).
    pub shown: Vec<String>,
}

/// La baisse à dire maintenant (sa clé), ou `None`. Le message attend la
/// PREMIÈRE IMAGE, et ne paraît qu'une fois par baisse et par lecture : une
/// relance de flux qui retombe sur la même cause ne le rejoue pas.
pub fn quality_drop_notice_due(input: &QualityDropNoticeInput) -> Option<String> {
    let drop = input.drop.as_ref()?;
    if !input.started || input.dismissed != Some(false) {
        return None;
    }
    let key = quality_drop_key(drop);
    (!input.shown.contains(&key)).then_some(key)
}

/// Le message à dire : sa clé (à noter dans `shown` une fois dit), ses mots, son temps de lecture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QualityDropNoticeView {
    pub key: String,
    pub text: QualityDropText,
    pub duration_ms: f64,
}

/// `quality_drop_notice_due` et ses mots, d'un seul geste (un client du même processus).
pub fn quality_drop_notice_view(input: &QualityDropNoticeInput, locale: Option<&str>) -> Option<QualityDropNoticeView> {
    let key = quality_drop_notice_due(input)?;
    let text = quality_drop_text(input.drop.as_ref()?, locale);
    Some(QualityDropNoticeView {
        key,
        text,
        duration_ms: QUALITY_DROP_NOTICE_MS,
    })
}
