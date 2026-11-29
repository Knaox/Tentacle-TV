//! Ré-émission d'un WebVTT propre, pour le lecteur web.
//!
//! Portage à l'identique de `sanitizeVtt` (`subtitles/sanitize.ts`, shared).
//! Jellyfin convertit les pistes SRT / ASS en WebVTT côté serveur mais laisse
//! fuiter le balisage source dans le texte des répliques — d'où le « {\an8} »
//! affiché tel quel devant le sous-titre. La TV et le mobile n'ont jamais eu
//! le défaut : ils passent par `parse_vtt_cues` et dessinent eux-mêmes. Le web
//! donne le fichier à un élément `<track>` et laisse le navigateur rendre —
//! donc le balisage avec.
//!
//! Plutôt qu'un moteur de rendu de sous-titres pour le web, on nettoie le
//! fichier AVANT de le donner au `<track>` : le rendu natif du navigateur est
//! gardé (style de l'utilisateur, sous-titres en image dans l'image,
//! incrustation du système).
//!
//! Gardés : gras, italique, souligné (WebVTT les rend nativement) et l'ancrage
//! vertical, traduit en réglage `line:`. Le reste (`\pos`, `\c&H…&`, `\fad`,
//! karaoké, `\move`…) est retiré.

use super::tags::{SubtitleAnchor, SubtitleSegment};
use super::vtt::parse_vtt_cues;
use crate::playback::js_number::{js_number_string, js_round};
use crate::playback::segments::js_max;

/// `String(n).padStart(width, "0")`.
fn padded(value: f64, width: usize) -> String {
    format!("{:0>width$}", js_number_string(value))
}

/// `HH:MM:SS.mmm` — le seul format que WebVTT accepte au-delà d'une heure.
fn format_timestamp(seconds: f64) -> String {
    // Tout arrondi en millisecondes d'abord : composer h / m / s puis arrondir
    // les millisecondes à part peut donner « .1000 », qui invalide la réplique.
    let total_ms = js_max(0.0, js_round(seconds * 1000.0));
    let ms = total_ms % 1000.0;
    let total_s = (total_ms - ms) / 1000.0;
    let s = total_s % 60.0;
    let total_m = (total_s - s) / 60.0;
    let m = total_m % 60.0;
    let h = (total_m - m) / 60.0;
    format!("{}:{}:{}.{}", padded(h, 2), padded(m, 2), padded(s, 2), padded(ms, 3))
}

/// Le texte redevient du texte : sans cela, un « < » du dialogue serait relu
/// comme une balise par le navigateur. `&` en PREMIER.
fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn render_segment(segment: &SubtitleSegment) -> String {
    let mut rendered = escape_text(&segment.text);
    if segment.underline == Some(true) {
        rendered = format!("<u>{rendered}</u>");
    }
    if segment.italic == Some(true) {
        rendered = format!("<i>{rendered}</i>");
    }
    if segment.bold == Some(true) {
        rendered = format!("<b>{rendered}</b>");
    }
    rendered
}

/// L'ancrage en réglage de réplique WebVTT. `line` est un pourcentage de la
/// hauteur depuis le haut du cadre : 10 % laisse la marge que libass donne à
/// un `\an8`, 50 % centre. Le bas est le défaut du navigateur : ne rien écrire
/// vaut mieux que le figer (sa position tient déjà compte des barres de
/// contrôle et de l'incrustation du système).
fn anchor_setting(anchor: SubtitleAnchor) -> &'static str {
    match anchor {
        SubtitleAnchor::Top => " line:10%",
        SubtitleAnchor::Middle => " line:50%",
        SubtitleAnchor::Bottom => "",
    }
}

/// Nettoie un fichier WebVTT entier. `None` quand rien n'a pu être lu —
/// fichier vide, HTML d'erreur servi à sa place, format inattendu : l'appelant
/// garde alors l'adresse d'origine (un sous-titre au balisage visible vaut
/// mieux que pas de sous-titre).
pub fn sanitize_vtt(vtt: &str) -> Option<String> {
    let cues = parse_vtt_cues(vtt);
    if cues.is_empty() {
        return None;
    }
    let blocks: Vec<String> = cues
        .iter()
        .map(|cue| {
            let text: Vec<String> = cue
                .lines
                .iter()
                .map(|line| line.iter().map(render_segment).collect::<String>())
                .collect();
            format!(
                "{} --> {}{}\n{}",
                format_timestamp(cue.start),
                format_timestamp(cue.end),
                anchor_setting(cue.anchor),
                text.join("\n")
            )
        })
        .collect();
    Some(format!("WEBVTT\n\n{}\n", blocks.join("\n\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_millisecond_never_reads_1000_and_the_carry_reaches_the_hours() {
        assert_eq!(format_timestamp(2.9996), "00:00:03.000");
        assert_eq!(format_timestamp(3599.9999), "01:00:00.000");
        assert_eq!(format_timestamp(3723.456), "01:02:03.456");
        assert_eq!(format_timestamp(0.0), "00:00:00.000");
        // Un instant négatif vaut zéro ; au-delà de 99 h, les heures s'allongent.
        assert_eq!(format_timestamp(-4.2), "00:00:00.000");
        assert_eq!(format_timestamp(360_000.5), "100:00:00.500");
    }
}
