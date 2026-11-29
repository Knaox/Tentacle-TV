//! Le PRÉCHARGEMENT de l'Apple TV se règle en VOLUME, plus en temps.
//!
//! Portage à l'identique de `player/prefetchVolume.ts` (tv-core). Avant : 30 s
//! d'avance pour AVPlayer sur une source distante, 10 s sur le bouclage de
//! PrismCore. Trente secondes d'un remux 4K pèsent 300 Mo, trente secondes
//! d'un épisode 720p en pèsent 8 : la même durée ne protégeait pas du tout de
//! la même façon. Chaque lecture s'accorde un BUDGET d'octets, converti en
//! secondes par le débit réel de la source — un épisode de 200 Mo face à un
//! budget de 1 Gio se précharge EN ENTIER.
//!
//! Deux budgets, parce que deux mémoires : PrismCore (bouclage local) écrit
//! ses segments sur le DISQUE, c'est là que vit le gros de l'avance ; une
//! source distante n'a que la mémoire d'AVPlayer — budget plus petit.
//!
//! Les valeurs sont un point de départ RAISONNÉ, pas une mesure. Les
//! PLANCHERS gardent l'ancien comportement : un débit inconnu ou une source
//! lourde n'ont jamais moins qu'avant.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::{js_max, js_min, js_positive};

const MIB: f64 = 1024.0 * 1024.0;

/// Planchers en secondes — l'ancien réglage, jamais moins.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrefetchFloorSec {
    pub remote: f64,
    pub loopback: f64,
    pub producer: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PrefetchVolume {
    /// Avance du producteur PrismCore, sur le disque.
    pub disk_bytes: f64,
    /// Ce que le budget disque garde EN PLUS de l'avance : les segments déjà
    /// lus (retour arrière) et la fenêtre que la rétention ne touche jamais.
    /// Le budget de rétention doit dépasser l'avance — sinon la rétention
    /// évince ce que le producteur vient d'écrire et AVPlayer le redemande.
    pub disk_margin_bytes: f64,
    /// Avance d'AVPlayer sur une source DISTANTE, en mémoire.
    pub memory_bytes: f64,
    pub floor_sec: PrefetchFloorSec,
}

pub const PREFETCH_VOLUME: PrefetchVolume = PrefetchVolume {
    disk_bytes: 1024.0 * MIB,
    disk_margin_bytes: 512.0 * MIB,
    memory_bytes: 256.0 * MIB,
    floor_sec: PrefetchFloorSec {
        remote: 30.0,
        loopback: 10.0,
        producer: 30.0,
    },
};

/// `StreamSize` : ce qu'on sait du poids de la source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct PrefetchStreamSize {
    /// Taille du fichier (octets) — `MediaSource.Size`.
    pub size_bytes: Option<f64>,
    /// Durée du titre (s).
    pub duration_sec: Option<f64>,
    /// Débit annoncé (bits/s) — `MediaSource.Bitrate` ou le palier du transcodage.
    pub bitrate_bps: Option<f64>,
}

/// Le débit MOYEN de la source, en octets par seconde. La taille du fichier
/// sur sa durée d'abord — c'est elle qui fait « 200 Mo = tout l'épisode » —,
/// sinon le débit annoncé. `None` : rien de connu.
pub fn stream_byte_rate(size: &PrefetchStreamSize) -> Option<f64> {
    if let (Some(size_bytes), Some(duration_sec)) = (js_positive(size.size_bytes), js_positive(size.duration_sec)) {
        return Some(size_bytes / duration_sec);
    }
    js_positive(size.bitrate_bps).map(|bitrate_bps| bitrate_bps / 8.0)
}

/// Secondes de contenu que `bytes` couvrent, entre le plancher et la durée du titre.
fn seconds_for(bytes: f64, byte_rate: Option<f64>, floor: f64, duration_sec: Option<f64>) -> f64 {
    let Some(byte_rate) = js_positive(byte_rate) else {
        return floor;
    };
    let seconds = bytes / byte_rate;
    // Au-delà de la durée, le titre entier : rien de plus à demander.
    let ceiling = js_positive(duration_sec).map_or(f64::INFINITY, |duration_sec| js_max(floor, duration_sec.ceil()));
    js_min(ceiling, js_max(floor, seconds.floor()))
}

/// L'avance d'AVPlayer (`preferredForwardBufferDuration`). Sur le bouclage,
/// l'ancien plancher tel quel : l'avance de PrismCore est sur le disque.
pub fn av_player_forward_buffer_sec(loopback: bool, byte_rate: Option<f64>, duration_sec: Option<f64>) -> f64 {
    if loopback {
        return PREFETCH_VOLUME.floor_sec.loopback;
    }
    seconds_for(
        PREFETCH_VOLUME.memory_bytes,
        byte_rate,
        PREFETCH_VOLUME.floor_sec.remote,
        duration_sec,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PrismPrefetch {
    /// Avance du producteur sur la dernière requête d'AVPlayer, en secondes de contenu.
    pub producer_lead_sec: f64,
    /// Budget disque des segments de la session (rétention), toujours au-dessus de l'avance.
    pub segment_cache_bytes: f64,
}

/// Ce que la session PrismCore reçoit à son ouverture.
pub fn prism_prefetch(byte_rate: Option<f64>, duration_sec: Option<f64>) -> PrismPrefetch {
    let volume = PREFETCH_VOLUME;
    PrismPrefetch {
        producer_lead_sec: seconds_for(volume.disk_bytes, byte_rate, volume.floor_sec.producer, duration_sec),
        segment_cache_bytes: volume.disk_bytes + volume.disk_margin_bytes,
    }
}

/// Un intervalle préchargé, en secondes de la timeline du lecteur.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LoadedRange {
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BufferedEndInput {
    pub position: f64,
    pub playable: f64,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub ranges: Option<Vec<LoadedRange>>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub duration_sec: Option<f64>,
    /// Un segment : 7 s quand il n'est pas donné.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub slack_sec: Option<f64>,
}

/// `[...ranges].sort((x, y) => x.start - y.start)` : un tri STABLE par début
/// (un tri par insertion : quelques intervalles, et aucune comparaison ne
/// peut le faire échouer, un NaN y vaut « égal »).
fn sorted_by_start(ranges: &[LoadedRange]) -> Vec<LoadedRange> {
    let mut sorted: Vec<LoadedRange> = Vec::with_capacity(ranges.len());
    for range in ranges {
        let after = sorted
            .iter()
            .rposition(|placed| placed.start - range.start <= 0.0 || (placed.start - range.start).is_nan());
        sorted.insert(after.map_or(0, |index| index + 1), *range);
    }
    sorted
}

/// Où s'arrête la barre de préchargement. AVPlayer donne la fin de SA mémoire
/// (`playable`) ; PrismCore, les intervalles déjà écrits sur le disque. La
/// barre suit le plus loin des deux, mais seulement un intervalle qui
/// CONTIENT la position (à `slackSec` près — un segment) : un bloc écrit plus
/// loin, après un saut, n'est pas de l'avance continue.
pub fn buffered_end(input: &BufferedEndInput) -> f64 {
    let slack = input.slack_sec.unwrap_or(7.0);
    let mut end = js_max(input.position, input.playable);
    for range in sorted_by_start(input.ranges.as_deref().unwrap_or(&[])) {
        if range.start <= end + slack && range.end > end {
            end = range.end;
        }
    }
    match js_positive(input.duration_sec) {
        Some(duration_sec) => js_min(end, duration_sec),
        None => end,
    }
}
