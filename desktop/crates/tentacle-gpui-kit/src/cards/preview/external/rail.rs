//! La PLACE que la mini-carte d'une case demande à sa RANGÉE — `openRailRoom` de l'extension sous
//! CEF, `room` de la rangée du kit (`rail/mod.rs`) : les cases d'avant reculent, celles d'après
//! avancent, la case ne bouge pas. La case ouverte se donne ses marges (`layer.rs`) ; la rangée
//! recule de la place prise à gauche (`rail_lead`), lue par la vue qui dessine la rangée. Rien
//! hors d'une rangée : une grille laisse la mini-carte passer au-dessus.
use std::collections::HashMap;

use gpui::{App, Entity, Global, WeakEntity};

use super::session::PreviewSession;

/// La case ouverte de chaque rangée (la clé de la rangée : son nœud dans la vue).
#[derive(Default)]
struct OpenRails(HashMap<String, WeakEntity<PreviewSession>>);

impl Global for OpenRails {}

/// De combien la rangée `rail` recule (points) : la place que sa mini-carte ouverte prend à gauche.
pub fn rail_lead(rail: &str, cx: &App) -> f32 {
    cx.try_global::<OpenRails>()
        .and_then(|open| open.0.get(rail))
        .and_then(WeakEntity::upgrade)
        .map_or(0.0, |session| session.read(cx).room().0)
}

impl PreviewSession {
    /// La place que la mini-carte demande de chaque côté de la case (points), à cet instant.
    pub(super) fn room(&self) -> (f32, f32) {
        let (Some(_), Some(state), Some(anchor), Some(placement)) = (
            self.rail.as_ref(),
            self.mini_state(),
            self.placed_anchor,
            self.preview.as_ref().and_then(|drive| drive.placement.as_ref()),
        ) else {
            return (0.0, 0.0);
        };
        let left = f32::from(anchor.origin.x) - placement.left as f32;
        let right = (placement.left + placement.width) as f32 - f32::from(anchor.origin.x + anchor.size.width);
        (left.max(0.0) * state.phase.grow, right.max(0.0) * state.phase.grow)
    }

    /// La case se dit ouverte dans sa rangée (sa mini-carte existe), ou s'en retire.
    pub(super) fn tell_rail(&self, open: bool, me: &Entity<Self>, cx: &mut App) {
        let Some(rail) = self.rail.clone() else {
            return;
        };
        let rails = &mut cx.default_global::<OpenRails>().0;
        if open {
            rails.insert(rail, me.downgrade());
        } else if rails.get(&rail).is_some_and(|held| held.entity_id() == me.entity_id()) {
            rails.remove(&rail);
        }
    }
}
