//! La file PERSISTÉE des rapports de lecture : ce qui doit atteindre Jellyfin
//! même si l'app meurt, se suspend, ou si le serveur ne répond pas.
//!
//! Portage à l'identique de `hooks/playbackOutbox.ts` (api-client). Sans elle,
//! un arrêt raté était perdu — et l'app tuée en pleine lecture ne laissait que
//! ce que le backend devinait (sa position extrapolée, mesurée ~5 s trop
//! loin). Deux sortes d'entrées, une par titre :
//! - `live` : la position d'une lecture EN COURS, notée au fil de l'eau
//!   (toutes les `LIVE_NOTE_MS`, et à chaque bord). L'app morte, elle devient
//!   l'arrêt de cette lecture ;
//! - `stop` : l'arrêt d'une lecture finie, noté AVANT l'envoi, retiré quand le
//!   serveur l'a pris.
//!
//! Ce que le TypeScript tenait en variables de module (le titre en cours, la
//! dernière note) et dans le stockage injecté vit ici dans une `struct` que
//! l'appelant possède : il la relit du stockage (`read`), y note, puis écrit
//! ce que rend `stored` — la MÊME forme JSON, sous la même clé. La session
//! (`owner`) et l'heure sont des paramètres. Le vidage : `outbox_flush`.
//!
//! ⚠️ Une limite : un stockage étranger (un tableau, une entrée mal formée)
//! est ignoré à la lecture, là où le TypeScript le recopiait tel quel jusqu'au
//! vidage suivant, qui le jetait.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::js_json;
use super::reports::TrackingPlaybackState;
use crate::playback::trickplay::JsObject;

/// Clé de stockage — un nom traversé par une chaîne : ne jamais la renommer.
pub const OUTBOX_KEY: &str = "tentacle_playback_outbox";
/// Une position en cours n'est notée qu'à ce rythme (hors bords).
pub const LIVE_NOTE_MS: f64 = 2_000.0;
/// Au-delà, un rapport ne dit plus rien d'utile : il est abandonné.
pub const OUTBOX_MAX_AGE_MS: f64 = 7.0 * 24.0 * 3_600_000.0;
pub const OUTBOX_MAX_ATTEMPTS: f64 = 20.0;

/// À qui appartient un rapport : le compte et l'appareil qui l'ont écrit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OutboxOwner {
    pub user_id: String,
    pub device_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OutboxKind {
    Live,
    Stop,
}

/// Une entrée de la file. ⚠️ Ces noms sont ceux du stockage de l'appareil.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OutboxEntry {
    pub state: TrackingPlaybackState,
    pub owner: OutboxOwner,
    pub kind: OutboxKind,
    /// Écriture de l'entrée, horloge de l'appareil (ms).
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub recorded_at: f64,
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub attempts: f64,
}

/// La file : ses entrées par titre, et la lecture en cours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaybackOutbox {
    entries: JsObject<OutboxEntry>,
    /// Le titre en cours de lecture : le vidage n'y touche pas.
    live_item_id: Option<String>,
    last_live_note_at: f64,
}

impl PlaybackOutbox {
    /// Une file neuve (`configurePlaybackOutbox`) : aucune lecture en cours.
    /// Les entrées en attente se relisent du stockage par `read`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Relit les entrées du stockage — `raw` : ce que rend `getItem(OUTBOX_KEY)`.
    /// Un contenu illisible vaut une file vide ; la lecture en cours est gardée.
    pub fn read(&mut self, raw: Option<&str>) {
        let parsed = raw
            .filter(|raw| !raw.is_empty())
            .and_then(|raw| serde_json::from_str::<JsObject<Value>>(raw).ok())
            .unwrap_or_default();
        self.entries = parsed
            .entries()
            .into_iter()
            .filter_map(|(item_id, entry)| {
                let entry = OutboxEntry::deserialize(entry).ok()?;
                Some((item_id.to_owned(), entry))
            })
            .collect();
    }

    /// Ce que le stockage doit porter : `None` — retirer la clé (file vide) ;
    /// sinon le JSON à y écrire, tel que `JSON.stringify` l'écrivait.
    pub fn stored(&self) -> Option<String> {
        if self.entries.is_empty() {
            return None;
        }
        serde_json::to_string(&self.entries).ok()
    }

    /// Les entrées en attente, par titre (`readPlaybackOutbox`).
    pub fn entries(&self) -> &JsObject<OutboxEntry> {
        &self.entries
    }

    /// Le titre en cours de lecture.
    pub fn live_item_id(&self) -> Option<&str> {
        self.live_item_id.as_deref()
    }

    /// Une note de position est-elle DUE pour ce titre ? À un bord ou pour un
    /// autre titre, tout de suite ; sinon au plus toutes les `LIVE_NOTE_MS`.
    /// L'appelant y lit s'il vaut la peine de relire le stockage.
    pub fn live_note_due(&self, item_id: &str, edge: bool, now_ms: f64) -> bool {
        let same_item = self.live_item_id.as_deref() == Some(item_id);
        // `now - last < LIVE_NOTE_MS` : ce qu'un NaN ne dit jamais.
        let recent = (now_ms - self.last_live_note_at).partial_cmp(&LIVE_NOTE_MS) == Some(Ordering::Less);
        edge || !same_item || !recent
    }

    /// Note la position d'une lecture EN COURS. `edge` : pause, reprise ou
    /// saut — noté tout de suite ; sinon au plus toutes les `LIVE_NOTE_MS`. La
    /// note remplace ce qui attendait pour le titre : une nouvelle lecture
    /// dépasse l'arrêt d'une précédente. Rend vrai si la file a changé.
    /// `owner` : la session courante, `None` sans session (rien n'est noté).
    pub fn note_live(
        &mut self,
        state: TrackingPlaybackState,
        owner: Option<&OutboxOwner>,
        edge: bool,
        now_ms: f64,
    ) -> bool {
        let Some(owner) = owner else {
            return false;
        };
        if !self.live_note_due(&state.item_id, edge, now_ms) {
            return false;
        }
        self.live_item_id = Some(state.item_id.clone());
        self.last_live_note_at = now_ms;
        self.put(state, owner, OutboxKind::Live, now_ms);
        true
    }

    /// L'arrêt d'une lecture, noté AVANT l'envoi. Rend sa marque (0 sans session).
    pub fn note_stop(&mut self, state: TrackingPlaybackState, owner: Option<&OutboxOwner>, now_ms: f64) -> f64 {
        let Some(owner) = owner else {
            return 0.0;
        };
        if self.live_item_id.as_deref() == Some(state.item_id.as_str()) {
            self.live_item_id = None;
        }
        self.put(state, owner, OutboxKind::Stop, now_ms);
        now_ms
    }

    fn put(&mut self, state: TrackingPlaybackState, owner: &OutboxOwner, kind: OutboxKind, now_ms: f64) {
        let item_id = state.item_id.clone();
        let entry = OutboxEntry {
            state,
            owner: owner.clone(),
            kind,
            recorded_at: now_ms,
            attempts: 0.0,
        };
        self.entries.set(item_id, entry);
    }

    /// Le serveur a pris l'entrée notée à `recorded_at` : elle sort — une plus
    /// récente reste. Rend vrai si la file a changé.
    pub fn settle(&mut self, item_id: &str, recorded_at: f64) -> bool {
        // Elle reste si `entry.recordedAt > recordedAt` — ce qu'un NaN ne dit jamais.
        let newer = |entry: &OutboxEntry| entry.recorded_at.partial_cmp(&recorded_at) == Some(Ordering::Greater);
        match self.entries.get(item_id) {
            Some(entry) if !newer(entry) => {
                self.entries.remove(item_id);
                true
            }
            _ => false,
        }
    }

    /// Un envoi refusé : une tentative de plus pour CETTE entrée.
    pub fn count_attempt(&mut self, item_id: &str, recorded_at: f64) -> bool {
        match self.entries.get(item_id) {
            Some(entry) if entry.recorded_at == recorded_at => {
                let counted = OutboxEntry {
                    attempts: entry.attempts + 1.0,
                    ..entry.clone()
                };
                self.entries.set(item_id, counted);
                true
            }
            _ => false,
        }
    }
}

/// Deux propriétaires qui sont le même compte sur le même appareil.
pub(super) fn same_owner(entry: &OutboxOwner, session: &OutboxOwner) -> bool {
    entry.user_id == session.user_id && entry.device_id == session.device_id
}
