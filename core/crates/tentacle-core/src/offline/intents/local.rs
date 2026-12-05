//! Sur la porte : LIRE un titre gardé — ce qu'il faut pour l'ouvrir, sa
//! position et « vu » écrits pendant la lecture, repartir du début, et la
//! purge des titres vus (« supprimer après visionnage »).
//!
//! Tout se fait pour le compte de l'APPAREIL. Pendant un profil (« Qui
//! regarde ? »), rien ne se voit : une lecture rend `null`, une écriture est
//! refusée (`offline_profile_session`). Avant `engineOpen` : `offline_closed`.
//! Le traitement : `local_handle.rs`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::engine::local_playback::OfflineLocalSource;
use crate::offline::runtime::resync::OfflineSyncResult;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineLocalIntent {
    /// Le meilleur fichier LISIBLE de ce titre (l'Original d'abord), revérifié
    /// sur le disque : chemin, side-cars de sous-titres, position de reprise,
    /// de quoi présenter le lecteur sans serveur. `null` : pas gardé, caché à
    /// ce compte par le serveur, ou fichier disparu ou tronqué — il passe
    /// alors en défaut (`missing`, `integrity`).
    #[serde(rename = "localSource", rename_all = "camelCase")]
    LocalSource { item_id: String },
    /// La progression d'une lecture locale (toutes les 10 s, et à l'arrêt) :
    /// position en ticks de Jellyfin et « vu ». `queueForSync` : l'évènement
    /// rejoint la file de resynchronisation. « Vu » ne redescend jamais par
    /// cette voie, et arme « supprimer après visionnage ».
    #[serde(rename = "savePlaybackState", rename_all = "camelCase")]
    SavePlaybackState {
        item_id: String,
        position_ticks: i64,
        played: bool,
        queue_for_sync: bool,
    },
    /// Recommence un titre DÉJÀ VU : progression à zéro, échéance de
    /// suppression levée. Local seulement : rien ne rejoint la file.
    #[serde(rename = "restartPlayback", rename_all = "camelCase")]
    RestartPlayback { item_id: String },
    /// Le rond « vu » des fiches locales, pour un titre ou toute une série :
    /// vu = une lecture complète (en file pour le serveur, suppression armée) ;
    /// non vu = repartir de zéro ; l'un comme l'autre rejoignent la file (le serveur les apprend au retour).
    #[serde(rename = "setLocalWatched", rename_all = "camelCase")]
    SetLocalWatched { item_ids: Vec<String>, played: bool },
    /// La FIN d'une lecture locale, une fois ses rapports en direct remis (vague 4M, M-12 et M-13) :
    /// si Jellyfin a pris son début (`liveStarted`) ET son arrêt (`liveStopped`), les rapports de ce
    /// titre en file sont SOLDÉS (il sait tout ; les rejouer compterait une lecture de plus). Puis,
    /// en ligne, la file repart vers le serveur (`syncPlaybackState { pending }`) : les autres titres
    /// qui attendaient, et celui-ci s'il n'est pas soldé. Hors ligne : rien ne part, la file attend le
    /// retour du réseau. Pendant un profil : rien.
    #[serde(rename = "settleLocalPlayback", rename_all = "camelCase")]
    SettleLocalPlayback {
        item_id: String,
        live_started: bool,
        live_stopped: bool,
    },
    /// Le lecteur local s'ouvre sur ce titre : la purge l'épargne tant qu'il joue.
    #[serde(rename = "setNowPlaying", rename_all = "camelCase")]
    SetNowPlaying { item_id: String },
    /// Le lecteur local se referme ; ne libère que si c'est encore ce titre.
    #[serde(rename = "clearNowPlaying", rename_all = "camelCase")]
    ClearNowPlaying { item_id: String },
    /// Purge ce qui est dû, maintenant, tous comptes confondus (le cœur le
    /// fait aussi seul, à l'ouverture et à l'heure de chaque échéance).
    /// `exemptItemId` : le titre qu'on VIENT de finir — purgé malgré sa
    /// lecture toute fraîche. Rend le nombre de titres retirés.
    #[serde(rename = "purgeDue", rename_all = "camelCase")]
    PurgeDue {
        #[serde(default)]
        #[ts(optional = nullable)]
        exempt_item_id: Option<String>,
    },
}

/// Ce que la fin d'une lecture locale a fait de la file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineLocalSettled {
    /// Les rapports de ce titre en file ont été soldés par ses rapports en direct.
    pub settled: bool,
    /// Le tour de la file qui a suivi (rien hors ligne).
    pub sync: OfflineSyncResult,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineLocalAnswer {
    #[serde(rename = "localSource")]
    LocalSource(Option<Box<OfflineLocalSource>>),
    #[serde(rename = "savePlaybackState")]
    SavePlaybackState(()),
    #[serde(rename = "restartPlayback")]
    RestartPlayback(()),
    #[serde(rename = "setLocalWatched")]
    SetLocalWatched(()),
    #[serde(rename = "settleLocalPlayback")]
    SettleLocalPlayback(OfflineLocalSettled),
    #[serde(rename = "setNowPlaying")]
    SetNowPlaying(()),
    #[serde(rename = "clearNowPlaying")]
    ClearNowPlaying(()),
    #[serde(rename = "purgeDue")]
    PurgeDue(i64),
}
