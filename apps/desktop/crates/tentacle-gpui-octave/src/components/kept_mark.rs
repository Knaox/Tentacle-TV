//! La marque d'un titre gardé dans sa rangée — `offline/KeptMark.tsx` : le glyphe hors ligne plein au ton de
//! réussite une fois gardé ; un anneau qui se remplit pendant l'attente, la préparation, le transfert ; le
//! défaut, un cercle d'alerte. Toujours un mot au survol, jamais la couleur seule. Rien pour un titre qui
//! n'est pas gardé, ni hors de la porte du hors ligne.

use gpui::{AnyElement, App, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, t, theme};

use crate::data::offline;

pub fn kept_mark(id: &str, track_key: &str, cx: &App) -> Option<AnyElement> {
    let (stage, fraction) = offline::mark_of(track_key, cx)?;
    let p = theme::palette();
    let (glyph, tip) = match stage.as_str() {
        "complete" => (
            icon(Icon::DownloadSimpleFill, px(14.0), p.status_success_fg).into_any_element(),
            t!("musicOffline:onDevice"),
        ),
        "failed" => (
            icon(Icon::WarningCircle, px(14.0), p.status_error_fg).into_any_element(),
            t!("musicOffline:failed"),
        ),
        other => {
            let tip = match other {
                "preparing" => t!("musicOffline:preparing"),
                "waiting" => t!("musicOffline:waiting"),
                _ => t!("musicOffline:transferring", percent = (fraction * 100.0).round() as i64),
            };
            let ring = super::keep_button::ring(fraction, p.text_tertiary.into());
            (div().size(px(14.0)).child(ring).into_any_element(), tip)
        }
    };
    Some(
        div()
            .id(gpui::SharedString::from(format!("{id}-kept")))
            .flex()
            .flex_none()
            .items_center()
            .tooltip(components::tip(tip))
            .child(glyph)
            .into_any_element(),
    )
}
