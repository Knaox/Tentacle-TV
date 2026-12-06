//! Les essais de la règle par plateforme (`platform.rs`).
use super::*;

const SYSTEM_NEEDS: [Need; 11] = [
    Need::NativeGlass,
    Need::HdrSwitch,
    Need::UiCapture,
    Need::Video,
    Need::HdrOutput,
    Need::MetalLayer,
    Need::WaylandVideo,
    Need::PaintedVideo,
    Need::LayerShell,
    Need::DirectComposition,
    Need::ProcFs,
];

fn held(platform: PlatformTraits) -> Vec<Need> {
    let ctx = DebugContext::idle(platform);
    SYSTEM_NEEDS.into_iter().filter(|need| ctx.has(*need)).collect()
}

#[test]
fn linux_wayland_shows_nothing_of_macos_or_windows() {
    let kde = PlatformTraits {
        wayland: true,
        ui_capture: UiCapture::Compositor,
        ..PlatformTraits::bare(Os::Linux)
    };
    assert_eq!(
        held(kde),
        [
            Need::UiCapture,
            Need::Video,
            Need::HdrOutput,
            Need::WaylandVideo,
            Need::LayerShell,
            Need::ProcFs
        ]
    );
    // Un trait d'un AUTRE système posé par erreur n'ouvre rien : la règle lit l'OS d'abord.
    let confused = PlatformTraits {
        native_glass: true,
        hdr_switch: true,
        ..kde
    };
    assert_eq!(held(confused), held(kde));
}

#[test]
fn linux_without_wayland_paints_its_video_in_sdr_and_gnome_has_no_layer_shell() {
    // X11 : la vidéo peinte par GPUI, jamais de HDR (pas de passthrough), ni sous-surface ni PiP.
    assert_eq!(
        held(PlatformTraits::bare(Os::Linux)),
        [Need::Video, Need::PaintedVideo, Need::ProcFs]
    );
    let gnome = PlatformTraits {
        wayland: true,
        gnome: true,
        ..PlatformTraits::bare(Os::Linux)
    };
    assert_eq!(
        held(gnome),
        [Need::Video, Need::HdrOutput, Need::WaylandVideo, Need::ProcFs]
    );
}

#[test]
fn macos_has_its_layer_and_the_glass_only_where_it_can_be_laid() {
    assert_eq!(
        held(PlatformTraits::bare(Os::MacOs)),
        [Need::Video, Need::HdrOutput, Need::MetalLayer]
    );
    let tahoe = PlatformTraits {
        native_glass: true,
        ui_capture: UiCapture::Offscreen,
        ..PlatformTraits::bare(Os::MacOs)
    };
    assert_eq!(
        held(tahoe),
        [
            Need::NativeGlass,
            Need::UiCapture,
            Need::Video,
            Need::HdrOutput,
            Need::MetalLayer
        ]
    );
}

#[test]
fn windows_has_its_switch_only_with_a_capable_screen() {
    assert_eq!(
        held(PlatformTraits::bare(Os::Windows)),
        [Need::Video, Need::HdrOutput, Need::DirectComposition]
    );
    let hdr = PlatformTraits {
        hdr_switch: true,
        ..PlatformTraits::bare(Os::Windows)
    };
    assert_eq!(
        held(hdr),
        [Need::HdrSwitch, Need::Video, Need::HdrOutput, Need::DirectComposition]
    );
}

#[test]
fn playback_needs_follow_the_playback() {
    let mut ctx = DebugContext::idle(PlatformTraits::bare(Os::Linux));
    assert!(!ctx.has(Need::Playback) && !ctx.has(Need::StagePlayback));
    ctx.playing = true;
    assert!(ctx.has(Need::Playback) && !ctx.has(Need::StagePlayback));
    ctx.on_stage = true;
    assert!(ctx.has_all(&[Need::Playback, Need::StagePlayback]));
}

#[test]
fn only_what_lacks_a_playback_is_counted_as_waiting() {
    let ctx = DebugContext::idle(PlatformTraits::bare(Os::Linux));
    assert!(ctx.waits_for_playback(&[Need::Playback]));
    assert!(ctx.waits_for_playback(&[Need::ProcFs, Need::StagePlayback]));
    // Ce qui manque du SYSTÈME n'attend rien : il n'existe pas ici.
    assert!(!ctx.waits_for_playback(&[Need::Playback, Need::HdrSwitch]));
    assert!(!ctx.waits_for_playback(&[Need::NativeGlass]));
    // Ce qui tient déjà n'attend pas non plus.
    assert!(!ctx.waits_for_playback(&[]));
    assert!(!ctx.waits_for_playback(&[Need::ProcFs]));
}

#[test]
fn the_desktop_name_is_read_part_by_part() {
    assert!(is_gnome("ubuntu:GNOME") && is_gnome("gnome"));
    assert!(!is_gnome("KDE") && !is_gnome("X-Cinnamon"));
}

#[test]
fn the_shell_label_says_the_session_under_linux() {
    let mut linux = PlatformTraits::bare(Os::Linux);
    assert_eq!(linux.shell_label(), "GPUI · Linux (X11)");
    linux.wayland = true;
    assert_eq!(linux.shell_label(), "GPUI · Linux (Wayland)");
    assert_eq!(PlatformTraits::bare(Os::MacOs).shell_label(), "GPUI · macOS");
}
