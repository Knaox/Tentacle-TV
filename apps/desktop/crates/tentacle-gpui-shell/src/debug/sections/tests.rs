//! Les essais de la section « Système » par plateforme (`sections.rs`).
use super::*;
use tentacle_gpui_kit::debug::{PlatformTraits, UiCapture};

fn keys(section: &DebugSection) -> Vec<&str> {
    section.lines.iter().map(|line| line.0.as_str()).collect()
}

fn probes() -> Probes {
    Probes {
        ui_gpu: Some(("NVIDIA GeForce RTX 5090".into(), "NVIDIA 620.73".into(), false)),
        ..Probes::default()
    }
}

#[test]
fn the_system_section_shows_only_what_exists_here() {
    let kde = DebugContext::idle(PlatformTraits {
        wayland: true,
        ui_capture: UiCapture::Compositor,
        ..PlatformTraits::bare(Os::Linux)
    });
    let section = system(&kde, &probes(), false, "KDE");
    assert_eq!(
        keys(&section),
        [
            "système",
            "session",
            "carte de l'interface",
            "vidéo",
            "capture de l'interface"
        ]
    );
    // L'écran de la fenêtre n'a sa ligne que si le bureau l'a dit.
    let read = Probes {
        screen: Some((ScreenHdr::On, "DP-4 — en HDR".into())),
        ..probes()
    };
    let with_screen = system(&kde, &read, false, "KDE");
    assert_eq!(
        with_screen.lines[3],
        ("écran de la fenêtre".into(), "DP-4 — en HDR".into(), None)
    );
    assert_eq!(section.lines[1].1, "Wayland · KDE");
    assert_eq!(section.lines[2].1, "NVIDIA GeForce RTX 5090 — NVIDIA 620.73");
    // Ni verre natif, ni interrupteur HDR, ni couche Metal sous Linux.
    assert!(
        section
            .lines
            .iter()
            .all(|line| { line.0 != "verre natif" && line.0 != "HDR de l'écran" && !line.1.contains("Metal") })
    );
}

#[test]
fn linux_under_x11_says_its_video_is_painted_by_gpui_in_sdr() {
    let x11 = DebugContext::idle(PlatformTraits::bare(Os::Linux));
    let section = system(&x11, &Probes::default(), false, "KDE");
    let video = section
        .lines
        .iter()
        .find(|line| line.0 == "vidéo")
        .expect("ligne vidéo");
    assert_eq!(video.2, None);
    assert!(video.1.contains("GPUI") && video.1.contains("SDR"), "{}", video.1);
    assert_eq!(section.lines[1].1, "X11 · KDE");
}

#[test]
fn macos_and_windows_get_their_own_lines() {
    let tahoe = DebugContext::idle(PlatformTraits {
        native_glass: true,
        ..PlatformTraits::bare(Os::MacOs)
    });
    assert_eq!(
        keys(&system(&tahoe, &probes(), true, "")),
        [
            "système",
            "carte de l'interface",
            "vidéo",
            "verre natif",
            "capture de l'interface"
        ]
    );
    let windows = DebugContext::idle(PlatformTraits {
        hdr_switch: true,
        ..PlatformTraits::bare(Os::Windows)
    });
    assert_eq!(
        keys(&system(&windows, &probes(), false, "")),
        [
            "système",
            "carte de l'interface",
            "vidéo",
            "HDR de l'écran",
            "capture de l'interface"
        ]
    );
}

#[test]
fn a_software_renderer_is_flagged() {
    let ctx = DebugContext::idle(PlatformTraits::bare(Os::Linux));
    let soft = Probes {
        ui_gpu: Some(("llvmpipe".into(), String::new(), true)),
        ..Probes::default()
    };
    let section = system(&ctx, &soft, false, "KDE");
    assert_eq!(
        section.lines[2],
        (
            "carte de l'interface".into(),
            "llvmpipe (rendu LOGICIEL)".into(),
            Some(false)
        )
    );
}
