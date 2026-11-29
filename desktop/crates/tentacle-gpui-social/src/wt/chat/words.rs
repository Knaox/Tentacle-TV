//! Les mots du fil : l'heure d'un message et « X est en train d'écrire ».
use tentacle_client::WtTypingLabel;
use tentacle_gpui_kit::t;

/// `formatChatTime` : l'heure du message (HH:MM), à l'heure de l'appareil.
pub(super) fn clock(at_ms: f64) -> String {
    let minutes = (at_ms / 60_000.0).floor() as i64 + i64::from(tentacle_gpui_kit::device::tz_offset_minutes());
    let minutes = minutes.rem_euclid(24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

pub(super) fn typing_text(label: &WtTypingLabel) -> String {
    match label {
        WtTypingLabel::One { name } => t!("watchTogether:typingOne", name = name.clone()),
        WtTypingLabel::Two { a, b } => t!("watchTogether:typingTwo", a = a.clone(), b = b.clone()),
        WtTypingLabel::Many { name, count } => {
            t!("watchTogether:typingMany", name = name.clone(), count = *count)
        }
    }
}
