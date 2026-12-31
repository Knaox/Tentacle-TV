//! LE SUIVI D'UN LOT, EN MOTS : ce que l'écran verrouillé (Live Activity d'iOS) et la notification d'Android écrivent, et
//! l'annonce « Prêt à regarder hors ligne ». PUR.
//!
//! L'app donne ses mots une fois, dans sa langue (`offline.followTransfers`) ; le moteur les remplit, JavaScript endormi
//! ou non. Un compte à rebours ne s'écrit QUE pour une phase `transferring` qui a une fin : une attente se dit, elle ne
//! se décompte pas.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::live::OfflineLivePhase;
use super::live_publish::OfflineLiveContent;
use crate::offline::engine::listing::{OfflineKind, OfflineListEntry};
use crate::playback::tracking::{EpisodeCodeStyle, format_episode_code};
use crate::text::encode_uri_component;
use crate::text::measure::{DurationStyle, duration_text};
use crate::text::when::is_french;

/// Une phrase qui compte : au singulier, au pluriel. `{{count}}` y prend le nombre.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineCountWords {
    pub one: String,
    pub other: String,
}

/// Les mots de l'app, tels que ses traductions les écrivent : `{{count}}`, `{{series}}`, `{{time}}`, `{{title}}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineFollowWords {
    /// Le canal de la notification d'Android, et son bouton.
    pub channel: String,
    pub pause_all: String,
    /// « 3 titres », « Dark · 3 épisodes ».
    pub titles: OfflineCountWords,
    pub series: OfflineCountWords,
    /// « Prêt dans » (devant un compte à rebours natif), « Prêt dans {{time}} ».
    pub ready_in: String,
    pub ready_in_time: String,
    pub estimating: String,
    pub finalizing: String,
    pub waiting_wifi: String,
    pub waiting_network: String,
    pub paused: String,
    pub retrying: String,
    /// Le suivi en direct coupé, la notification d'Android ne dit que cela : « Transferts en cours », « 3 titres en
    /// préparation ».
    pub transfers: String,
    pub preparing: OfflineCountWords,
    /// « Prêt à regarder hors ligne » : `one` nomme le titre, `other` les compte.
    pub ready_title: String,
    pub ready: OfflineCountWords,
    pub ready_series: String,
    pub disk_full_title: String,
    pub disk_full: String,
}

/// Ce que l'écran verrouillé et la notification affichent, tel quel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineFollowCard {
    /// Le titre, la série et son compte, ou le compte seul.
    pub headline: String,
    /// L'état, en toutes lettres.
    pub status: String,
    pub ready_in_label: String,
    pub phase: OfflineLivePhase,
    /// Pour-cent entier ; `null` sans taille connue.
    pub percent: Option<i64>,
    pub percent_text: Option<String>,
    /// La fin estimée, et le départ virtuel d'une barre qui avance seule (epoch, millisecondes).
    pub ends_at_ms: Option<f64>,
    pub bar_start_ms: Option<f64>,
    /// Où mène un toucher ; `null` : à l'app.
    pub deep_link: Option<String>,
    pub channel: String,
    pub pause_label: String,
    /// iOS, app derrière : quelques secondes de plus, le temps de mesurer ou de finir. Sans elles, l'écran verrouillé
    /// dirait « Calcul du temps restant… » jusqu'au bout.
    pub holds: bool,
}

/// Une annonce à poser dans le centre du téléphone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum OfflineNotice {
    /// Un premier transfert part : c'est le moment de demander la permission.
    AskPermission,
    Ready {
        title: String,
        body: String,
        /// Un seul titre : le toucher l'ouvre.
        item_id: Option<String>,
    },
    DiskFull {
        title: String,
        body: String,
    },
}

fn fill(template: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(template.to_owned(), |text, (name, value)| {
        text.replace(&format!("{{{{{name}}}}}"), value)
    })
}

/// Zéro et un sont au singulier en français, un seul en anglais.
fn counted(words: &OfflineCountWords, count: i64, lang: &str, values: &[(&str, &str)]) -> String {
    let single = count == 1 || (count == 0 && is_french(lang));
    let number = count.to_string();
    let template = if single { &words.one } else { &words.other };
    fill(&fill(template, values), &[("count", &number)])
}

/// « S01E05 · Et voici… » : sans son code, « Et voici Naruto Uzumaki » ne dirait pas de quel épisode il s'agit.
pub fn entry_title(entry: &OfflineListEntry) -> String {
    let name = entry.title.as_deref().unwrap_or(&entry.file.item_id);
    #[allow(clippy::cast_precision_loss)]
    match entry.index_number.filter(|_| entry.kind == Some(OfflineKind::Episode)) {
        Some(episode) => {
            let season = entry.parent_index_number.unwrap_or(1) as f64;
            let code = format_episode_code(Some(season), Some(episode as f64), EpisodeCodeStyle::Padded);
            format!("{code} · {name}")
        }
        None => name.to_owned(),
    }
}

/// Le suivi en direct, écrit à cet instant.
pub fn card(
    content: &OfflineLiveContent,
    entries: &[OfflineListEntry],
    words: &OfflineFollowWords,
    lang: &str,
    now_ms: f64,
) -> OfflineFollowCard {
    let single = content.single.as_deref();
    let named = single.and_then(|id| entries.iter().find(|entry| entry.file.item_id == id));
    let headline = match (named, single, &content.series_name) {
        (Some(entry), ..) => entry_title(entry),
        (None, None, Some(series)) => counted(&words.series, content.remaining, lang, &[("series", series)]),
        _ => counted(&words.titles, content.remaining, lang, &[]),
    };
    let left = content
        .ends_at_ms
        .and_then(|end| duration_text((end - now_ms).max(0.0), lang, DurationStyle::Wait));
    let status = match (content.phase, left) {
        (OfflineLivePhase::Transferring, Some(left)) => fill(&words.ready_in_time, &[("time", &left)]),
        (OfflineLivePhase::Transferring | OfflineLivePhase::Estimating, _) => words.estimating.clone(),
        (OfflineLivePhase::Finalizing, _) => words.finalizing.clone(),
        (OfflineLivePhase::WaitingWifi, _) => words.waiting_wifi.clone(),
        (OfflineLivePhase::WaitingNetwork, _) => words.waiting_network.clone(),
        (OfflineLivePhase::Paused, _) => words.paused.clone(),
        (OfflineLivePhase::Retrying, _) => words.retrying.clone(),
    };
    OfflineFollowCard {
        headline,
        status,
        ready_in_label: words.ready_in.clone(),
        phase: content.phase,
        percent: content.percent,
        percent_text: content.percent.map(percent_text),
        ends_at_ms: content.ends_at_ms,
        bar_start_ms: content.bar_start_ms,
        // « Sur cet appareil », où l'on voit les transferts avancer, ce titre en tête (demande de Damien, 20/10).
        deep_link: Some(match single {
            Some(id) => format!("tentacle://on-device?item={}", encode_uri_component(id)),
            None => "tentacle://on-device".to_owned(),
        }),
        channel: words.channel.clone(),
        pause_label: words.pause_all.clone(),
        holds: matches!(
            content.phase,
            OfflineLivePhase::Estimating | OfflineLivePhase::Finalizing
        ),
    }
}

fn percent_text(percent: i64) -> String {
    format!("{percent} %")
}

/// Android exige une notification tant qu'un transfert tient l'app : le suivi en direct coupé (ou un profil ouvert), elle
/// ne dit que combien de titres, et où ils en sont.
/// `count` : tout ce qui est en route, musique comprise.
pub fn plain_card(count: i64, percent: Option<i64>, words: &OfflineFollowWords, lang: &str) -> OfflineFollowCard {
    let preparing = counted(&words.preparing, count.max(1), lang, &[]);
    OfflineFollowCard {
        headline: words.transfers.clone(),
        status: match percent {
            Some(percent) => format!("{preparing} · {}", percent_text(percent)),
            None => preparing,
        },
        ready_in_label: words.ready_in.clone(),
        phase: OfflineLivePhase::Estimating,
        percent,
        percent_text: None,
        ends_at_ms: None,
        bar_start_ms: None,
        deep_link: None,
        channel: words.channel.clone(),
        pause_label: words.pause_all.clone(),
        holds: false,
    }
}

/// UNE phrase pour un lot de titres devenus lisibles : un seul se nomme ; les épisodes d'une même série se comptent sous
/// son nom, le cas courant quand on garde une saison ; un mélange se compte seulement.
pub fn ready_notice(ready: &[OfflineListEntry], words: &OfflineFollowWords, lang: &str) -> Option<OfflineNotice> {
    let first = ready.first()?;
    let count = i64::try_from(ready.len()).unwrap_or(i64::MAX);
    let series_of = |entry: &OfflineListEntry| {
        (entry.series_name.clone()).filter(|name| entry.kind == Some(OfflineKind::Episode) && !name.is_empty())
    };
    let series = series_of(first).filter(|name| ready.iter().all(|entry| series_of(entry).as_ref() == Some(name)));
    let body = match (count, series) {
        (1, _) => counted(&words.ready, 1, lang, &[("title", &entry_title(first))]),
        (_, Some(series)) => fill(
            &words.ready_series,
            &[("series", &series), ("count", &count.to_string())],
        ),
        _ => counted(&words.ready, count, lang, &[]),
    };
    Some(OfflineNotice::Ready {
        title: words.ready_title.clone(),
        body,
        item_id: (count == 1).then(|| first.file.item_id.clone()),
    })
}

/// Un transfert arrêté faute de place.
pub fn disk_full_notice(entry: &OfflineListEntry, words: &OfflineFollowWords) -> OfflineNotice {
    OfflineNotice::DiskFull {
        title: words.disk_full_title.clone(),
        body: fill(&words.disk_full, &[("title", &entry_title(entry))]),
    }
}

#[cfg(test)]
#[path = "follow_tests.rs"]
pub(crate) mod tests;
