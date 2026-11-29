//! La place qu'un album ou une playlist GARDÉS prennent sur cet appareil, dans la ligne de détails de leur tête
//! — `offline/KeptSizeMeta.tsx` : « · 84 Mio sur cet appareil », le glyphe hors ligne au ton de réussite une
//! fois tout gardé ; pendant la préparation, les mots seuls (la place grandit avec les octets écrits). Rien pour
//! une collection qui n'a rien sur l'appareil, rien hors de la porte du hors ligne. Lue dans ce que le moteur dit
//! de la collection (`offlineCollection` › `bytes`) : aucune requête de plus que le bouton « Garder ».

use gpui::{AnyElement, App, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{t, theme};

use crate::data::models::Track;
use crate::data::offline;

/// `kind` : « album » ou « playlist » ; `collection_key` : celle que reçoit le bouton « Garder ».
pub fn kept_size(kind: &str, collection_key: &str, tracks: &[Track], cx: &mut App) -> Option<AnyElement> {
    let kept = offline::kept(cx)?;
    if !kept.visible || tracks.is_empty() {
        return None;
    }
    let told = offline::collection(&format!("{kind}:{collection_key}"), tracks, cx)?;
    let phase = told["summary"]["phase"].as_str().unwrap_or("none");
    let bytes = told["bytes"].as_i64().unwrap_or(0);
    if phase == "none" || bytes <= 0 {
        return None;
    }
    let p = theme::palette();
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child("·")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .children(
                        (phase == "complete").then(|| icon(Icon::DownloadSimpleFill, px(14.0), p.status_success_fg)),
                    )
                    .child(t!("musicOffline:size.onDevice", size = offline::size(Some(bytes)))),
            )
            .into_any_element(),
    )
}
