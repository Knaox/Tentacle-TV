//! Sur la porte : la MUSIQUE gardée d'Octave — garder un lot de titres (et ce
//! qui les retient : un album, une playlist, un titre seul), les lister, les
//! retirer, tenir les collections à jour, et la copie à lire. C'est ce que
//! le mobile appelait en TypeScript (`engineMusicApi.ts`), dans le MÊME
//! moteur que les films.
//!
//! Pour le compte de l'APPAREIL. Pendant un profil (« Qui regarde ? »), rien
//! ne se voit : une lecture rend vide ou `null`, une écriture est refusée
//! (`offline_profile_session`). Avant `engineOpen` : `offline_closed`.
//! Le traitement : `music_handle.rs`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::octave::offline::kept::KeptMusicCollection;
use crate::offline::engine::enqueue::OfflineEnqueueOutcome;
use crate::offline::engine::music::keep::OfflineMusicKeepItem;
use crate::offline::engine::music::library::{OfflineMusicCollectionInput, OfflineMusicTrack};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineMusicIntent {
    /// Met le lot en file, ou le refuse EN BLOC faute de place (`freeBytes` :
    /// mesuré par le client ; `marginBytes` : 2 Gio par défaut). Accepté, la
    /// collection qui le retient est gardée et la file relancée. Une pochette
    /// qu'on ne peut pas garder part seule, le titre reste. Refus :
    /// `empty-batch`, `invalid-item` (un chemin hors du serveur Tentacle…).
    #[serde(rename = "musicEnqueue", rename_all = "camelCase")]
    MusicEnqueue {
        items: Vec<OfflineMusicKeepItem>,
        free_bytes: i64,
        #[serde(default)]
        #[ts(optional = nullable)]
        margin_bytes: Option<i64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        collection: Option<OfflineMusicCollectionInput>,
    },
    /// Ce que CE compte a gardé : les titres (album, disque, piste, titre),
    /// chacun avec le chemin de son média relatif à la racine (`relPath`), et
    /// ce qui les retient (le plus récemment écrit d'abord).
    #[serde(rename = "musicList")]
    MusicList,
    /// Retire ces fichiers pour ce compte (un fichier partagé avec un autre
    /// compte reste à lui), puis la collection. Un transfert en vol est
    /// d'abord annulé et le pilote attendu (`offline_transfer_running`).
    #[serde(rename = "musicRemove", rename_all = "camelCase")]
    MusicRemove {
        file_ids: Vec<i64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        collection_key: Option<String>,
    },
    /// La tenue à jour réécrit des collections et en efface.
    #[serde(rename = "musicSaveCollections")]
    MusicSaveCollections {
        save: Vec<OfflineMusicCollectionInput>,
        remove: Vec<String>,
    },
    /// Le chemin ABSOLU de la copie gardée de ce titre (sous la clé de la
    /// COPIE) par ce compte, revérifiée sur le disque (présente, taille
    /// exacte) ; `null` : le serveur, comme si rien n'était gardé.
    #[serde(rename = "musicSource", rename_all = "camelCase")]
    MusicSource { track_key: String },
}

/// La musique gardée d'un compte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineMusicKept {
    pub tracks: Vec<OfflineMusicTrack>,
    pub collections: Vec<KeptMusicCollection>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineMusicAnswer {
    #[serde(rename = "musicEnqueue")]
    MusicEnqueue(OfflineEnqueueOutcome),
    #[serde(rename = "musicList")]
    MusicList(OfflineMusicKept),
    #[serde(rename = "musicRemove")]
    MusicRemove(()),
    #[serde(rename = "musicSaveCollections")]
    MusicSaveCollections(()),
    #[serde(rename = "musicSource")]
    MusicSource(Option<String>),
}
