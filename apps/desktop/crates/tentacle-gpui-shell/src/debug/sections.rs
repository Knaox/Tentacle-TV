//! Les SECTIONS du diagnostic que la coquille tient elle-même — l'application, le système (ce que
//! CE poste sait faire), la mémoire du processus, la dernière navigation, le réseau, les images —
//! rangées avec celles des zones (`kit::debug` : le verdict « Lecture » du lecteur vient en tête).
//! Le rapport texte de « Copier » : `report.rs`.
use tentacle_gpui_kit::debug::{self, DebugContext, DebugSection, Need, Os, ScreenHdr};
use tentacle_gpui_kit::{activity, i18n, images, route, session, theme};

use super::memory::{self, MemorySample};
use crate::host::APP_VERSION;
use crate::nav_clock;

/// Ce que le panneau a relevé pour les sections de la coquille (la fenêtre et le fil de fond).
#[derive(Clone, Debug, Default)]
pub struct Probes {
    /// La carte qui dessine l'INTERFACE (`Window::gpu_specs`) : nom, pilote, rendu logiciel ou non.
    pub ui_gpu: Option<(String, String, bool)>,
    pub memory: Option<MemorySample>,
    /// L'écran de la fenêtre et son état HDR, quand le bureau le dit (`screen.rs` : Linux, KDE).
    pub screen: Option<(ScreenHdr, String)>,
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

fn application(ctx: &DebugContext, cx: &gpui::App) -> DebugSection {
    let mode = match session::view(cx).map(|view| format!("{:?}", view.mode)) {
        Some(mode) if mode == "Server" => "serveur Tentacle".to_owned(),
        Some(mode) if mode == "Direct" => "Jellyfin en direct".to_owned(),
        Some(mode) => mode.to_lowercase(),
        None => "sans séance".to_owned(),
    };
    DebugSection::new("Application")
        .line("version", APP_VERSION, None)
        .line("coquille", ctx.platform.shell_label(), None)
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
}

/// Le bureau de la session (`XDG_CURRENT_DESKTOP`), Linux seulement.
fn desktop_name() -> String {
    std::env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "?".to_owned())
}

/// PUR : ce que CE système sait faire — une ligne par capacité qui EXISTE ici, aucune pour celles
/// d'un autre système (le verre de macOS 26, l'interrupteur HDR de Windows, Wayland).
pub fn system(ctx: &DebugContext, probes: &Probes, glass_on: bool, desktop: &str) -> DebugSection {
    let platform = &ctx.platform;
    let session = if platform.wayland { "Wayland" } else { "X11" };
    let gpu = probes.ui_gpu.as_ref().map_or_else(
        || ("?".to_owned(), None),
        |(name, driver, software)| {
            let text = if driver.is_empty() {
                name.clone()
            } else {
                format!("{name} — {driver}")
            };
            if *software {
                (format!("{text} (rendu LOGICIEL)"), Some(false))
            } else {
                (text, Some(true))
            }
        },
    );
    DebugSection::new("Système")
        .line("système", platform.os.label(), None)
        .line_if(
            platform.os == Os::Linux,
            "session",
            format!("{session} · {desktop}"),
            None,
        )
        .line("carte de l'interface", gpu.0, gpu.1)
        .line_if(
            probes.screen.is_some(),
            "écran de la fenêtre",
            probes.screen.as_ref().map_or("", |screen| screen.1.as_str()),
            None,
        )
        .line_if(
            !ctx.has(Need::Video),
            "vidéo",
            "aucune surface sous X11 : la lecture demande Wayland",
            Some(false),
        )
        .line_if(
            ctx.has(Need::WaylandVideo),
            "vidéo",
            "sous-surface Wayland (wlhostvk)",
            None,
        )
        .line_if(ctx.has(Need::MetalLayer), "vidéo", "couche Metal sous la vue", None)
        .line_if(
            ctx.has(Need::DirectComposition),
            "vidéo",
            "cible DirectComposition sous la fenêtre",
            None,
        )
        .line_if(
            ctx.has(Need::NativeGlass),
            "verre natif",
            if glass_on { "allumé" } else { "coupé" },
            None,
        )
        .line_if(
            ctx.has(Need::HdrSwitch),
            "HDR de l'écran",
            "se bascule (Réglages › Lecture)",
            None,
        )
        .line(
            "capture de l'interface",
            super::capture::describe(platform.ui_capture),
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

/// Toutes les sections : les VERDICTS des zones d'abord (« Lecture »), puis la coquille, puis le
/// détail des zones (les propriétés brutes de mpv, la surface).
pub fn all(probes: &Probes, cx: &gpui::App) -> Vec<DebugSection> {
    let ctx = debug::context(cx);
    let (verdicts, details): (Vec<_>, Vec<_>) = debug::sections(cx).into_iter().partition(|section| section.emphasis);
    let glass_on = tentacle_gpui_kit::glass::enabled();
    let mut sections = verdicts;
    sections.extend([
        application(&ctx, cx),
        system(&ctx, probes, glass_on, &desktop_name()),
        memory::section(probes.memory.as_ref()),
        navigation(),
        network(),
        pictures(cx),
    ]);
    sections.extend(details);
    sections
}

#[cfg(test)]
mod tests;
