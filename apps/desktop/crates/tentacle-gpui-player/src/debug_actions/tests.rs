//! Les essais des actions du lecteur par plateforme (`debug_actions.rs`).
use super::*;
use tentacle_gpui_kit::debug::{DebugContext, Os, PlatformTraits, visible, waiting_for_playback};

fn ids(ctx: &DebugContext) -> Vec<&'static str> {
    visible(&build(), ctx).iter().map(|action| action.id).collect()
}

fn linux() -> PlatformTraits {
    PlatformTraits {
        wayland: true,
        ..PlatformTraits::bare(Os::Linux)
    }
}

#[test]
fn outside_a_playback_only_what_can_act_is_shown() {
    let idle = DebugContext::idle(linux());
    assert_eq!(ids(&idle), ["hwdec", "local-file"]);
    // Le reste n'attend qu'une lecture : il se compte, il ne se grise pas.
    assert_eq!(waiting_for_playback(&build(), &idle), 6);
    // Linux sous X11 : la vidéo est peinte par GPUI — le lecteur a ses options…
    let x11 = PlatformTraits::bare(Os::Linux);
    assert_eq!(ids(&DebugContext::idle(x11)), ["hwdec", "local-file"]);
    // … sauf le passthrough HDR : X.Org n'a pas de HDR.
    let mut playing = DebugContext::idle(x11);
    playing.playing = true;
    assert_eq!(ids(&playing), ["tone-mapping", "gamut", "shown", "hwdec", "local-file"]);
}

#[test]
fn a_playback_brings_the_live_switches_and_the_stage_its_failures() {
    let mut ctx = DebugContext::idle(linux());
    ctx.playing = true;
    assert_eq!(
        ids(&ctx),
        ["passthrough", "tone-mapping", "gamut", "shown", "hwdec", "local-file"]
    );
    ctx.on_stage = true;
    assert_eq!(
        ids(&ctx),
        [
            "passthrough",
            "tone-mapping",
            "gamut",
            "shown",
            "hwdec",
            "local-file",
            "mpv-fail",
            "jellyfin-outage"
        ]
    );
}

#[test]
fn the_screen_switch_exists_only_on_windows_with_a_capable_screen() {
    let with = |platform| ids(&DebugContext::idle(platform)).contains(&"hdr-allow");
    assert!(!with(linux()) && !with(PlatformTraits::bare(Os::MacOs)));
    assert!(!with(PlatformTraits::bare(Os::Windows)));
    assert!(with(PlatformTraits {
        hdr_switch: true,
        ..PlatformTraits::bare(Os::Windows)
    }));
}

#[test]
fn every_action_has_its_own_letter() {
    let mut keys: Vec<&str> = build().iter().map(|action| action.key).collect();
    let count = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), count);
}
