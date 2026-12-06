//! Les SECTIONS du lecteur dans le diagnostic (`playerDebugData.ts` de la référence) : le verdict
//! « Lecture », puis les propriétés brutes de mpv (couleur, lecture) et l'état de la surface
//! vidéo — celle de CE système seulement (couche Metal et EDR sur macOS, sous-surface `wlhostvk`
//! sous Linux, cible DirectComposition sous Windows : la règle du kit décide).
//!
//! Deux familles à ne PAS confondre : `video-params/*` décrit la SOURCE, `video-target-params/*`
//! ce qui part vers l'écran ; les `target-*` nus ne sont que des RÉGLAGES (« auto » d'ordinaire).
//! Lues en synchrone, une fois par seconde, panneau OUVERT seulement.
use gpui::App;
use tentacle_gpui_kit::debug::{DebugContext, DebugSection, Need};

use super::verdict::{self, Props};
use crate::video::Player;

const COLOR: &[&str] = &[
    "video-params/primaries",
    "video-params/gamma",
    "video-params/sig-peak",
    "video-params/pixelformat",
    "video-params/hw-pixelformat",
    "video-params/colormatrix",
    "video-params/colorlevels",
    "video-target-params/primaries",
    "video-target-params/gamma",
    "video-target-params/sig-peak",
    "video-target-params/max-luma",
    "video-target-params/min-luma",
    "video-target-params/pixelformat",
    "target-colorspace-hint",
    "target-prim",
    "target-trc",
    "target-peak",
    "tone-mapping",
];

const PLAYBACK: &[&str] = &[
    "current-vo",
    "gpu-api",
    "current-gpu-context",
    "vulkan-device",
    "hwdec",
    "hwdec-current",
    "hwdec-interop",
    "video-format",
    "audio-codec",
    "video-params/w",
    "video-params/h",
    "container-fps",
    "estimated-vf-fps",
    "display-fps",
    "frame-drop-count",
    "decoder-frame-drop-count",
    "vo-delayed-frame-count",
    "mistimed-frame-count",
    "demuxer-cache-duration",
    "demuxer-via-network",
    "cache-speed",
    "paused-for-cache",
    "time-pos",
    "duration",
    "pause",
    "volume",
    "mute",
    "aid",
    "sid",
];

/// Lues pour le verdict seulement, jamais affichées telles quelles (`path` porte un jeton).
const VERDICT_ONLY: &[&str] = &["path", "gpu-context", "video-codec"];

/// Ce qu'on attend d'une propriété, quand il y a une attente (vert / rouge) ; sinon neutre.
fn expected(name: &str, value: &str) -> Option<bool> {
    match name {
        "current-vo" => Some(matches!(value, "gpu-next" | "libmpv")),
        "hwdec-current" => Some(value != "no"),
        "frame-drop-count" | "decoder-frame-drop-count" | "vo-delayed-frame-count" | "mistimed-frame-count" => {
            Some(value == "0")
        }
        "paused-for-cache" => Some(value == "no"),
        _ => None,
    }
}

fn read(player: &Player) -> Props {
    let mut props = Props::default();
    for name in COLOR.iter().chain(PLAYBACK).chain(VERDICT_ONLY) {
        props.insert(name, player.mpv_property(name));
    }
    props
}

/// PUR : une section de propriétés brutes (« — » pour ce que mpv ne dit pas).
pub fn raw_section(title: &str, names: &[&str], props: &Props) -> DebugSection {
    names.iter().fold(DebugSection::new(title), |section, name| {
        let value = props.get(name);
        section.line(
            name,
            value.unwrap_or("—"),
            value.and_then(|value| expected(name, value)),
        )
    })
}

/// Ce que la surface vidéo dit d'elle-même (`Player::diagnostics`), tel que la section le lit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurfaceFacts {
    /// Le cadre de la surface (x, y, largeur, hauteur) en points, s'il est posé.
    pub frame: Option<[f64; 4]>,
    /// La taille de la chaîne de mpv, en pixels.
    pub pixels: Option<(u64, u64)>,
    /// macOS : l'espace de couleur et le format de la couche, sa demande de plage étendue.
    pub layer_colorspace: String,
    pub layer_format: String,
    pub wants_edr: bool,
    /// macOS : la marge EDR de l'écran (maintenant, potentiel).
    pub edr: Option<(f64, f64)>,
    pub pip_possible: bool,
    /// X11 : ce qui rend l'image peinte par GPUI (« OpenGL · … », « logiciel »), et ses images
    /// rendues puis peintes.
    pub renderer: String,
    pub frames: Option<(u64, u64)>,
}

impl SurfaceFacts {
    fn of(player: &Player) -> Self {
        let line = player.diagnostics();
        let number = |value: &serde_json::Value| value.as_f64();
        let layer = &line["layer"];
        Self {
            frame: line["frame"].as_array().and_then(|frame| {
                let values: Vec<f64> = frame.iter().filter_map(number).collect();
                <[f64; 4]>::try_from(values).ok()
            }),
            pixels: line["pixels"]
                .as_array()
                .and_then(|size| Some((size.first()?.as_u64()?, size.get(1)?.as_u64()?))),
            layer_colorspace: layer["colorspace"].as_str().unwrap_or_default().to_owned(),
            layer_format: layer["format"].as_str().unwrap_or_default().to_owned(),
            wants_edr: layer["edr"].as_bool() == Some(true),
            edr: line["edr"]
                .as_array()
                .and_then(|edr| Some((edr.first()?.as_f64()?, edr.get(1)?.as_f64()?))),
            pip_possible: player.supports_pip(),
            renderer: line["renderer"]["label"].as_str().unwrap_or_default().to_owned(),
            frames: line["renderer"]["rendered"]
                .as_u64()
                .zip(line["renderer"]["painted"].as_u64()),
        }
    }
}

fn or_dash(text: &str) -> &str {
    if text.is_empty() { "—" } else { text }
}

/// PUR : la section « Surface vidéo », composée pour CE système (la règle du kit).
pub fn surface_section(ctx: &DebugContext, facts: &SurfaceFacts) -> DebugSection {
    let frame = facts.frame.map_or_else(
        || "pas posée".to_owned(),
        |[x, y, w, h]| format!("{w:.0}×{h:.0} pt en ({x:.0}, {y:.0})"),
    );
    let pixels = facts
        .pixels
        .map_or_else(|| "—".to_owned(), |(w, h)| format!("{w}×{h} px"));
    let edr = facts.edr.map_or_else(
        || "—".to_owned(),
        |(now, potential)| format!("{now:.2} maintenant, {potential:.2} au plus"),
    );
    let pip = if facts.pip_possible {
        "possible"
    } else {
        "impossible ici"
    };
    DebugSection::new("Surface vidéo")
        .line_if(
            ctx.has(Need::MetalLayer),
            "montage",
            "couche Metal sous la vue (MoltenVK)",
            None,
        )
        .line_if(
            ctx.has(Need::WaylandVideo),
            "montage",
            "sous-surface Wayland (wlhostvk)",
            None,
        )
        .line_if(
            ctx.has(Need::DirectComposition),
            "montage",
            "cible DirectComposition sous la fenêtre",
            None,
        )
        .line_if(
            ctx.has(Need::PaintedVideo),
            "montage",
            "image de mpv peinte par GPUI (API de rendu) · SDR",
            None,
        )
        .line_if(
            !facts.renderer.is_empty(),
            "rendu",
            or_dash(&facts.renderer),
            Some(!facts.renderer.starts_with("logiciel")),
        )
        .line_if(
            facts.frames.is_some(),
            "images rendues / peintes",
            facts
                .frames
                .map_or_else(String::new, |(rendered, painted)| format!("{rendered} / {painted}")),
            None,
        )
        .line("cadre", frame, None)
        .line("chaîne de mpv", pixels, None)
        .line_if(
            ctx.has(Need::MetalLayer),
            "espace de la couche",
            or_dash(&facts.layer_colorspace),
            None,
        )
        .line_if(
            ctx.has(Need::MetalLayer),
            "format de la couche",
            or_dash(&facts.layer_format),
            None,
        )
        .line_if(
            ctx.has(Need::MetalLayer),
            "plage étendue (EDR)",
            if facts.wants_edr { "demandée" } else { "non demandée" },
            None,
        )
        .line_if(ctx.has(Need::MetalLayer), "marge EDR de l'écran", edr, None)
        .line_if(
            ctx.has(Need::LayerShell),
            "PiP (layer-shell)",
            pip,
            Some(facts.pip_possible),
        )
        .line_if(
            !ctx.has(Need::LayerShell) && ctx.has(Need::Video),
            "PiP",
            pip,
            Some(facts.pip_possible),
        )
}

/// Les sections du lecteur : le verdict toujours (il dit « aucune lecture » sans lecteur), le
/// reste pendant une lecture seulement.
pub fn all(cx: &App) -> Vec<DebugSection> {
    let Some(player) = super::subject(cx) else {
        return vec![verdict::idle_section()];
    };
    let ctx = tentacle_gpui_kit::debug::context(cx);
    let player = player.read(cx);
    let props = read(player);
    vec![
        verdict::playback_section(&props, super::screen_hdr(&ctx, player, cx)),
        raw_section("mpv — couleur", COLOR, &props),
        raw_section("mpv — lecture", PLAYBACK, &props),
        surface_section(&ctx, &SurfaceFacts::of(player)),
    ]
}

#[cfg(test)]
mod tests;
