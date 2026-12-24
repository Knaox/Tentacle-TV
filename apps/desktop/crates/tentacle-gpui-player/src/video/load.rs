//! Une ouverture (`LoadRequest`) traduite en commandes de mpv : en-têtes, options du moteur,
//! `loadfile` avec ses options par fichier (départ, pause, pistes). Pur : testé sans mpv.

use crate::contract::{LoadRequest, SubtitleChoice};

/// Ce que l'écran ne peut PAS poser par `engine_options` : la sortie vidéo est à la surface,
/// le son au réglage de l'appareil (banc muet compris).
const RESERVED: &[&str] = &[
    "vo",
    "wid",
    "gpu-context",
    "gpu-api",
    "moltenvk-surface-size",
    "ao",
    "input-ipc-server",
    "config",
];

/// L'option de mpv de la réserve arrière.
const BEHIND_OPTION: &str = "demuxer-max-back-bytes";

/// Ce que la SÉANCE pose à chaque ouverture, dans `LoadRequest::engine_options` : la réserve
/// arrière du flux, comptée en secondes d'après son débit TOTAL (bit/s ; `reserve.rs`) — débit
/// inconnu : le plafond. À chaque ouverture, parce qu'une option de mpv survit au fichier
/// (« Originale » après un palier retrouve ses 32 Mio). Une ouverture qui ne pose rien garde la
/// réserve de SON cœur : l'aperçu des cartes n'en tient aucune (`preview/options.rs`).
pub fn reserve_options(bitrate_bps: Option<f64>) -> Vec<(String, String)> {
    vec![(BEHIND_OPTION.to_owned(), super::reserve::behind_bytes_for(bitrate_bps))]
}

/// Les options d'une ouverture de la SÉANCE : la réserve (`reserve_options`), et le recul du
/// démuxeur que la règle du moteur donne pour ce flux (`seek_landing::initial_backoff_s` : 12 s sur
/// un HLS, zéro en lecture directe) — posé à CHAQUE ouverture, une option de mpv survit au fichier.
/// Sans lui, un seek exact sur un flux transcodé atterrit à l'image clé voisine, et une salle de
/// Watch Together en pause recale ce lecteur sans fin (vague 4K).
///
/// Et l'AVANCE visée, en secondes, d'après le débit (M-3 : `disk_reserve::ahead_seconds` du moteur —
/// dix minutes, bornées à deux Gio sur le disque). Le lecteur la garde si la réserve passe par le
/// disque, la ramène à trente secondes si elle reste en mémoire (`disk_reserve::settle`).
pub fn open_options(bitrate_bps: Option<f64>, is_hls: bool) -> Vec<(String, String)> {
    use tentacle_core::playback::engines::disk_reserve::ahead_seconds;
    use tentacle_core::playback::engines::seek_landing::{BACKOFF_OPTION, initial_backoff_s};
    let mut options = reserve_options(bitrate_bps);
    options.push((BACKOFF_OPTION.to_owned(), initial_backoff_s(is_hls).to_string()));
    let ahead = ahead_seconds(bitrate_bps).to_string();
    options.extend(super::disk_reserve::AHEAD.map(|name| (name.to_owned(), ahead.clone())));
    options
}

/// Ce qui se charge avant que le film parte, ou reparte après une panne sèche (secondes).
pub const RESERVE_OPTION: &str = "cache-pause-wait";

impl super::Player {
    /// Voir `RESERVE_OPTION`.
    pub(crate) fn set_dry_reserve(&self, seconds: f64) {
        if let Some(core) = &self.inner.core {
            core.set(RESERVE_OPTION, &seconds.to_string());
        }
    }

    /// De combien le démuxeur recule avant un saut exact (`seek_landing`).
    pub(crate) fn set_seek_backoff(&self, seconds: f64) {
        use tentacle_core::playback::engines::seek_landing::BACKOFF_OPTION;
        if let Some(core) = &self.inner.core {
            core.set(BACKOFF_OPTION, &seconds.to_string());
        }
    }
}

/// Une étape : écrire une propriété, ou lancer une commande.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Set(String, String),
    Command(Vec<String>),
}

/// Les étapes d'une ouverture, dans l'ordre (mpv traite les requêtes d'un client dans l'ordre).
pub fn steps(request: &LoadRequest) -> Vec<Step> {
    let mut out = Vec::new();
    // En-têtes HTTP : la liste est remise à zéro, puis un élément par en-tête (`append` ne
    // découpe pas aux virgules, contrairement à une écriture de la liste entière).
    out.push(Step::Command(vec![
        "change-list".into(),
        "http-header-fields".into(),
        "clr".into(),
        String::new(),
    ]));
    for h in &request.headers {
        let line = format!("{}: {}", h.name, h.value);
        out.push(Step::Command(vec![
            "change-list".into(),
            "http-header-fields".into(),
            "append".into(),
            line,
        ]));
    }
    for (name, value) in &request.engine_options {
        if !RESERVED.contains(&name.as_str()) {
            out.push(Step::Set(name.clone(), value.clone()));
        }
    }
    out.push(Step::Command(vec![
        "loadfile".into(),
        request.url.clone(),
        "replace".into(),
        "-1".into(),
        per_file_options(request),
    ]));
    out
}

/// Options PAR FICHIER de `loadfile` (elles ne survivent pas au fichier suivant).
fn per_file_options(request: &LoadRequest) -> String {
    let mut opts = Vec::new();
    // Un départ au début ne se dit pas : `start=0` est un SAUT pour mpv, qui va d'abord lire l'index au bout du
    // fichier, puis revient — deux connexions de plus avant la première image (650 ms à 150 ms du serveur).
    if request.start_seconds > 0.0 {
        opts.push(format!("start={}", fmt_seconds(request.start_seconds)));
    }
    opts.push(format!("pause={}", if request.start_paused { "yes" } else { "no" }));
    if let Some(aid) = &request.audio {
        opts.push(format!("aid={}", sanitize(&aid.0)));
    }
    match &request.subtitle {
        SubtitleChoice::Off => opts.push("sid=no".into()),
        SubtitleChoice::Embedded(id) => opts.push(format!("sid={}", sanitize(&id.0))),
        // Un sous-titre à part n'existe qu'après son `sub-add` (au fichier chargé).
        SubtitleChoice::External(_) => opts.push("sid=no".into()),
    }
    opts.join(",")
}

/// Le `sub-add … select` d'un sous-titre à part, par sa clé. Un fichier n'est chargé qu'au
/// moment où on le CHOISIT : les ajouter tous à l'ouverture, c'était autant de conversions
/// demandées à Jellyfin pour rien, à chaque lecture.
pub fn subtitle_add(request: &LoadRequest, key: &str) -> Option<Step> {
    let file = request.external_subtitles.iter().find(|s| s.key == key)?;
    Some(Step::Command(vec![
        "sub-add".into(),
        file.url.clone(),
        "select".into(),
        file.label.clone(),
        file.language.clone().unwrap_or_default(),
    ]))
}

/// Un identifiant de piste ne porte ni virgule ni `=` (il entre dans la liste des options).
fn sanitize(id: &str) -> String {
    id.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

fn fmt_seconds(s: f64) -> String {
    let text = format!("{s:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}
