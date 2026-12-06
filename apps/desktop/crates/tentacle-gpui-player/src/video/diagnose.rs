//! Le DIAGNOSTIC du lecteur, pour la trace (`TENTACLE_VIDEO_TRACE`) : ce que l'INTERFACE voit
//! de mpv (son retard se lit contre le relevé `snap` du fil de mpv), le verdict HDR et l'état
//! de couleur de la couche. Pur pour ce qui décide : testé sans mpv.

use crate::contract::PlayerState;
use serde_json::{Value, json};

use super::surface::VideoSurface;

/// Le HDR est-il RÉEL ? Le verdict se lit sur le COUPLE source / sortie, jamais sur l'un des
/// deux (CLAUDE.md) : sur un écran laissé en HDR, un contenu SDR sort lui aussi en PQ ; et un
/// contenu HDR ramené en SDR par mpv n'est plus du HDR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdrVerdict {
    /// La source n'est pas du HDR (quelle que soit la sortie).
    Sdr,
    /// Source HDR, sortie HDR : le HDR arrive à l'écran.
    Real,
    /// Source HDR, sortie SDR : mpv l'a ramenée (« tone-mapping »).
    ToneMapped,
    /// Source HDR, sortie pas (encore) dite : jamais un faux « non ».
    Unknown,
}

fn is_hdr(transfer: &str) -> bool {
    matches!(transfer, "pq" | "hlg")
}

/// `source` : `video-params/gamma` ; `target` : `video-target-params/gamma` (`None` : non dite).
pub fn hdr_verdict(source: Option<&str>, target: Option<&str>) -> HdrVerdict {
    match (source.map(is_hdr), target.map(is_hdr)) {
        (Some(true), Some(true)) => HdrVerdict::Real,
        (Some(true), Some(false)) => HdrVerdict::ToneMapped,
        (Some(true), None) => HdrVerdict::Unknown,
        _ => HdrVerdict::Sdr,
    }
}

impl HdrVerdict {
    pub fn code(self) -> &'static str {
        match self {
            Self::Sdr => "sdr",
            Self::Real => "real",
            Self::ToneMapped => "tone-mapped",
            Self::Unknown => "unknown",
        }
    }
}

/// La réponse du menu de débogage à « la lecture est-elle en HDR ? » : OUI, NON ou INCONNU —
/// toujours d'après le COUPLE. Plus fine que `HdrVerdict` (qui range « pas encore d'image » avec le
/// SDR, pour la trace) : ici, ce qu'on ne sait pas se dit INCONNU, jamais « non ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdrAnswer {
    /// Source HDR, sortie HDR.
    Yes,
    /// La source n'est pas du HDR : rien à transmettre.
    NoSdrContent,
    /// Source HDR ramenée en SDR par mpv.
    NoToneMapped,
    /// Source HDR, sortie non dite.
    UnknownTarget,
    /// La source elle-même n'est pas (encore) dite : aucune image.
    UnknownNoImage,
}

/// `source` : `video-params/gamma` ; `target` : `video-target-params/gamma` (`None` : non dite).
pub fn hdr_answer(source: Option<&str>, target: Option<&str>) -> HdrAnswer {
    match (source.map(is_hdr), target.map(is_hdr)) {
        (None, _) => HdrAnswer::UnknownNoImage,
        (Some(false), _) => HdrAnswer::NoSdrContent,
        (Some(true), None) => HdrAnswer::UnknownTarget,
        (Some(true), Some(true)) => HdrAnswer::Yes,
        (Some(true), Some(false)) => HdrAnswer::NoToneMapped,
    }
}

/// La ligne `ui` de la trace : position et pause vues par l'interface, décodage, verdict HDR,
/// état de la couche (espace de couleur, format, EDR) — la preuve qu'une capture ne donne pas.
pub fn ui_line(state: &PlayerState, surface: Option<&dyn VideoSurface>) -> Value {
    let video = state.video.as_ref();
    let source = video.and_then(|v| v.source.transfer.as_deref());
    let target = video
        .and_then(|v| v.target.as_ref())
        .and_then(|t| t.transfer.as_deref());
    let mut line = json!({
        "position": state.position_seconds,
        "paused": state.paused,
        "hardware": video.and_then(|v| v.hardware_decoding),
        "hdr": hdr_verdict(source, target).code(),
        "source": source,
        "target": target,
    });
    if let (Some(surface), Some(fields)) = (surface, line.as_object_mut()) {
        // X11 : ce qui rend l'image peinte par GPUI, ses images rendues et peintes.
        if let Some((label, rendered, painted)) = surface.renderer() {
            fields.insert(
                "renderer".into(),
                json!({ "label": label, "rendered": rendered, "painted": painted }),
            );
        }
        let color = surface.color_state();
        fields.insert(
            "layer".into(),
            json!({
                "colorspace": color.colorspace,
                "format": color.pixel_format,
                "edr": color.wants_edr,
                "metadata": color.has_edr_metadata,
            }),
        );
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hdr_verdict_reads_the_pair_never_one_side() {
        // Un écran laissé en HDR : une source SDR sort en PQ — ce n'est pas du HDR.
        assert_eq!(hdr_verdict(Some("bt.1886"), Some("pq")), HdrVerdict::Sdr);
        assert_eq!(hdr_verdict(Some("bt.1886"), Some("bt.1886")), HdrVerdict::Sdr);
        // Le HDR arrive à l'écran.
        assert_eq!(hdr_verdict(Some("pq"), Some("pq")), HdrVerdict::Real);
        assert_eq!(hdr_verdict(Some("hlg"), Some("pq")), HdrVerdict::Real);
        // mpv a ramené le HDR en SDR.
        assert_eq!(hdr_verdict(Some("pq"), Some("bt.1886")), HdrVerdict::ToneMapped);
        // La sortie ne se dit pas (X11, avant la première image) : inconnu, jamais « non ».
        assert_eq!(hdr_verdict(Some("pq"), None), HdrVerdict::Unknown);
        assert_eq!(hdr_verdict(None, None), HdrVerdict::Sdr);
    }

    #[test]
    fn the_debug_answer_never_says_no_for_what_it_does_not_know() {
        assert_eq!(hdr_answer(Some("pq"), Some("pq")), HdrAnswer::Yes);
        assert_eq!(hdr_answer(Some("hlg"), Some("pq")), HdrAnswer::Yes);
        // Un écran laissé en HDR : une source SDR sort en PQ — NON, quelle que soit la sortie.
        assert_eq!(hdr_answer(Some("bt.1886"), Some("pq")), HdrAnswer::NoSdrContent);
        assert_eq!(hdr_answer(Some("bt.1886"), None), HdrAnswer::NoSdrContent);
        assert_eq!(hdr_answer(Some("pq"), Some("bt.1886")), HdrAnswer::NoToneMapped);
        // La sortie ne se dit pas, ou rien n'est encore décodé : INCONNU.
        assert_eq!(hdr_answer(Some("pq"), None), HdrAnswer::UnknownTarget);
        assert_eq!(hdr_answer(None, None), HdrAnswer::UnknownNoImage);
        assert_eq!(hdr_answer(None, Some("pq")), HdrAnswer::UnknownNoImage);
    }
}
