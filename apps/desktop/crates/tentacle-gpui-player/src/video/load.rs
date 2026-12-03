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

/// Ce que la séance pose pour un flux dont elle connaît le débit TOTAL (bit/s) : sa réserve
/// arrière comptée en secondes (`reserve.rs`). À ranger dans `LoadRequest::engine_options`.
pub fn reserve_options(bitrate_bps: Option<f64>) -> Vec<(String, String)> {
    vec![(BEHIND_OPTION.to_owned(), super::reserve::behind_bytes_for(bitrate_bps))]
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
    // La réserve arrière se repose à CHAQUE ouverture (une option de mpv survit au fichier) : celle
    // que la séance a comptée pour ce flux (`reserve_options`), sinon le plafond.
    if !request.engine_options.iter().any(|(name, _)| name == BEHIND_OPTION) {
        out.push(Step::Set(BEHIND_OPTION.into(), super::reserve::BEHIND_BYTES.into()));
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
    let mut opts = vec![
        format!("start={}", fmt_seconds(request.start_seconds.max(0.0))),
        format!("pause={}", if request.start_paused { "yes" } else { "no" }),
    ];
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
