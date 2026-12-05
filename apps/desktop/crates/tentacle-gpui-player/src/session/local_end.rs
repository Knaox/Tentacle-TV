//! La FIN d'une lecture locale et son suivi chez Jellyfin (vague 4M, M-12 et M-13) : la lecture
//! d'un titre gardé se décrit comme un flux en lecture directe ; à l'arrêt, la position est rangée
//! d'abord dans la file durable du moteur hors ligne, puis, l'arrêt en direct remis, le moteur
//! SOLDE cette file s'il est passé (le rejouer compterait une lecture de plus) et la vide en ligne
//! (`settleLocalPlayback`) — les titres regardés hors ligne qui attendaient partent avec.

use std::time::{Duration, Instant};

use gpui::App;
use tentacle_client::{OfflineLocalIntent, OfflineLocalSource, TrackingPlaybackProps};

use super::local::tell;
use super::watch::WatchSession;

/// Ce que la fin d'une lecture locale attend au plus l'arrêt en direct avant de solder la file
/// (la sortie de l'app attend 2,5 s ; la position est rangée AVANT cette attente).
const STOP_WAIT: Duration = Duration::from_millis(2_000);
const STOP_POLL: Duration = Duration::from_millis(40);

/// La description d'une lecture locale pour le suivi de Jellyfin : un fichier lu tel quel, en
/// lecture directe, de la version principale du titre (son identifiant), sans séance de lecture
/// négociée (M-12).
pub(super) fn local_tracking(item_id: &str, source: &OfflineLocalSource) -> TrackingPlaybackProps {
    TrackingPlaybackProps {
        item_id: Some(item_id.to_owned()),
        media_source_id: Some(item_id.to_owned()),
        is_direct_play: true,
        is_direct_stream: Some(false),
        play_session_id: None,
        audio_stream_index: source.audio_stream_index.map_or(0.0, |index| index as f64),
        subtitle_stream_index: None,
        edges_only: None,
    }
}

impl WatchSession {
    /// L'arrêt d'une lecture locale (l'arrêt EN DIRECT est déjà remis à la boîte des rapports) : la
    /// dernière progression rangée d'abord (la file durable), la purge cesse de l'épargner, puis,
    /// l'arrêt en direct remis, le moteur solde ou vide la file (`settleLocalPlayback`, M-13).
    pub(super) fn finish_local(&mut self, at: (Option<f64>, Option<f64>), cx: &mut App) {
        let Some(item_id) = self.local_item() else { return };
        let saved = self.local_progress(at);
        let (client, mailbox) = (self.client.clone(), self.mailbox.clone());
        let executor = cx.background_executor().clone();
        super::pending::spawn(cx, async move {
            if let Some(saved) = saved {
                tell(&client, saved).await;
            }
            let clear = OfflineLocalIntent::ClearNowPlaying {
                item_id: item_id.clone(),
            };
            tell(&client, clear).await;
            // Banc dans les conditions de Damien : rien ne part, la file non plus.
            if super::engine::reports_held() {
                return;
            }
            let started = Instant::now();
            while mailbox.borrow().busy && started.elapsed() < STOP_WAIT {
                executor.timer(STOP_POLL).await;
            }
            let (live_started, live_stopped) = {
                let mailbox = mailbox.borrow();
                (mailbox.start_taken, mailbox.last_stop.unwrap_or(false))
            };
            let settle = OfflineLocalIntent::SettleLocalPlayback {
                item_id,
                live_started,
                live_stopped,
            };
            tell(&client, settle).await;
        });
    }
}
