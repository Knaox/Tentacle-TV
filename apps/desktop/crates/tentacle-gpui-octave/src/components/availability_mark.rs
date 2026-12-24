//! L'état d'un titre hors bibliothèque, en icône (le mot en infobulle) — `AvailabilityMark.tsx`, `variant="icon"` :
//! prêt à écouter, en attente d'ajout, hors bibliothèque, ajout impossible. Rien pour un titre de la bibliothèque,
//! sauf là où les deux se MÊLENT (`show_library` : le dock, une recherche) — l'icône de la bibliothèque au ton de
//! réussite. Jamais la couleur seule : l'icône change avec l'état.

use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, t};

/// La marque de `availability` (« library », « cache », « pending », « remote ») ; `failed` : l'ajout a échoué.
pub fn availability_mark(
    id: &str,
    availability: &str,
    failed: bool,
    show_library: bool,
    _cx: &App,
) -> Option<AnyElement> {
    if availability == "library" && !show_library && !failed {
        return None;
    }
    let oc = crate::theme::palette();
    let p = oc.base;
    let key = if failed { "failed" } else { availability };
    let (glyph, tone) = match key {
        "failed" => (Icon::WarningCircle, p.status_error_fg),
        "pending" => (Icon::Clock, p.status_warning_fg),
        "cache" => (Icon::Lightning, oc.accent),
        "library" => (Icon::Books, p.status_success_fg),
        "remote" => (Icon::Cloud, p.text_tertiary),
        _ => return None,
    };
    let label = t!(&format!("music:availability.{key}"));
    let hint = if key == "pending" {
        format!("{label} — {}", t!("music:availability.pendingHint"))
    } else {
        label
    };
    Some(
        div()
            .id(SharedString::from(id.to_owned()))
            .flex()
            .flex_none()
            .items_center()
            .tooltip(components::tip(hint))
            .child(icon(glyph, px(14.0), tone))
            .into_any_element(),
    )
}

/// Les marques d'une rangée de titre (`TrackRow`) : d'où il vient (hors bibliothèque toujours ; la bibliothèque si la
/// liste mêle les deux, `mark_library`), puis « gardé sur cet appareil ».
pub fn row_marks(id: &str, track: &crate::data::models::Track, mark_library: bool, cx: &App) -> Vec<AnyElement> {
    // Une suggestion (Enrichir, lecture continue) le dit d'abord (M-17, M-18).
    let suggested = crate::data::enrich::is_suggestion(track).then(|| super::suggested_mark::mark().into_any_element());
    suggested
        .into_iter()
        .chain(availability_mark(
            &format!("{id}-from"),
            &track.availability,
            false,
            mark_library,
            cx,
        ))
        .chain(super::kept_mark::kept_mark(id, &track.key, cx))
        .collect()
}
