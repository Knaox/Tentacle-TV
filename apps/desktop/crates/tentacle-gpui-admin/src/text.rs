//! Les mots communs des pages : l'âge relatif (`formatAgo`) et les dates des cartes (`formatDay`,
//! `formatMoment` de `compatPresentation.ts`) à l'heure de l'appareil. La règle est au MOTEUR
//! (`tentacle_core::text::when`, écrite comme `Intl`) ; le kit la met à l'heure et dans la langue de
//! l'app (`tentacle_gpui_kit::when`) — plus de calendrier ni de noms de mois ici (audit H-10).
use tentacle_gpui_kit::when::{WhenStyle, when, when_iso};

/// « À l'instant », « Il y a 3 min », « Il y a 2h », « Il y a 4j » ; au-delà d'une semaine, la date.
pub use tentacle_gpui_kit::when::ago_text;

/// `toLocaleString(…, { dateStyle: "long", timeStyle: "short" })` d'un instant en millisecondes.
pub fn format_long(at_ms: f64) -> String {
    when(at_ms, WhenStyle::Long)
}

/// `formatDay` : une date ISO lue en jour ; illisible, elle se dit telle quelle.
pub fn format_day(iso: &str) -> String {
    when_iso(iso, WhenStyle::Day)
}

/// `formatMoment` : une date ISO lue à la minute ; illisible, elle se dit telle quelle.
pub fn format_moment(iso: &str) -> String {
    when_iso(iso, WhenStyle::Moment)
}
