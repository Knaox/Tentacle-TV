//! LE RAPPORTEUR DE LECTURE, tenu par le cœur : ce qu'un lecteur dit de sa
//! lecture (début, position, saut, arrêt) part vers Jellyfin, réseau compris —
//! en direct avec le jeton du compte, ou par le proxy du serveur Tentacle.
//!
//! Portage de l'orchestration de `usePlaybackReporting`
//! (`hooks/usePlayback.ts`, api-client), de `reportStopped`
//! (`playbackChannelReport.ts`), de la file persistée (`playbackOutbox.ts`) et
//! de son vidage par le réseau (`playbackOutboxFlush.ts`). Les règles pures
//! (corps, bords, file, automate du vidage) sont celles du dossier parent.
//!
//! - `state` : la lecture en cours et ses transitions, sans réseau ;
//! - `send` : les requêtes (`/Sessions/Playing…`, l'encodage à arrêter) ;
//! - `outbox_sync` : la file relue et réécrite dans le stockage de l'app, et
//!   son vidage ;
//! - `run` : les gestes, et le battement.
//!
//! ⚠️ Pas porté ici : le canal de session (les bords et l'arrêt par la socket
//! du serveur Tentacle), les balises de fermeture de page (`sendBeacon`) et
//! la route directe de télémétrie d'une session par le serveur. Les gestes
//! rendent les BORDS : l'hôte qui tient le canal les y porte.

mod outbox_sync;
mod run;
mod send;
mod state;

pub use run::{
    TrackingDescribeOutcome, TrackingSeekOutcome, TrackingStartOutcome, TrackingStopOutcome, describe, kill_transcode,
    position, seek, start, stop,
};
pub use state::{TrackingPlaybackProps, TrackingReporter};

use super::OutboxFlushResult;
use crate::context::CoreContext;

/// Active la file persistée des rapports, ou la coupe. Coupée (le défaut),
/// rien n'est noté et le vidage ne fait rien.
pub fn configure_outbox(context: &CoreContext, enabled: bool) -> bool {
    outbox_sync::configure(context, enabled);
    enabled
}

/// Vide la file persistée : chaque rapport en attente part, s'il n'est pas périmé.
pub async fn flush_outbox(context: &CoreContext) -> OutboxFlushResult {
    outbox_sync::flush(context).await
}
