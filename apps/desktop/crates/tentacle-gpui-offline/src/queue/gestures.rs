//! LES GESTES sur la file : un titre, une série, ou tout. Le moteur les fait ; ici, l'ordre où on les lui demande.
use gpui::Context;
use tentacle_client::{OfflineListEntry, OfflineStatus};
use tentacle_gpui_kit::engine;

use super::Queue;
use crate::ask::{self, Gesture};

/// Ce qu'une pause arrête. Ce qui attend D'ABORD : arrêter un transfert libère sa place, et le suivant de la file
/// la prendrait aussitôt. PUR.
pub fn to_pause(entries: &[OfflineListEntry]) -> Vec<i64> {
    let of = |status: OfflineStatus| {
        (entries.iter())
            .filter(move |entry| entry.file.status == status)
            .map(|entry| entry.file.id)
    };
    of(OfflineStatus::Queued)
        .chain(of(OfflineStatus::Downloading))
        .collect()
}

/// Ce qu'une reprise relance, dans l'ordre de la file : les pauses et les échecs. PUR.
pub fn to_resume(entries: &[OfflineListEntry]) -> Vec<i64> {
    let mut stopped: Vec<&OfflineListEntry> = (entries.iter())
        .filter(|entry| matches!(entry.file.status, OfflineStatus::Paused | OfflineStatus::Error))
        .collect();
    stopped.sort_by_key(|entry| (entry.created_at, entry.file.id));
    stopped.into_iter().map(|entry| entry.file.id).collect()
}

impl Queue {
    pub fn pause(&mut self, files: Vec<i64>, cx: &mut Context<Self>) {
        self.each(files, Gesture::Pause, cx);
    }

    pub fn resume(&mut self, files: Vec<i64>, cx: &mut Context<Self>) {
        self.each(files, Gesture::Resume, cx);
    }

    pub fn remove(&mut self, files: Vec<i64>, cx: &mut Context<Self>) {
        self.each(files, Gesture::Remove, cx);
    }

    fn each(&mut self, files: Vec<i64>, gesture: Gesture, cx: &mut Context<Self>) {
        if files.is_empty() {
            return;
        }
        let client = engine::client(cx);
        self.busy = files.len() > 1;
        cx.spawn(async move |queue, cx| {
            for file_id in files {
                ask::gesture(client.clone(), file_id, gesture).await;
            }
            queue
                .update(cx, |queue, cx| {
                    queue.busy = false;
                    queue.reload(cx);
                    cx.emit(super::QueueNews::List);
                })
                .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::entry;
    use super::*;
    use tentacle_client::OfflineStatus::{Complete, Downloading, Error, Paused, Queued};

    #[test]
    fn a_pause_takes_the_waiting_ones_first() {
        let entries = [
            entry(1, Downloading, (1, None), None),
            entry(2, Queued, (0, None), None),
            entry(3, Complete, (9, None), None),
            entry(4, Paused, (1, None), None),
            entry(5, Error, (1, None), None),
        ];
        assert_eq!(to_pause(&entries), [2, 1]);
        assert_eq!(to_resume(&entries), [4, 5]);
    }
}
