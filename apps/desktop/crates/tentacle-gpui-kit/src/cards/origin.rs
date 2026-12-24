//! L'ORIGINE de l'ouverture d'une fiche, sous les noms des cartes : tout vit dans `crate::arrival`.
use gpui::{App, Bounds, Pixels};

use crate::arrival::{self, Origin};

/// Pose l'origine (à appeler AVANT `route::navigate`).
pub fn set_detail_origin(cx: &mut App, item_id: impl Into<String>, bounds: Bounds<Pixels>) {
    arrival::depart(cx, Origin::of(item_id, bounds));
}
