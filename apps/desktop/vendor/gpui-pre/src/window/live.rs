//! TENTACLE (retouche n° 6) : le DÉPLACEMENT VIVANT, côté fenêtre (`scene/live.rs`).
use super::Window;
use crate::{Bounds, Pixels, SceneMove};

impl Window {
    /// Ce que `paint` peint porte la clé `id` : il se montre où `set_scene_move` le dit, à cette image et à toutes
    /// celles où sa vue se rejouera. `bounds` : sa boîte. À appeler pendant la peinture.
    pub fn with_scene_move<R>(&mut self, id: u64, bounds: Bounds<Pixels>, paint: impl FnOnce(&mut Self) -> R) -> R {
        self.invalidator.debug_assert_paint();
        let within = self.snapped_content_mask().bounds;
        self.next_frame.scene.push_move(id, bounds.scale(self.scale_factor()), within);
        // Ses découpes repartent de lui : celles de ses parents ne le suivent pas.
        self.carry.open_level();
        let result = paint(self);
        self.carry.close_level();
        self.next_frame.scene.pop_move();
        result
    }

    /// Où se montre désormais ce qui porte cette clé ; `None` : tel quel. Vaut à la prochaine image dessinée
    /// (`redraw_scene`).
    pub fn set_scene_move(&mut self, id: u64, to: Option<SceneMove>) {
        let table = &mut self.scene_moves.borrow_mut().table;
        match to {
            Some(to) => table.insert(id, to),
            None => table.remove(&id),
        };
    }

    /// Où se montre ce qui porte cette clé.
    pub fn scene_move(&self, id: u64) -> Option<SceneMove> {
        self.scene_moves.borrow().table.get(&id).copied()
    }

    /// Une image de plus, sans réveiller aucune vue : tout ce qui est en cache se rejoue.
    pub fn redraw_scene(&mut self) {
        if self.invalidator.not_drawing() {
            self.invalidator.set_dirty(true);
        } else {
            self.on_next_frame(|window, _| window.invalidator.set_dirty(true));
        }
    }
}
