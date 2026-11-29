//! Le FIL D'ÉVÈNEMENTS d'un cœur de mpv : il attend (`mpv_wait_event`), traduit, et remet par le
//! canal du lecteur — l'adaptateur relit sur le fil de l'interface. La position datée (`clock.rs`)
//! et le relevé de la trace sont tenus ICI, à la lecture même de l'évènement.

use std::ffi::CStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use futures_channel::mpsc::UnboundedSender;

use super::clock::PlayClock;
use super::core::{EndReason, MpvEvent, Raw};
use super::ffi::{self, Api};
use super::node::{Node, SeenBlocks};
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
    while !closing.load(Ordering::SeqCst) {
        let ev = unsafe { &*(api.wait_event)(raw.0, -1.0) };
        if ev.event_id != ffi::MPV_EVENT_NONE {
            snapshots.tick(api, raw.0);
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
