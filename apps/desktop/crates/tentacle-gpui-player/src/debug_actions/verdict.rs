//! Le VERDICT de la section « Lecture » du menu de débogage (`playerDebugVerdict.ts` de la
//! référence) et le BADGE posé sur la vidéo : ce que le lecteur affiche VRAIMENT, en clair — le
//! HDR (OUI / NON / INCONNU, d'après le COUPLE source / sortie, puis l'ÉCRAN quand il se lit), la
//! source, la sortie, le décodage, la cadence. PUR : des propriétés de mpv lues (`Props`) vers des
//! lignes ; testé sans mpv.
//!
//! Pourquoi l'écran : sous Wayland (et sous Windows), mpv transmet du PQ dès que le bureau l'accepte
//! — même vers un écran resté en SDR, que le compositeur ramène alors lui-même en SDR. Le couple
//! dit « HDR », l'œil non. Un écran lu en SDR fait donc un NON ; un écran qui ne se lit pas laisse
//! le OUI du couple, dit comme tel (« côté lecteur »).
use std::collections::HashMap;

use tentacle_gpui_kit::debug::{BadgeTone, DebugBadge, DebugSection, ScreenHdr};

use crate::video::diagnose::{HdrAnswer, hdr_answer};

/// Un relevé de propriétés de mpv (nom → texte) ; une propriété absente ou vide n'y est pas.
#[derive(Clone, Debug, Default)]
pub struct Props(HashMap<String, String>);

impl Props {
    pub fn insert(&mut self, name: &str, value: Option<String>) {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            self.0.insert(name.to_owned(), value);
        }
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    pub fn num(&self, name: &str) -> Option<f64> {
        self.get(name)?.parse::<f64>().ok().filter(|value| value.is_finite())
    }

    fn or_unknown(&self, name: &str) -> &str {
        self.get(name).unwrap_or("?")
    }
}

/// Le blanc de référence du SDR (cd/m²) : `sig-peak` de mpv est un multiple de ce blanc.
const SDR_WHITE_NITS: f64 = 203.0;

/// La crête de la SOURCE, en cd/m² (`sig-peak` × 203) ; mpv rend 0 quand le flux ne la dit pas.
fn source_peak(p: &Props) -> Option<f64> {
    p.num("video-params/sig-peak")
        .filter(|peak| *peak > 0.0)
        .map(|peak| peak * SDR_WHITE_NITS)
}

/// La crête de la SORTIE : `max-luma` (cd/m²) quand la sortie la dit, sinon son `sig-peak`.
fn target_peak(p: &Props) -> Option<f64> {
    p.num("video-target-params/max-luma")
        .filter(|nits| *nits > 0.0)
        .or_else(|| p.num("video-target-params/sig-peak").map(|peak| peak * SDR_WHITE_NITS))
}

fn peak_text(nits: Option<f64>) -> String {
    nits.map_or_else(String::new, |nits| format!(", crête {nits:.0} cd/m²"))
}

/// La réponse HDR de ce relevé.
pub fn answer(p: &Props) -> HdrAnswer {
    hdr_answer(p.get("video-params/gamma"), p.get("video-target-params/gamma"))
}

/// La ligne « HDR » : OUI / NON / INCONNU, et pourquoi.
fn hdr_line(p: &Props, screen: ScreenHdr) -> (String, Option<bool>) {
    let source = p.or_unknown("video-params/gamma");
    let target = p.or_unknown("video-target-params/gamma");
    let output = format!(
        "{target} / {}{}",
        p.or_unknown("video-target-params/primaries"),
        peak_text(target_peak(p))
    );
    match answer(p) {
        HdrAnswer::Yes => match screen {
            ScreenHdr::On => (format!("OUI — {output}, écran en HDR"), Some(true)),
            ScreenHdr::Off => (
                format!("NON — {target} transmis, mais l'écran est en SDR : le système le ramène en SDR"),
                Some(false),
            ),
            ScreenHdr::Unknown => (
                format!("OUI côté lecteur — {output} ; l'état HDR de l'écran ne se lit pas ici"),
                None,
            ),
        },
        HdrAnswer::NoSdrContent => (format!("NON — contenu SDR ({source})"), None),
        HdrAnswer::NoToneMapped => (
            format!("NON — contenu {source} ramené en SDR ({target}) : tone-mapping"),
            Some(false),
        ),
        // La sortie ne se dit pas (l'API de rendu de mpv, sous X11), mais l'écran est en SDR : le HDR
        // n'y arrive pas, quoi que mpv rende — un NON sûr, pas une supposition.
        HdrAnswer::UnknownTarget if screen == ScreenHdr::Off => (
            format!("NON — contenu {source} ramené en SDR : l'écran est en SDR"),
            Some(false),
        ),
        HdrAnswer::UnknownTarget => (format!("INCONNU — contenu {source}, la sortie ne se dit pas"), None),
        HdrAnswer::UnknownNoImage => ("INCONNU — pas encore d'image".to_owned(), None),
    }
}

fn source_line(p: &Props) -> String {
    // Décodée par le matériel, l'image est une trame de la carte (`vulkan`, `videotoolbox`) : son
    // vrai format est `hw-pixelformat`.
    let format = p
        .get("video-params/hw-pixelformat")
        .or_else(|| p.get("video-params/pixelformat"))
        .unwrap_or("?");
    format!(
        "{} / {}{} · {format}",
        p.or_unknown("video-params/primaries"),
        p.or_unknown("video-params/gamma"),
        peak_text(source_peak(p)),
    )
}

/// La sortie EFFECTIVE (`video-target-params`, jamais les réglages `target-*`), avec le format de
/// la surface quand mpv le dit.
fn target_line(p: &Props) -> String {
    if p.get("video-target-params/gamma").is_none() {
        return "ne se dit pas (pas encore d'image, ou sortie sans cible)".to_owned();
    }
    let format = p
        .get("video-target-params/pixelformat")
        .map_or_else(String::new, |format| format!(" · surface {format}"));
    format!(
        "{} / {}{}{format}",
        p.or_unknown("video-target-params/primaries"),
        p.or_unknown("video-target-params/gamma"),
        peak_text(target_peak(p)),
    )
}

fn image_line(p: &Props) -> String {
    let size = match (p.num("video-params/w"), p.num("video-params/h")) {
        (Some(w), Some(h)) => format!("{w:.0}×{h:.0} "),
        _ => String::new(),
    };
    let fps = p
        .num("container-fps")
        .map_or_else(String::new, |fps| format!(" · {fps:.3} i/s"));
    // `video-format` : le nom court (`hevc`) ; `video-codec` est une phrase.
    let codec = p.get("video-format").unwrap_or_else(|| p.or_unknown("video-codec"));
    format!("{size}{codec}{fps}")
}

/// Matériel ou logiciel : `hwdec-current` (`no` : le processeur décode).
fn decode_line(p: &Props) -> (String, Option<bool>) {
    match p.get("hwdec-current") {
        None => ("?".to_owned(), None),
        Some("no") => ("LOGICIEL (le processeur décode)".to_owned(), Some(false)),
        Some(decoder) => (format!("matériel — {decoder}"), Some(true)),
    }
}

/// D'où viennent les octets — jamais le chemin lui-même (une adresse de flux porte un jeton).
fn origin_line(p: &Props) -> (String, Option<bool>) {
    let transcoded = p.get("path").is_some_and(|path| path.contains(".m3u8"));
    match (transcoded, p.get("demuxer-via-network")) {
        (true, _) => (
            "réseau — TRANSCODÉ (HLS) : la chaîne HDR est perdue".to_owned(),
            Some(false),
        ),
        (false, Some("yes")) => ("réseau — lecture directe".to_owned(), Some(true)),
        (false, Some(_)) => ("disque — fichier local".to_owned(), Some(true)),
        (false, None) => ("?".to_owned(), None),
    }
}

/// Images perdues (sortie, décodeur) ou en retard : tout doit rester à zéro.
fn cadence_line(p: &Props) -> (String, Option<bool>) {
    let count = |name: &str| p.num(name).unwrap_or(0.0);
    let dropped = count("frame-drop-count") + count("decoder-frame-drop-count");
    let late = count("vo-delayed-frame-count") + count("mistimed-frame-count");
    let rates: Vec<String> = [("rendu", "estimated-vf-fps", 2), ("écran", "display-fps", 0)]
        .into_iter()
        .filter_map(|(label, name, digits)| p.num(name).map(|fps| format!("{label} {fps:.digits$}")))
        .collect();
    let head = if rates.is_empty() {
        String::new()
    } else {
        format!("{} — ", rates.join(" · "))
    };
    (
        format!("{head}{dropped:.0} perdue(s), {late:.0} en retard"),
        Some(dropped == 0.0 && late == 0.0),
    )
}

/// Le périphérique de mpv : l'API, le contexte, et la carte DEMANDÉE (« auto » : la première du pilote).
fn gpu_line(p: &Props) -> String {
    format!(
        "{} · {} · périphérique {}",
        p.or_unknown("gpu-api"),
        p.get("current-gpu-context")
            .or_else(|| p.get("gpu-context"))
            .unwrap_or("?"),
        p.get("vulkan-device").unwrap_or("auto"),
    )
}

/// La section « Lecture » : le verdict d'une lecture en cours.
pub fn playback_section(p: &Props, screen: ScreenHdr) -> DebugSection {
    let (hdr, hdr_state) = hdr_line(p, screen);
    let (decode, decode_state) = decode_line(p);
    let (origin, origin_state) = origin_line(p);
    let (cadence, cadence_state) = cadence_line(p);
    DebugSection::new("Lecture")
        .verdict()
        .line("HDR", hdr, hdr_state)
        .line("Source", source_line(p), None)
        .line("Sortie", target_line(p), None)
        .line("Image", image_line(p), None)
        .line("Décodage", decode, decode_state)
        .line("GPU", gpu_line(p), None)
        .line("Origine", origin, origin_state)
        .line("Cadence", cadence, cadence_state)
}

/// Sans lecture : une ligne qui le dit (rien à juger).
pub fn idle_section() -> DebugSection {
    DebugSection::new("Lecture")
        .verdict()
        .line("Lecture", "aucune lecture en cours", None)
}

/// Le badge de la vidéo, d'après le couple et l'écran (`None` : pas encore d'image — rien à dire).
/// Il dit aussi « SDR » : sans cela, l'absence de badge ne se distinguerait pas d'un badge qui manque.
pub fn badge(source: Option<&str>, target: Option<&str>, screen: ScreenHdr) -> Option<DebugBadge> {
    let (label, tone) = match (hdr_answer(source, target), screen) {
        (HdrAnswer::UnknownNoImage, _) => return None,
        (HdrAnswer::Yes, ScreenHdr::On) => ("HDR", BadgeTone::Good),
        // Le lecteur transmet du HDR, l'écran ne se lit pas : dit, sans le vert de la certitude.
        (HdrAnswer::Yes, ScreenHdr::Unknown) => ("HDR", BadgeTone::Unknown),
        (HdrAnswer::Yes | HdrAnswer::UnknownTarget, ScreenHdr::Off) | (HdrAnswer::NoToneMapped, _) => {
            ("HDR → SDR", BadgeTone::Warn)
        }
        (HdrAnswer::NoSdrContent, _) => ("SDR", BadgeTone::Plain),
        (HdrAnswer::UnknownTarget, _) => ("HDR ?", BadgeTone::Unknown),
    };
    let screen = match screen {
        ScreenHdr::On => ", écran en HDR",
        ScreenHdr::Off => ", écran en SDR",
        ScreenHdr::Unknown => "",
    };
    Some(DebugBadge {
        label: label.to_owned(),
        tone,
        detail: format!(
            "source {} → sortie {}{screen}",
            source.unwrap_or("?"),
            target.unwrap_or("non dite")
        ),
    })
}

#[cfg(test)]
mod tests;
