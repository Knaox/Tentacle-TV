//! Ce que l'écran demande au lecteur : ouvrir un flux, choisir une piste,
//! aller à une position. TOUT y est déjà décidé par le moteur (plan de flux,
//! adresse, position de départ, pistes) : le lecteur exécute, il ne choisit rien.

use serde::{Deserialize, Serialize};

/// L'identifiant d'une piste TEL QUE LE MOTEUR DE LECTURE LE DONNE : `aid` /
/// `sid` de mpv, `id` d'une `AudioTrack` ou rang d'une `TextTrack` du
/// navigateur. Opaque pour l'écran ; seul le moteur Tentacle sait le relier à
/// l'index d'un flux de Jellyfin (d'après `PlayerTrack`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlayerTrackId(pub String);

/// Ce que l'adresse sert — décide du chemin de lecture sur le web
/// (hls.js, HLS natif de Safari, fichier progressif).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StreamKind {
    /// Liste de lecture HLS (`master.m3u8`) : transcodage ou remux de Jellyfin.
    #[default]
    Hls,
    /// Le fichier lui-même, lu par plages (lecture directe).
    Progressive,
    /// Un titre GARDÉ sur l'appareil : chemin du fichier (bureau), jamais une adresse réseau.
    Local,
}

/// Les sous-titres demandés.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "camelCase")]
pub enum SubtitleChoice {
    /// Aucun sous-titre affiché.
    #[default]
    Off,
    /// Une piste du CONTENEUR (ou du flux HLS), par son identifiant moteur.
    Embedded(PlayerTrackId),
    /// Un fichier à part, par la clé donnée dans `LoadRequest::external_subtitles`.
    External(String),
}

/// Un sous-titre HORS du conteneur : fichier séparé chez Jellyfin, side-car
/// d'un titre gardé. Il n'est pas dans la liste des pistes du moteur avant son
/// ajout (mpv : `sub-add` ; web : `<track>` ou rendu propre).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalSubtitle {
    /// Clé STABLE donnée par le moteur (l'index du flux chez Jellyfin, en texte).
    pub key: String,
    /// Adresse fabriquée par le moteur (ou chemin local d'un side-car).
    pub url: String,
    /// Format du fichier, au sens de Jellyfin (`vtt`, `srt`, `ass`, `pgssub`…).
    pub codec: String,
    pub language: Option<String>,
    pub label: String,
    pub forced: bool,
}

/// Un en-tête HTTP à joindre aux requêtes du flux (décidé par le moteur ;
/// jamais journalisé).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamHeader {
    pub name: String,
    pub value: String,
}

/// L'ouverture d'un flux.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadRequest {
    /// Adresse FABRIQUÉE par le moteur — jamais composée par un écran.
    pub url: String,
    pub kind: StreamKind,
    /// Position de départ, en secondes DU FLUX (le décalage d'un transcodage
    /// commencé plus loin est l'affaire du moteur, pas du lecteur).
    pub start_seconds: f64,
    /// Ouvrir en pause (Watch Together : la salle repart ensemble).
    pub start_paused: bool,
    /// Piste audio à prendre dès l'ouverture ; `None` : celle du flux.
    pub audio: Option<PlayerTrackId>,
    pub subtitle: SubtitleChoice,
    pub external_subtitles: Vec<ExternalSubtitle>,
    pub headers: Vec<StreamHeader>,
    /// Durée connue d'avance (Jellyfin), en secondes : la barre l'a avant le lecteur.
    pub known_duration_seconds: Option<f64>,
    /// Ce que la session média du système et le titre de la fenêtre montrent.
    pub title: String,
    pub subtitle_line: Option<String>,
    /// Image affichée pendant le chargement (attribut `poster` sur le web).
    pub poster_url: Option<String>,
    /// Options propres au moteur de lecture, décidées par le moteur Tentacle
    /// (mode Lite, tampons) : noms de mpv, jamais renommés. Le web les ignore.
    pub engine_options: Vec<(String, String)>,
}

/// Comment aller à une position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SeekMode {
    /// À l'image près (mpv `absolute+exact` ; web `currentTime`).
    #[default]
    Exact,
    /// À l'image clé la plus proche (défilement rapide ; web `fastSeek` si présent).
    Fast,
}

/// Le mode de l'image dans l'image — les mêmes que le bureau d'aujourd'hui
/// (`pictureInPictureStore.ts` : `"floating" | "docked"`, valeurs qui traversent).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PipMode {
    /// Ancrée dans le coin de l'application (le défaut d'une réduction).
    #[default]
    Docked,
    /// Fenêtre libre, déplaçable, au-dessus des autres.
    Floating,
}

/// L'ouverture (ou le changement) de l'image dans l'image, en points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipRequest {
    pub mode: PipMode,
    pub width: f64,
    pub height: f64,
}
