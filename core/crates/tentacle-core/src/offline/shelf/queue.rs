//! UNE LIGNE DE LA FILE sur la page « Sur cet appareil » : un titre en route, ou une série entière. PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::cards::Card;
use super::kept::size_of;
use super::outlook::{cut, preparing};
use super::watch::QueueNow;
use super::words::{self, OfflinePhrase, Place};
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::rules::catalog::{KeptLine, kept_line};
use crate::offline::rules::connectivity::OfflineTransferWait;

/// Où en est un titre en route.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineRowState {
    Running,
    /// Le serveur fabrique la version allégée, ou prépare le morceau.
    Preparing,
    /// Arrivé, son index se refait.
    Finalizing,
    Queued,
    /// En données mobiles, « Wi-Fi seulement ».
    WaitsForWifi,
    /// Plus de réseau, ou plus de serveur : le moteur reprendra seul.
    WaitsForNetwork,
    Paused,
    Failed,
}

/// Un titre en route, ou une série entière.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineQueueRow {
    pub key: String,
    /// Le titre dont la photo illustre la ligne.
    pub item_id: String,
    /// Où mène la ligne : la fiche du titre, ou celle de la série ; `null` : une série sans identifiant.
    pub detail_id: Option<String>,
    pub series: bool,
    /// Le nom, série devant pour un épisode seul.
    pub name: KeptLine,
    /// Une série : ses épisodes arrivés, sur tous ceux du lot.
    pub landed: i64,
    pub count: i64,
    pub state: OfflineRowState,
    /// `null` : une taille manque.
    pub percent: Option<i64>,
    pub minutes_left: Option<i64>,
    pub error_code: Option<String>,
    /// La relance que le moteur a prévue (epoch, millisecondes).
    pub retry_at: Option<i64>,
    pub files: Vec<i64>,
    /// Ce que ces fichiers acceptent : mettre en pause, repartir.
    pub can_pause: bool,
    pub can_resume: bool,
    /// Chaque titre de la ligne, encore en route.
    pub titles: Vec<OfflineQueueTitle>,
    /// Ce que dit la ligne, morceau par morceau.
    pub note: Vec<OfflinePhrase>,
    /// Son affiche, sur le disque (chemin relatif à la racine) ; `null` : aucune.
    #[serde(default)]
    pub poster: Option<String>,
}

/// Un titre en route, seul ou parmi les épisodes d'une ligne.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineQueueTitle {
    pub file_id: i64,
    pub item_id: String,
    pub name: KeptLine,
    pub state: OfflineRowState,
    pub percent: Option<i64>,
    pub error_code: Option<String>,
    pub can_pause: bool,
    pub can_resume: bool,
    /// Où il en est, en mots.
    pub note: OfflinePhrase,
}

/// Des secondes en minutes entières, jamais trop peu.
pub fn minutes(seconds: f64) -> i64 {
    #[allow(clippy::cast_possible_truncation)]
    let minutes = (seconds / 60.0).ceil() as i64;
    minutes
}

/// Ce que dit la ligne. Un transfert commencé que rien ne fait avancer attend, lui aussi : son état en base ne change
/// qu'au retour du réseau. Tant que des octets arrivent (hors ligne à la main, ce qui est parti va au bout), il court.
fn state_of(entry: &OfflineListEntry, waits: Option<OfflineTransferWait>, now: &QueueNow) -> OfflineRowState {
    let parked = |otherwise| match waits {
        Some(OfflineTransferWait::Wifi) => OfflineRowState::WaitsForWifi,
        Some(OfflineTransferWait::Network) => OfflineRowState::WaitsForNetwork,
        None => otherwise,
    };
    let arriving = now.rates.iter().any(|(id, _)| *id == entry.file.id);
    let started = |state| if arriving { state } else { parked(state) };
    match entry.file.status {
        OfflineStatus::Downloading if entry.file.phase.as_deref() == Some("finalize") => OfflineRowState::Finalizing,
        OfflineStatus::Downloading if preparing(entry) => started(OfflineRowState::Preparing),
        OfflineStatus::Downloading => started(OfflineRowState::Running),
        OfflineStatus::Paused if cut(entry) => parked(OfflineRowState::WaitsForNetwork),
        OfflineStatus::Paused => OfflineRowState::Paused,
        OfflineStatus::Error => OfflineRowState::Failed,
        _ => parked(OfflineRowState::Queued),
    }
}

/// Où en est un titre que rien ne retient : ce que l'ordinateur en dit, sans portillon ni débit.
pub fn plain_state(entry: &OfflineListEntry) -> OfflineRowState {
    let nothing = QueueNow {
        outlook: None,
        members: Vec::new(),
        rates: Vec::new(),
    };
    state_of(entry, None, &nothing)
}

/// L'état d'une série en route : celui de l'épisode le plus vivant.
fn liveliest(states: impl Iterator<Item = OfflineRowState>) -> OfflineRowState {
    use OfflineRowState as S;
    const ORDER: [S; 8] = [
        S::Running,
        S::Finalizing,
        S::Preparing,
        S::Queued,
        S::WaitsForWifi,
        S::WaitsForNetwork,
        S::Paused,
        S::Failed,
    ];
    let states: Vec<S> = states.collect();
    ORDER
        .into_iter()
        .find(|state| states.contains(state))
        .unwrap_or(S::Queued)
}

fn percent_of(entries: &[&OfflineListEntry]) -> Option<i64> {
    let total: i64 = entries.iter().map(|entry| size_of(entry)).sum();
    let known = entries.iter().all(|entry| {
        entry.file.status == OfflineStatus::Complete || entry.file.expected_size.is_some_and(|size| size > 0)
    });
    let done: i64 = entries.iter().map(|entry| entry.file.bytes_done).sum();
    (known && total > 0).then(|| (done.saturating_mul(100) / total).clamp(0, 99))
}

fn can_pause(entry: &OfflineListEntry) -> bool {
    matches!(entry.file.status, OfflineStatus::Queued | OfflineStatus::Downloading) || cut(entry)
}

fn can_resume(entry: &OfflineListEntry) -> bool {
    entry.file.status == OfflineStatus::Error || (entry.file.status == OfflineStatus::Paused && entry.paused_by_user)
}

fn queue_title(entry: &OfflineListEntry, waits: Option<OfflineTransferWait>, now: &QueueNow) -> OfflineQueueTitle {
    let (state, percent) = (state_of(entry, waits, now), percent_of(&[entry]));
    let code = entry.file.error_code.as_deref();
    OfflineQueueTitle {
        note: words::state(state, percent, code, false, Place::Handheld),
        file_id: entry.file.id,
        item_id: entry.file.item_id.clone(),
        name: words::handheld_line(kept_line(entry, true)),
        state,
        percent,
        error_code: entry.file.error_code.clone(),
        can_pause: can_pause(entry),
        can_resume: can_resume(entry),
    }
}

/// Une ligne de la file, d'après sa carte.
pub fn queue_row(card: &Card, waits: Option<OfflineTransferWait>, now: &QueueNow, lang: &str) -> OfflineQueueRow {
    let (waiting, landed): (Vec<&OfflineListEntry>, Vec<&OfflineListEntry>) = match card {
        Card::Single(entry) => (vec![entry.as_ref()], Vec::new()),
        Card::Series { waiting, landed, .. } => (waiting.iter().collect(), landed.iter().collect()),
    };
    // Le premier de la file fait l'image et le nom ; `cards` n'en rend jamais une vide.
    let first = waiting[0];
    let every: Vec<&OfflineListEntry> = waiting.iter().chain(&landed).copied().collect();
    let rate: f64 = now
        .rates
        .iter()
        .filter(|(id, _)| waiting.iter().any(|entry| entry.file.id == *id))
        .map(|(_, rate)| rate)
        .sum();
    let percent = percent_of(&every);
    let left: i64 = waiting
        .iter()
        .map(|entry| (size_of(entry) - entry.file.bytes_done).max(0))
        .sum();
    #[allow(clippy::cast_precision_loss)]
    let minutes_left = (rate > 0.0 && percent.is_some()).then(|| minutes(left as f64 / rate));
    let failed = waiting.iter().find(|entry| entry.file.status == OfflineStatus::Error);
    let count = |entries: &[&OfflineListEntry]| i64::try_from(entries.len()).unwrap_or(i64::MAX);
    let mut row = OfflineQueueRow {
        note: Vec::new(),
        poster: None,
        key: match card {
            Card::Single(entry) => format!("file:{}", entry.file.id),
            Card::Series { key, .. } => format!("series:{key}"),
        },
        item_id: first.file.item_id.clone(),
        detail_id: match card {
            Card::Single(entry) => Some(entry.file.item_id.clone()),
            Card::Series { .. } => first.series_id.clone(),
        },
        series: matches!(card, Card::Series { .. }),
        name: match card {
            Card::Single(entry) => words::handheld_line(kept_line(entry, false)),
            Card::Series { name, .. } => KeptLine {
                key: None,
                series: name.clone(),
                season: 0,
                episode: 0,
                title: name.clone(),
            },
        },
        landed: count(&landed),
        count: count(&every),
        state: liveliest(waiting.iter().map(|entry| state_of(entry, waits, now))),
        percent,
        minutes_left,
        error_code: failed.and_then(|entry| entry.file.error_code.clone()),
        retry_at: waiting.iter().filter_map(|entry| entry.file.next_retry_at).min(),
        files: waiting.iter().map(|entry| entry.file.id).collect(),
        can_pause: waiting.iter().any(|entry| can_pause(entry)),
        can_resume: waiting.iter().any(|entry| can_resume(entry)),
        titles: waiting.iter().map(|entry| queue_title(entry, waits, now)).collect(),
    };
    row.note = words::queue_note(&row, lang);
    row
}

#[cfg(test)]
mod tests {
    use super::super::testing::entry;
    use super::*;

    #[test]
    fn a_transfer_nothing_feeds_waits_like_the_others_and_an_arriving_one_runs() {
        let now = |rates| QueueNow {
            outlook: None,
            members: Vec::new(),
            rates,
        };
        let (still, moving) = (now(Vec::new()), now(vec![(1, 4096.0)]));
        let mut film = entry(1, OfflineStatus::Downloading, (50, Some(100)), None);
        let network = Some(OfflineTransferWait::Network);
        // L'app s'ouvre serveur éteint : la base dit encore « en route ».
        assert_eq!(state_of(&film, network, &still), OfflineRowState::WaitsForNetwork);
        assert_eq!(
            state_of(&film, Some(OfflineTransferWait::Wifi), &still),
            OfflineRowState::WaitsForWifi
        );
        // Hors ligne à la main : ce qui était parti arrive toujours.
        assert_eq!(state_of(&film, network, &moving), OfflineRowState::Running);
        assert_eq!(state_of(&film, None, &still), OfflineRowState::Running);
        // Mis de côté à la perte du Wi-Fi : il attend le Wi-Fi, son débit d'avant à peine éteint.
        let held = entry(1, OfflineStatus::Paused, (50, Some(100)), None);
        assert_eq!(
            state_of(&held, Some(OfflineTransferWait::Wifi), &moving),
            OfflineRowState::WaitsForWifi
        );
        // Tout est arrivé, l'index se refait sur l'appareil : le réseau n'y est pour rien.
        film.file.phase = Some("finalize".into());
        assert_eq!(state_of(&film, network, &still), OfflineRowState::Finalizing);
    }
}
