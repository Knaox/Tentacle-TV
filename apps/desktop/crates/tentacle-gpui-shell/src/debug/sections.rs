//! Les SECTIONS du diagnostic que la coquille tient elle-même — l'application, la dernière
//! navigation (l'instantané), le réseau, les images — puis celles des zones (`kit::debug`), et le
//! RAPPORT texte de « Copier » (`debugReport.ts`).
use tentacle_gpui_kit::debug::{self, DebugSection};
use tentacle_gpui_kit::{activity, i18n, images, route, session, theme};

use crate::host::APP_VERSION;
use crate::nav_clock;

/// La coquille qui répond (`debugShell`) : c'est elle qui décide de ce qui marche.
pub fn shell_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "GPUI · macOS"
    } else if cfg!(target_os = "windows") {
        "GPUI · Windows"
    } else {
        "GPUI · Linux"
    }
}

fn ms(value: Option<std::time::Instant>, origin: Option<std::time::Instant>) -> String {
    match (origin, value) {
        (Some(origin), Some(at)) => format!("{} ms", at.saturating_duration_since(origin).as_millis()),
        _ => "—".to_owned(),
    }
}

fn mib(bytes: usize) -> String {
    format!("{:.1} Mio", bytes as f64 / (1024.0 * 1024.0))
}

fn application(cx: &gpui::App) -> DebugSection {
    let mode = match session::view(cx).map(|view| format!("{:?}", view.mode)) {
        Some(mode) if mode == "Server" => "serveur Tentacle".to_owned(),
        Some(mode) if mode == "Direct" => "Jellyfin en direct".to_owned(),
        Some(mode) => mode.to_lowercase(),
        None => "sans séance".to_owned(),
    };
    DebugSection::new("Application")
        .line("version", APP_VERSION, None)
        .line("coquille", shell_label(), None)
        .line("adresse", route::current(cx).address(), None)
        .line(
            "thème",
            if theme::mode() == theme::ThemeMode::Light {
                "clair"
            } else {
                "sombre"
            },
            None,
        )
        .line("langue", i18n::current_lang().code(), None)
        .line("séance", mode, None)
        .line(
            "verre natif",
            if tentacle_gpui_kit::glass::enabled() {
                "allumé"
            } else {
                "coupé"
            },
            None,
        )
}

/// La dernière navigation, depuis l'appui qui l'a causée (`nav_clock`).
fn navigation() -> DebugSection {
    let clock = nav_clock::snapshot();
    let origin = clock.input.or(clock.route);
    // Au-delà du délai de CEF sur un serveur local, l'arrivée n'est plus « instantanée ».
    let quick = clock
        .reveal
        .zip(origin)
        .map(|(at, from)| at.saturating_duration_since(from).as_millis() <= 300);
    DebugSection::new("Dernière navigation")
        .line("page née", ms(clock.born, origin), None)
        .line(
            "données",
            format!(
                "{}{}",
                ms(clock.data, origin),
                if clock.data_by_cap { " (plafond)" } else { "" }
            ),
            clock.data.map(|_| !clock.data_by_cap),
        )
        .line("se voit", ms(clock.reveal, origin), quick)
        .line("fondu fini", ms(clock.gone, origin), None)
        .line("images tenues", clock.held_frames.to_string(), None)
        .line("en place", if clock.in_place { "oui" } else { "non" }, None)
}

fn network() -> DebugSection {
    DebugSection::new("Réseau")
        .line("en vol", activity::in_flight().to_string(), None)
        .line("premiers chargements", activity::page_first_loads().to_string(), None)
        .line("parties depuis le lancement", activity::started().to_string(), None)
        .line("au repos depuis", format!("{} ms", activity::idle_ms()), None)
}

fn pictures(cx: &gpui::App) -> DebugSection {
    let stats = images::stats(cx);
    DebugSection::new("Images")
        .line("gardées", stats.entries.to_string(), None)
        .line("décodées", mib(stats.decoded_bytes), None)
        .line("copies processeur", mib(stats.cpu_bytes), None)
        .line("en service", mib(stats.in_use_bytes), None)
        .line("encodées", mib(stats.encoded_bytes), None)
        .line("chargements", stats.loads.to_string(), None)
        .line("évincées", stats.evictions.to_string(), None)
}

/// Toutes les sections, celles de la coquille d'abord, puis celles des zones.
pub fn all(cx: &gpui::App) -> Vec<DebugSection> {
    let mut sections = vec![application(cx), navigation(), network(), pictures(cx)];
    sections.extend(debug::sections(cx));
    sections
}

/// Le rapport texte (« Copier ») : la coquille, puis chaque section, une ligne par relevé.
pub fn report(sections: &[DebugSection]) -> String {
    let mut out = format!("Débogage — {}\n", shell_label());
    for section in sections {
        out.push_str(&format!("\n[{}]\n", section.title));
        for (key, value, state) in &section.lines {
            let mark = match state {
                Some(true) => " ✓",
                Some(false) => " ✗",
                None => "",
            };
            out.push_str(&format!("{key} : {value}{mark}\n"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_rapport_dit_chaque_ligne_et_son_etat() {
        let sections = [DebugSection::new("Réseau")
            .line("en vol", "0", None)
            .line("hdr", "non", Some(false))];
        let text = report(&sections);
        assert!(text.starts_with("Débogage — GPUI"));
        assert!(text.contains("[Réseau]\nen vol : 0\nhdr : non ✗\n"));
    }
}
