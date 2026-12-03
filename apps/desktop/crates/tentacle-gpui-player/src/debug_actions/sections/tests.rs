//! Les essais des sections du lecteur (`sections.rs`).
use super::*;
use tentacle_gpui_kit::debug::{Os, PlatformTraits};

fn keys(section: &DebugSection) -> Vec<&str> {
    section.lines.iter().map(|line| line.0.as_str()).collect()
}

fn playing(platform: PlatformTraits) -> DebugContext {
    DebugContext {
        platform,
        playing: true,
        on_stage: true,
    }
}

#[test]
fn the_surface_section_shows_only_this_system() {
    let facts = SurfaceFacts {
        pixels: Some((3840, 2160)),
        pip_possible: true,
        ..SurfaceFacts::default()
    };
    let wayland = PlatformTraits {
        wayland: true,
        ..PlatformTraits::bare(Os::Linux)
    };
    let linux = surface_section(&playing(wayland), &facts);
    assert_eq!(keys(&linux), ["montage", "cadre", "chaîne de mpv", "PiP (layer-shell)"]);
    assert_eq!(linux.lines[0].1, "sous-surface Wayland (wlhostvk)");
    // Rien de macOS (couche Metal, EDR) ni de Windows (DirectComposition) sous Linux.
    assert!(linux.lines.iter().all(|line| {
        !line.0.contains("EDR")
            && !line.0.contains("couche")
            && !line.1.contains("Metal")
            && !line.1.contains("DirectComposition")
    }));

    let mac = surface_section(&playing(PlatformTraits::bare(Os::MacOs)), &facts);
    assert_eq!(
        keys(&mac),
        [
            "montage",
            "cadre",
            "chaîne de mpv",
            "espace de la couche",
            "format de la couche",
            "plage étendue (EDR)",
            "marge EDR de l'écran",
            "PiP"
        ]
    );
    let windows = surface_section(&playing(PlatformTraits::bare(Os::Windows)), &facts);
    assert_eq!(keys(&windows), ["montage", "cadre", "chaîne de mpv", "PiP"]);
    assert_eq!(windows.lines[0].1, "cible DirectComposition sous la fenêtre");
}

#[test]
fn a_raw_section_colours_what_has_an_expectation() {
    let mut props = Props::default();
    props.insert("hwdec-current", Some("no".into()));
    props.insert("frame-drop-count", Some("0".into()));
    let section = raw_section(
        "mpv — lecture",
        &["hwdec-current", "frame-drop-count", "volume"],
        &props,
    );
    assert_eq!(section.lines[0], ("hwdec-current".into(), "no".into(), Some(false)));
    assert_eq!(section.lines[1].2, Some(true));
    assert_eq!(section.lines[2], ("volume".into(), "—".into(), None));
}

#[test]
fn the_path_is_read_for_the_verdict_but_never_listed() {
    assert!(!COLOR.contains(&"path") && !PLAYBACK.contains(&"path"));
    assert!(VERDICT_ONLY.contains(&"path"));
}
