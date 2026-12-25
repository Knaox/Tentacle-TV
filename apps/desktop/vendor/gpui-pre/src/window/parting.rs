//! TENTACLE (retouche n° 8) : CE QUI SE REFERME S'ÉTEINT. Un menu, une feuille, un panneau qu'on ferme n'est plus dans
//! l'arbre des éléments : GPUI cesse de le peindre, il disparaît d'un coup. Ses primitives, elles, sont encore dans
//! l'image d'avant : la fenêtre les y reprend, telles quelles, et les éteint en `PARTS_IN`. Rien n'est reconstruit,
//! rien n'est gardé en mémoire de plus, et ce qui part ne prend plus ni souris ni clavier : le geste d'après porte
//! déjà sur la page. macOS le faisait pour le verre natif (`tentacle-gpui-shell/src/glass/leaving.rs`), lui seul.
//!
//! Ses images, elles, peuvent être rendues à la carte graphique dès qu'aucun élément ne les montre : leur case d'atlas
//! irait à une autre, et le menu qui pâlit montrerait l'affiche d'un autre titre. `drop_image` les garde donc jusqu'à la
//! première image où plus rien ne s'éteint.
use std::sync::Arc;
use std::time::{Duration, Instant};

use collections::FxHashMap;

use super::Window;
use crate::scene::parting::Parting;
use crate::{Bounds, ImageId, Pixels, RenderImage, SceneFade};

/// Le temps qu'une surface refermée met à s'éteindre : celui du verre natif.
const PARTS_IN: Duration = Duration::from_millis(120);

/// Depuis quand chacune s'en va.
pub(crate) type Leaving = FxHashMap<u64, Instant>;

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static HELD: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// L'heure ; dans un essai, celle qu'il tient.
fn now() -> Instant {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(held) = HELD.get() {
        return held;
    }
    Instant::now()
}

/// Ce qu'on voit d'une surface refermée depuis `elapsed` ; `None` : plus rien. PUR.
fn remains(elapsed: Duration) -> Option<f32> {
    let t = elapsed.as_secs_f32() / PARTS_IN.as_secs_f32();
    (t < 1.0).then(|| 1.0 - t * t * (3.0 - 2.0 * t))
}

/// Celles de l'image d'avant (`before`) que celle-ci (`here`) ne montre plus : les plus extérieures (une feuille part
/// avec ce qu'elle porte), qu'on voyait telles quelles, ou qui s'en allaient déjà. PUR.
fn gone(before: &[Parting], here: &[Parting], leaving: &Leaving) -> Vec<Parting> {
    let mut gone: Vec<Parting> = Vec::new();
    for parting in before {
        let still = here.iter().any(|other| other.id == parting.id);
        let inside = gone.last().is_some_and(|outer| parting.range.end <= outer.range.end);
        if !still && !inside && (parting.plain || leaving.contains_key(&parting.id)) {
            gone.push(parting.clone());
        }
    }
    gone
}

impl Window {
    /// Ce que `paint` peint est une surface qui sait PARTIR : le jour où l'image ne la montre plus, elle s'éteint au
    /// lieu de disparaître. `id` : le sien, d'une image à l'autre. À appeler pendant la peinture.
    pub fn with_scene_parting<R>(&mut self, id: u64, bounds: Bounds<Pixels>, paint: impl FnOnce(&mut Self) -> R) -> R {
        self.next_frame.scene.mark_parting(id);
        self.with_scene_move(id, bounds, paint)
    }

    /// Essais : arrête l'heure de l'extinction, puis l'avance d'autant à chaque appel (ce fil seulement). Dormir en
    /// espérant tomber au milieu de 120 ms ne tient pas sur une machine d'intégration qui cale.
    #[cfg(any(test, feature = "test-support"))]
    pub fn advance_parting_clock(&self, by: Duration) {
        HELD.set(Some(HELD.get().unwrap_or_else(Instant::now) + by));
    }

    /// Ce qui vient de se refermer, par-dessus le reste.
    pub(super) fn paint_leaving(&mut self) {
        let before = &self.rendered_frame.scene;
        let gone = gone(&before.partings.all, &self.next_frame.scene.partings.all, &self.leaving);
        if gone.is_empty() {
            self.leaving.clear();
            self.release_images();
            return;
        }
        let now = now();
        let fade = self.next_frame.scene.fade.take();
        let mut leaving = Leaving::default();
        for parting in gone {
            let since = self.leaving.get(&parting.id).copied().unwrap_or(now);
            if let Some(opacity) = remains(now.saturating_duration_since(since)) {
                leaving.insert(parting.id, since);
                self.next_frame.scene.fade = Some(SceneFade { opacity, marks: None });
                self.next_frame.scene.replay(parting.range, &self.rendered_frame.scene);
            }
        }
        self.next_frame.scene.fade = fade;
        self.leaving = leaving;
        // Une image de plus : la suivante la montre plus éteinte, ou plus du tout.
        self.redraw_scene();
        if self.leaving.is_empty() {
            self.release_images();
        }
    }

    /// Une image rendue : gardée si une surface peut encore la montrer en s'éteignant (`None`), sinon rendue à qui
    /// l'enlève. Une image de plus la libère, même si plus rien ne bouge.
    pub(super) fn hold_image(&mut self, image: Arc<RenderImage>) -> Option<Arc<RenderImage>> {
        if self.leaving.is_empty() && self.rendered_frame.scene.partings.all.is_empty() {
            return Some(image);
        }
        self.held_images.push(image);
        self.redraw_scene();
        None
    }

    /// Peinte de nouveau : elle n'est plus à enlever.
    pub(super) fn keep_image(&mut self, id: ImageId) {
        self.held_images.retain(|held| held.id != id);
    }

    fn release_images(&mut self) {
        for image in std::mem::take(&mut self.held_images) {
            self.remove_image(&image);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parting(id: u64, range: std::ops::Range<usize>, plain: bool) -> Parting {
        Parting { id, range, plain }
    }

    #[test]
    fn a_closed_surface_leaves_with_what_it_carries_and_only_if_it_was_seen_whole() {
        let ids = |before: &[Parting], here: &[Parting], leaving: &Leaving| {
            gone(before, here, leaving)
                .iter()
                .map(|parting| parting.id)
                .collect::<Vec<_>>()
        };
        let (sheet, inner, menu) = (
            parting(1, 0..20, true),
            parting(2, 4..9, true),
            parting(3, 20..30, true),
        );
        let none = Leaving::default();
        assert_eq!(ids(&[sheet.clone(), inner.clone(), menu.clone()], &[], &none), [1, 3]);
        assert_eq!(ids(&[sheet.clone(), inner, menu.clone()], &[sheet, menu], &none), [2]);
        let faded = parting(4, 0..5, false);
        assert!(ids(&[faded.clone()], &[], &none).is_empty(), "sa page s'effaçait");
        assert_eq!(ids(&[faded], &[], &Leaving::from_iter([(4, Instant::now())])), [4]);
    }

    #[test]
    fn it_fades_in_a_blink_then_is_gone() {
        assert_eq!(remains(Duration::ZERO), Some(1.0));
        assert_eq!(remains(PARTS_IN / 2), Some(0.5));
        assert_eq!(remains(PARTS_IN), None);
    }
}
