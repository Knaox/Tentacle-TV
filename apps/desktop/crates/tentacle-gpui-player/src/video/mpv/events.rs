//! Le FIL D'ÉVÈNEMENTS d'un cœur de mpv : il attend (`mpv_wait_event`), traduit, et remet par le
//! canal du lecteur — l'adaptateur relit sur le fil de l'interface. La position datée (`clock.rs`)
//! et le relevé de la trace sont tenus ICI, à la lecture même de l'évènement.

use std::ffi::CStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use futures_channel::mpsc::UnboundedSender;

use super::clock::{PlayClock, wall_ms};
use super::core::{EndReason, MpvEvent, Raw};
use super::ffi::{self, Api};
use super::node::{Node, SeenBlocks};
use super::seek_guard::SeekGuard;
use super::trace;

pub(super) fn event_loop(
    api: &Api,
    raw: Raw,
    closing: Arc<AtomicBool>,
    generation: u64,
    tx: UnboundedSender<(u64, MpvEvent)>,
    clock: &PlayClock,
) {
    let mut snapshots = trace::Snapshots::new();
    let mut seen = SeenBlocks::default();
    // I-1 : la garde d'après-saut (`seek_guard.rs`) ; un banc la coupe pour comparer.
    let mut guard = (!crate::hooks::bench_var("TENTACLE_BENCH_NO_SEEK_GUARD").is_some_and(|v| v == "1")
        && !guard_switched_off())
    .then(SeekGuard::default);
    while !closing.load(Ordering::SeqCst) {
        let ev = unsafe { &*(api.wait_event)(raw.0, -1.0) };
        if ev.event_id != ffi::MPV_EVENT_NONE {
            snapshots.tick(api, raw.0);
        }
        if let Some(guard) = guard.as_mut() {
            watch_seek(guard, ev.event_id, api, raw.0);
        }
        let out = match ev.event_id {
            ffi::MPV_EVENT_NONE => continue,
            ffi::MPV_EVENT_SHUTDOWN => {
                let _ = tx.unbounded_send((generation, MpvEvent::Shutdown));
                return;
            }
            // Un bloc que mpv redit sans qu'il ait changé (`NaN`) ne remonte pas.
            ffi::MPV_EVENT_PROPERTY_CHANGE => property(ev).filter(|event| match event {
                MpvEvent::Property { name, value } => clock.heard(name, value) && seen.changed(name, value),
                _ => true,
            }),
            ffi::MPV_EVENT_START_FILE => {
                clock.reset();
                Some(MpvEvent::StartFile)
            }
            ffi::MPV_EVENT_FILE_LOADED => Some(MpvEvent::FileLoaded),
            ffi::MPV_EVENT_VIDEO_RECONFIG => Some(MpvEvent::VideoReconfig),
            ffi::MPV_EVENT_SEEK => {
                clock.pace_changed();
                Some(MpvEvent::Seek)
            }
            ffi::MPV_EVENT_PLAYBACK_RESTART => {
                clock.restarted();
                Some(MpvEvent::PlaybackRestart)
            }
            ffi::MPV_EVENT_END_FILE => end_file(ev),
            ffi::MPV_EVENT_COMMAND_REPLY | ffi::MPV_EVENT_SET_PROPERTY_REPLY if ev.reply_userdata != 0 => {
                Some(MpvEvent::Reply {
                    id: ev.reply_userdata,
                    error: ev.error,
                })
            }
            _ => None,
        };
        if let Some(event) = out {
            trace_event(&event);
            if tx.unbounded_send((generation, event)).is_err() {
                return; // l'adaptateur est parti
            }
        }
    }
}

/// `TENTACLE_SEEK_GUARD=off` coupe la garde d'après-saut — hors banc aussi (un banc est muet) : pour
/// départager À L'OREILLE, sur un poste, ce qui vient d'elle et ce qui vient de mpv (M-2). Inerte sans elle.
fn guard_switched_off() -> bool {
    std::env::var_os("TENTACLE_SEEK_GUARD").is_some_and(|value| value == "off")
}

/// La garde d'après-saut : elle suit les sauts et les reprises, relit l'écart dans sa fenêtre
/// (lectures synchrones : permises sur CE fil, jamais sur celui de l'interface) et réaligne.
fn watch_seek(guard: &mut SeekGuard, event_id: ffi::mpv_event_id, api: &Api, handle: *mut ffi::mpv_handle) {
    let now = wall_ms();
    match event_id {
        ffi::MPV_EVENT_SEEK => return guard.on_seek(),
        ffi::MPV_EVENT_PLAYBACK_RESTART => return guard.on_restart(now),
        _ => {}
    }
    if !guard.wants_poll(now) {
        return;
    }
    let read = |name: &str| read_string(api, handle, name);
    let number = |name: &str| read(name).and_then(|text| text.parse::<f64>().ok());
    let moving = read("core-idle").as_deref() == Some("no");
    let Some(realign) = guard.on_poll(now, number("avsync"), number("audio-pts"), moving) else {
        return;
    };
    let target = format!("{:.3}", realign.to_seconds);
    trace::line(
        "resync",
        || serde_json::json!({ "avsync": realign.avsync, "to": target }),
    );
    let Ok(target) = std::ffi::CString::new(target) else {
        return;
    };
    let mut args = [
        c"seek".as_ptr(),
        target.as_ptr(),
        c"absolute+exact".as_ptr(),
        std::ptr::null(),
    ];
    // SAFETY : `handle` vit tant que ce fil tourne ; mpv recopie les arguments avant de rendre la main.
    unsafe { (api.command_async)(handle, 0, args.as_mut_ptr()) };
}

/// Une propriété lue en texte, maintenant (sur ce fil seulement).
fn read_string(api: &Api, handle: *mut ffi::mpv_handle, name: &str) -> Option<String> {
    let name = std::ffi::CString::new(name).ok()?;
    // SAFETY : `handle` vit tant que ce fil tourne ; la chaîne rendue est recopiée puis libérée.
    unsafe {
        let p = (api.get_property_string)(handle, name.as_ptr());
        if p.is_null() {
            return None;
        }
        let text = CStr::from_ptr(p).to_string_lossy().into_owned();
        (api.free)(p.cast());
        Some(text)
    }
}

/// Un évènement dans la trace ; la position et le cache (dix fois par seconde) n'y vont pas :
/// le relevé les porte.
fn trace_event(event: &MpvEvent) {
    if !trace::enabled() {
        return;
    }
    match event {
        MpvEvent::Property { name, .. } if name == "time-pos" || name == "demuxer-cache-state" => {}
        MpvEvent::Property { name, value } if name == "track-list" => {
            trace::line(
                "prop",
                || serde_json::json!({ "name": name, "tracks": trace::tracks(value) }),
            );
        }
        MpvEvent::Property { name, value } => {
            trace::line(
                "prop",
                || serde_json::json!({ "name": name, "value": format!("{value:?}") }),
            );
        }
        other => trace::line("ev", || serde_json::json!({ "event": format!("{other:?}") })),
    }
}

fn property(ev: &ffi::mpv_event) -> Option<MpvEvent> {
    if ev.data.is_null() {
        return None;
    }
    let p = unsafe { &*(ev.data as *const ffi::mpv_event_property) };
    let name = unsafe { CStr::from_ptr(p.name) }.to_string_lossy().into_owned();
    let value = if p.format == ffi::MPV_FORMAT_NODE && !p.data.is_null() {
        unsafe { Node::copy_from(&*(p.data as *const ffi::mpv_node)) }
    } else {
        Node::None // propriété indisponible (pas de fichier, pas de vidéo)
    };
    Some(MpvEvent::Property { name, value })
}

fn end_file(ev: &ffi::mpv_event) -> Option<MpvEvent> {
    if ev.data.is_null() {
        return None;
    }
    let e = unsafe { &*(ev.data as *const ffi::mpv_event_end_file) };
    let reason = match e.reason {
        ffi::MPV_END_FILE_REASON_EOF => EndReason::Eof,
        ffi::MPV_END_FILE_REASON_QUIT => EndReason::Quit,
        ffi::MPV_END_FILE_REASON_ERROR => EndReason::Error,
        ffi::MPV_END_FILE_REASON_REDIRECT => EndReason::Redirect,
        _ => EndReason::Stop,
    };
    Some(MpvEvent::EndFile { reason, error: e.error })
}
