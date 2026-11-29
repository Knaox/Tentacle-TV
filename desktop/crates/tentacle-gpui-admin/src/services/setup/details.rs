//! L'état RÉEL d'un réglage sur le serveur connecté (`SetupCheckDetails.tsx`), en une ou deux
//! lignes : les bibliothèques où il est actif et celles où il manque, la valeur en place, les titres
//! sans identifiant TMDB, les greffons et leur état, la tâche planifiée qui fait le travail.
use gpui::{Div, ParentElement, Rgba, Styled, div, px};
use tentacle_client::{admin_medium_date_time, iso_date_ms};
use tentacle_gpui_kit::{device, i18n, t, theme};

use super::model::{Check, Task, Trailers, split_libraries};

#[derive(Clone, Copy)]
enum Ink {
    Muted,
    Warning,
    Success,
}

fn line(ink: Ink, text: String) -> Div {
    let p = theme::palette();
    let color: Rgba = match ink {
        Ink::Muted => p.text_tertiary,
        Ink::Warning => p.status_warning_fg,
        Ink::Success => p.status_success_fg,
    };
    div()
        .text_size(px(12.0))
        .line_height(px(19.5))
        .text_color(color)
        .child(text)
}

fn french() -> bool {
    i18n::current_lang().code().starts_with("fr")
}

fn libraries(check: &Check, with_off: bool) -> Vec<Div> {
    // Non lues (Jellyfin muet sur ce point) : la puce « Inconnu » suffit.
    if check.libraries.is_none() {
        return Vec::new();
    }
    let (on, off) = split_libraries(check);
    if on.is_empty() && off.is_empty() {
        return vec![line(Ink::Muted, t!("adminJellyfin:noVideoLibrary"))];
    }
    let mut lines = Vec::new();
    if !on.is_empty() {
        let ink = if with_off { Ink::Success } else { Ink::Muted };
        lines.push(line(ink, t!("adminJellyfin:librariesOn", names = on.join(" · "))));
    }
    if with_off && !off.is_empty() {
        lines.push(line(
            Ink::Warning,
            t!("adminJellyfin:librariesOff", names = off.join(" · ")),
        ));
    }
    lines
}

fn task(task: Option<&Task>) -> Option<Div> {
    let task = task?;
    let text = if task.state == "running" {
        match task.progress {
            Some(progress) => t!("adminJellyfin:taskRunning", progress = progress.round() as i64),
            None => t!("adminJellyfin:taskRunningNoProgress"),
        }
    } else {
        match task.last_run_at.as_deref().and_then(iso_date_ms) {
            Some(ms) => t!(
                "adminJellyfin:taskLastRun",
                date = admin_medium_date_time(ms, i18n::current_lang().code(), device::tz_offset_minutes())
            ),
            None => t!("adminJellyfin:taskNeverRun"),
        }
    };
    Some(line(Ink::Muted, text))
}

/// Les bandes-annonces : la cause (TMDB écarté), la couverture mesurée, le service de demandes, la compatibilité.
fn trailers(check: &Check, trailers: &Trailers, jellyfin_version: Option<&str>) -> Vec<Div> {
    let (_, excluded) = split_libraries(check);
    let mut lines = Vec::new();
    if !excluded.is_empty() {
        lines.push(line(
            Ink::Warning,
            t!("adminJellyfin:tmdbExcluded", names = excluded.join(" · ")),
        ));
    } else if trailers.tmdb_blocked {
        lines.push(line(Ink::Warning, t!("adminJellyfin:tmdbPluginOff")));
    }
    if trailers.with_tmdb == 0 {
        lines.push(line(Ink::Warning, t!("adminJellyfin:trailersNoTmdbTitles")));
    } else {
        let low = (trailers.with_trailer as f64) / (trailers.with_tmdb as f64) < 0.5;
        let mut text = t!(
            "adminJellyfin:trailersCoverage",
            count = trailers.with_trailer,
            withTrailer = trailers.with_trailer,
            withTmdb = trailers.with_tmdb
        );
        if trailers.sampled {
            text = format!(
                "{text} {}",
                t!("adminJellyfin:trailersSampled", count = trailers.titles)
            );
        }
        lines.push(line(if low { Ink::Warning } else { Ink::Success }, text));
    }
    if trailers.refreshing {
        lines.push(line(Ink::Muted, t!("adminJellyfin:trailersRefreshing")));
    }
    lines.push(if trailers.jellyseerr {
        line(Ink::Success, t!("adminJellyfin:trailersSeerrOn"))
    } else {
        line(Ink::Muted, t!("adminJellyfin:trailersSeerrOff"))
    });
    for gap in &trailers.compat_gaps {
        let mut text = t!(
            "adminJellyfin:trailersCompatGap",
            version = jellyfin_version.unwrap_or_default().to_owned(),
            label = gap.label.pick(french()).to_owned()
        );
        if let Some(note) = &gap.note {
            text = format!("{text} — {}", note.pick(french()));
        }
        lines.push(line(Ink::Warning, text));
    }
    lines
}

/// Les lignes d'un réglage, selon ce qu'il est.
pub(super) fn details(check: &Check, jellyfin_version: Option<&str>) -> Vec<Div> {
    let current = check.current.clone();
    match check.id.as_str() {
        "trailers" => check
            .trailers
            .as_ref()
            .map(|data| trailers(check, data, jellyfin_version))
            .unwrap_or_default(),
        "metadataTmdb" => {
            let (_, excluded) = split_libraries(check);
            let mut lines = Vec::new();
            if check.state == "todo" && excluded.is_empty() {
                lines.push(line(Ink::Warning, t!("adminJellyfin:tmdbPluginOff")));
            }
            if !excluded.is_empty() {
                lines.push(line(
                    Ink::Warning,
                    t!("adminJellyfin:tmdbExcluded", names = excluded.join(" · ")),
                ));
            }
            match check.missing_tmdb {
                Some(count) if count > 0 => {
                    lines.push(line(Ink::Warning, t!("adminJellyfin:tmdbMissing", count = count)))
                }
                Some(_) => lines.push(line(Ink::Success, t!("adminJellyfin:tmdbAllMatched"))),
                None => {}
            }
            lines
        }
        "metadataLanguage" => vec![line(
            Ink::Muted,
            match current {
                Some(value) => t!("adminJellyfin:languageCurrent", value = value),
                None => t!("adminJellyfin:languageMissing"),
            },
        )],
        "trickplay" => {
            let mut lines = libraries(check, true);
            lines.extend(task(check.task.as_ref()));
            lines
        }
        "segmentsProvider" => {
            let mut lines: Vec<Div> = check
                .plugins
                .as_deref()
                .map(super::plugin_list::plugins)
                .into_iter()
                .collect();
            lines.extend(task(check.task.as_ref()));
            lines
        }
        "realtimeMonitor" => libraries(check, true),
        "hardwareAcceleration" => vec![line(
            Ink::Muted,
            match current.filter(|value| !value.eq_ignore_ascii_case("none")) {
                Some(value) => t!("adminJellyfin:hardwareCurrent", value = value),
                None => t!("adminJellyfin:hardwareNone"),
            },
        )],
        "hevcEncoding" => vec![line(
            Ink::Muted,
            if current.as_deref() == Some("on") {
                t!("adminJellyfin:hevcOn")
            } else if check.state == "not-needed" {
                t!("adminJellyfin:hevcNoHardware")
            } else {
                t!("adminJellyfin:hevcOff")
            },
        )],
        "libraryUpdateDelay" => current
            .map(|value| {
                vec![line(
                    Ink::Muted,
                    t!("adminJellyfin:libraryUpdateCurrent", value = value),
                )]
            })
            .unwrap_or_default(),
        "chapterImages" => {
            let (on, _) = split_libraries(check);
            vec![line(
                Ink::Muted,
                if on.is_empty() {
                    t!("adminJellyfin:chaptersOff")
                } else {
                    t!("adminJellyfin:chaptersOn", names = on.join(" · "))
                },
            )]
        }
        _ => Vec::new(),
    }
}
