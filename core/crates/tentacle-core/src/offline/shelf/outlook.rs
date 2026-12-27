//! OÙ EN EST LA FILE, en un mot et un nombre : ce que dit le haut de la page. PUR — rien d'inventé : une taille
//! inconnue ne donne pas de pourcentage, un débit qui n'est pas mesuré ne donne pas de temps.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};
use crate::offline::rules::catalog::OfflineQueueLotProgress;

/// L'état d'ensemble, du plus vivant au plus bloqué.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "OfflineQueueMood")]
pub enum Mood {
    /// Des octets arrivent.
    Running,
    /// Le serveur fabrique la version allégée : rien n'arrive encore.
    Preparing,
    /// Tout attend son tour, rien ne part.
    Waiting,
    /// La connexion a lâché : le moteur reprendra seul.
    Cut,
    /// Le disque est plein.
    NoRoom,
    Paused,
    Failed,
}

/// Le grand nombre de la scène.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    /// L'avancement du lot, de 0 à 99 : cent, c'est arrivé.
    Percent(u32),
    /// Une taille manque : ce qui est reçu.
    Received(i64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outlook {
    pub mood: Mood,
    pub head: Head,
    /// Le titre qui fait la scène.
    pub leader: i64,
    /// Encore en route, en pause et en échec compris.
    pub flying: usize,
    /// Déjà arrivés, sur tous ceux du lot.
    pub done: usize,
    pub count: usize,
    pub received: i64,
    /// La taille du lot, quand toutes sont connues.
    pub total: Option<i64>,
    pub rate: Option<f64>,
    pub seconds: Option<f64>,
}

/// En route : ni arrivé, ni annulé.
pub fn flying(entry: &OfflineListEntry) -> bool {
    !matches!(entry.file.status, OfflineStatus::Complete | OfflineStatus::Canceled)
}

/// Le serveur prépare-t-il encore la version allégée de ce titre ?
pub fn preparing(entry: &OfflineListEntry) -> bool {
    let file = &entry.file;
    file.status == OfflineStatus::Downloading
        && file.bytes_done == 0
        && (file.variant == OfflineVariant::Light || file.phase.as_deref() == Some("prepare"))
}

/// Une pause que personne n'a demandée : le réseau.
pub fn cut(entry: &OfflineListEntry) -> bool {
    entry.file.status == OfflineStatus::Paused && !entry.paused_by_user
}

fn no_room(entry: &OfflineListEntry) -> bool {
    entry.file.status == OfflineStatus::Error && entry.file.error_code.as_deref() == Some("disk-full")
}

fn mood(entries: &[&OfflineListEntry]) -> Mood {
    let any = |test: &dyn Fn(&OfflineListEntry) -> bool| entries.iter().any(|entry| test(entry));
    let is = |status: OfflineStatus| move |entry: &OfflineListEntry| entry.file.status == status;
    if any(&|entry| is(OfflineStatus::Downloading)(entry) && !preparing(entry)) {
        Mood::Running
    } else if any(&preparing) {
        Mood::Preparing
    } else if any(&no_room) {
        Mood::NoRoom
    } else if any(&is(OfflineStatus::Queued)) {
        Mood::Waiting
    } else if any(&cut) {
        Mood::Cut
    } else if any(&is(OfflineStatus::Paused)) {
        Mood::Paused
    } else {
        Mood::Failed
    }
}

/// Le titre de la scène : celui d'avant tant qu'il arrive, sinon le premier qui arrive, sinon le premier de la
/// file — l'image ne saute pas d'un titre à l'autre quand deux arrivent ensemble.
fn leader(entries: &[&OfflineListEntry], before: Option<i64>) -> Option<i64> {
    let arriving = |entry: &&&OfflineListEntry| entry.file.status == OfflineStatus::Downloading;
    let first = |mut among: Vec<&&OfflineListEntry>| {
        among.sort_by_key(|entry| (entry.created_at, entry.file.id));
        among.first().map(|entry| entry.file.id)
    };
    let moving: Vec<_> = entries.iter().filter(arriving).collect();
    let pool = if moving.is_empty() {
        entries.iter().collect()
    } else {
        moving
    };
    before
        .filter(|id| pool.iter().any(|entry| entry.file.id == *id))
        .or_else(|| first(pool))
}

/// `pace` : le débit mesuré du lot ; `before` : le titre qui faisait la scène. `None` : rien en route.
pub fn of(
    entries: &[OfflineListEntry],
    lot: Option<&OfflineQueueLotProgress>,
    pace: Option<f64>,
    before: Option<i64>,
) -> Option<Outlook> {
    let moving: Vec<&OfflineListEntry> = entries.iter().filter(|entry| flying(entry)).collect();
    let (leader, lot) = (leader(&moving, before)?, lot?);
    let sized = moving
        .iter()
        .all(|entry| entry.file.expected_size.is_some_and(|size| size > 0));
    let landed = lot.bytes_done as i64;
    // La règle laisse de côté ce qui arrive sans taille annoncée ; il est reçu pourtant.
    let unsized_bytes: i64 = (moving.iter())
        .filter(|entry| entry.file.expected_size.is_none_or(|size| size <= 0))
        .map(|entry| entry.file.bytes_done)
        .sum();
    let received = landed + unsized_bytes;
    let percent = (lot.ratio.unwrap_or(0.0) * 100.0).floor().clamp(0.0, 99.0) as u32;
    let head = if !sized && percent == 0 && received > 0 {
        Head::Received(received)
    } else {
        Head::Percent(percent)
    };
    let mood = mood(&moving);
    let total = sized.then_some(lot.bytes_total as i64);
    let rate = pace.filter(|_| mood == Mood::Running);
    Some(Outlook {
        mood,
        head,
        leader,
        flying: moving.len(),
        done: lot.done as usize,
        count: lot.count as usize,
        received,
        total,
        rate,
        seconds: (rate.zip(total)).map(|(rate, total)| (total - received).max(0) as f64 / rate),
    })
}

/// Ce qui reste à recevoir de tout ce qui est en route, tailles connues seulement.
pub fn to_come(entries: &[OfflineListEntry]) -> i64 {
    (entries.iter().filter(|entry| flying(entry)))
        .filter_map(|entry| Some(entry.file.expected_size? - entry.file.bytes_done))
        .map(|left| left.max(0))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::super::testing::entry;
    use super::*;
    use OfflineStatus::{Complete, Downloading, Error, Paused, Queued};

    fn seen(entries: &[OfflineListEntry], before: Option<i64>) -> Option<Outlook> {
        let (_, lot) = super::super::lot::step(None, entries, &Default::default(), 0);
        of(entries, lot.as_ref(), Some(4.0), before)
    }

    #[test]
    fn nothing_on_the_way_says_nothing() {
        assert_eq!(seen(&[], None), None);
        assert_eq!(seen(&[entry(1, Complete, (9, Some(9)), None)], None), None);
    }

    #[test]
    fn a_size_nobody_knows_gives_no_percentage() {
        let outlook = seen(&[entry(1, Downloading, (512, None), None)], None).expect("en route");
        assert_eq!((outlook.head, outlook.total), (Head::Received(512), None));
        // Rien reçu encore : zéro, ce qui est vrai.
        assert_eq!(
            seen(&[entry(1, Queued, (0, None), None)], None).map(|o| o.head),
            Some(Head::Percent(0))
        );
        // Toutes les tailles : la part, jamais cent avant la fin.
        let last = seen(&[entry(1, Downloading, (9_999, Some(10_000)), None)], None).expect("en route");
        assert_eq!((last.head, last.total), (Head::Percent(99), Some(10_000)));
        assert_eq!((last.seconds, outlook.seconds), (Some(0.25), None));
    }

    #[test]
    fn the_scene_keeps_its_title_while_it_arrives() {
        let both = [
            entry(1, Downloading, (1, Some(9)), None),
            entry(2, Downloading, (1, Some(9)), None),
        ];
        assert_eq!(seen(&both, Some(2)).map(|o| o.leader), Some(2));
        assert_eq!(seen(&both, None).map(|o| o.leader), Some(1));
        // Il est arrivé, ou mis en pause pendant qu'un autre arrive : la place passe.
        let paused = [
            entry(1, Downloading, (1, Some(9)), None),
            entry(2, Paused, (1, Some(9)), None),
        ];
        assert_eq!(seen(&paused, Some(2)).map(|o| o.leader), Some(1));
    }

    #[test]
    fn the_mood_is_the_liveliest_one_and_a_full_disk_is_said() {
        let mut full = entry(3, Error, (1, Some(9)), None);
        full.file.error_code = Some("disk-full".into());
        let mut held = entry(4, Paused, (1, Some(9)), None);
        let mood = |entries: &[OfflineListEntry]| seen(entries, None).map(|o| o.mood);
        assert_eq!(
            mood(&[full.clone(), entry(1, Downloading, (1, Some(9)), None)]),
            Some(Mood::Running)
        );
        assert_eq!(
            mood(&[full.clone(), entry(1, Queued, (0, Some(9)), None)]),
            Some(Mood::NoRoom)
        );
        assert_eq!(mood(std::slice::from_ref(&held)), Some(Mood::Cut));
        held.paused_by_user = true;
        assert_eq!(mood(&[held]), Some(Mood::Paused));
        assert_eq!(mood(&[entry(1, Error, (0, None), None)]), Some(Mood::Failed));
        let mut light = entry(1, Downloading, (0, Some(9)), None);
        light.file.variant = OfflineVariant::Light;
        assert_eq!(mood(&[light]), Some(Mood::Preparing));
    }

    #[test]
    fn what_is_left_counts_only_what_is_on_the_way() {
        let entries = [
            entry(1, Complete, (9, Some(9)), None),
            entry(2, Downloading, (4, Some(9)), None),
            entry(3, Queued, (0, None), None),
        ];
        assert_eq!(to_come(&entries), 5);
    }
}
