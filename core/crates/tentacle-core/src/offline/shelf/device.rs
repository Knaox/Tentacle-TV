//! La page « Sur cet appareil », entière : la file en route, ce qui est prêt, la place.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::cards;
use super::kept::{self, Sort, size_of};
use super::outlook::{Head, Mood, Outlook};
use super::queue::{OfflineQueueRow, OfflineRowState, minutes, queue_row};
use super::ready::{OfflineReadyRow, film_row, series_row, share};
use super::watch;
use super::words::{self, OfflinePhrase};
use crate::context::CoreContext;
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::rules::connectivity::OfflineTransferWait;
use crate::offline::runtime::device as platform;
use crate::text::measure::size_text;

/// Le geste de toute la file qui vaut maintenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineQueueGesture {
    /// Tout attend le Wi-Fi : continuer en données mobiles.
    AcceptCellular,
    PauseAll,
    RetryFailed,
    ResumeAll,
}

/// Le haut de la page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineQueueHead {
    /// L'avancement du lot, de 0 à 99 ; `null` : une taille manque, voir `receivedText`.
    pub percent: Option<i64>,
    pub received_text: String,
    pub mood: Mood,
    /// Ce qu'elle fait, ou ce qu'elle attend, en mots.
    pub mood_text: OfflinePhrase,
    pub waits: Option<OfflineTransferWait>,
    /// Encore en route, sur tous ceux du lot.
    pub flying: i64,
    pub count: i64,
    pub minutes_left: Option<i64>,
    pub gesture: OfflineQueueGesture,
    pub can_pause: bool,
    pub can_resume: bool,
    /// Les titres en échec, ceux d'une série compris.
    pub failed: i64,
    pub rows: Vec<OfflineQueueRow>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineDeviceView {
    /// `null` : rien n'est en route.
    pub queue: Option<OfflineQueueHead>,
    pub ready: Vec<OfflineReadyRow>,
    pub used_text: String,
    /// `null` : l'app ne l'a pas mesuré.
    pub free_text: Option<String>,
    /// La part des titres dans ce que l'appareil peut encore donner, de 0 à 1 ; `null` : libre inconnu.
    pub used_share: Option<f64>,
    /// Les titres déjà vus, et ce que les retirer rendrait.
    pub watched_files: Vec<i64>,
    pub watched_text: String,
}

fn head_of(
    outlook: &Outlook,
    rows: Vec<OfflineQueueRow>,
    waits: Option<OfflineTransferWait>,
    lang: &str,
) -> OfflineQueueHead {
    let count = |number: usize| i64::try_from(number).unwrap_or(i64::MAX);
    let failed = count(
        rows.iter()
            .flat_map(|row| &row.titles)
            .filter(|title| title.state == OfflineRowState::Failed)
            .count(),
    );
    let minutes_left = outlook.seconds.map(minutes);
    let (can_pause, can_resume) = (
        rows.iter().any(|row| row.can_pause),
        rows.iter().any(|row| row.can_resume),
    );
    OfflineQueueHead {
        mood_text: words::mood(outlook.mood, waits, minutes_left, failed, lang),
        gesture: match waits {
            Some(OfflineTransferWait::Wifi) => OfflineQueueGesture::AcceptCellular,
            _ if can_pause => OfflineQueueGesture::PauseAll,
            _ if failed > 0 => OfflineQueueGesture::RetryFailed,
            _ => OfflineQueueGesture::ResumeAll,
        },
        percent: match outlook.head {
            Head::Percent(percent) => Some(i64::from(percent)),
            Head::Received(_) => None,
        },
        received_text: size_text(outlook.received, lang),
        mood: outlook.mood,
        waits,
        flying: count(outlook.flying),
        count: count(outlook.count),
        minutes_left,
        can_pause,
        can_resume,
        failed,
        rows,
    }
}

/// La page, d'après les lignes de la base. `used` : ce que prennent TOUS les fichiers, musique comprise.
pub fn view(
    context: &CoreContext,
    mut entries: Vec<OfflineListEntry>,
    used: i64,
    free: Option<i64>,
    lang: &str,
) -> OfflineDeviceView {
    let now = watch::read(context, &mut entries);
    let waits = platform::gate(context).and_then(|gate| gate.waits);
    let rows: Vec<OfflineQueueRow> = cards::cards(&entries, &now.members)
        .iter()
        .map(|card| queue_row(card, waits, &now, lang))
        .collect();
    let model = kept::of(&entries, Sort::Name);
    let total: i64 = entries
        .iter()
        .filter(|entry| entry.file.status == OfflineStatus::Complete)
        .map(size_of)
        .sum();
    OfflineDeviceView {
        queue: now.outlook.as_ref().map(|outlook| head_of(outlook, rows, waits, lang)),
        ready: (model.films.iter().map(|film| film_row(film, total, lang)))
            .chain(model.series.iter().map(|series| series_row(series, total, lang)))
            .collect(),
        used_text: size_text(used, lang),
        used_share: free.filter(|free| used + free > 0).map(|free| share(used, used + free)),
        free_text: free.map(|free| size_text(free, lang)),
        watched_text: size_text(model.watched_size, lang),
        watched_files: model.watched,
    }
}
