//! CE QUI RESTE SOUS LA MAIN : un titre touché dans la scène (« vu ») ne s'en va pas tant que le pointeur est sur
//! elle. « Il doit pas disparaître du carrousel tant que je suis toujours sur le bouton » (Damien, 24/12) : un
//! second clic l'annule. La main partie, le titre se replie dans la bande et la scène fond vers son voisin.
use std::time::{Duration, Instant};

use gpui::{Bounds, Context, MouseMoveEvent, Pixels, Point};
use tentacle_gpui_kit::motion::billboard::timing::fade;
use tentacle_gpui_kit::{device, theme};

use super::Scene;
use super::layout::Layout;
use super::title::{SceneTitle, SceneTitles};

/// Le temps laissé à la main pour passer des boutons à la bande, ou revenir.
const GRACE: Duration = Duration::from_millis(350);
/// Une vignette qui s'en va.
const FOLD: Duration = Duration::from_millis(360);

/// Ce qui tient la bande : son survol, son menu, un titre touché que la main n'a pas quitté.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Keeping {
    pub strip: bool,
    pub menu: bool,
    pub touched: bool,
}

/// Ce qu'un mouvement du pointeur décide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Move {
    /// Rien à lâcher, ou la main est toujours là.
    Stay,
    /// La main est partie : lâcher, le temps de grâce passé.
    Leave,
}

impl Keeping {
    pub fn holds(self) -> bool {
        self.strip || self.menu || self.touched
    }

    /// `inside` : le pointeur est sur la scène (ses mots, ses boutons, sa bande).
    pub fn moved(self, inside: bool) -> Move {
        if self.touched && !inside && !self.menu {
            Move::Leave
        } else {
            Move::Stay
        }
    }
}

/// Une vignette partie, le temps qu'elle se replie.
pub(super) struct Folding {
    pub title: SceneTitle,
    /// Son rang dans la bande.
    pub at: usize,
    since: Instant,
}

impl Folding {
    /// 0 : entière ; 1 : partie.
    pub fn progress(&self) -> f32 {
        theme::ease_out()((self.since.elapsed().as_secs_f32() / FOLD.as_secs_f32()).min(1.0))
    }

    pub fn opacity(&self) -> f32 {
        1.0 - fade(self.since.elapsed(), FOLD.mul_f32(0.7))
    }
}

/// Les titres que la bande a perdus, à leur rang ; rien quand elle a changé du tout au tout (une autre source,
/// un autre compte). PUR.
fn departed(before: &[SceneTitle], after: &[SceneTitle]) -> Vec<(usize, SceneTitle)> {
    let stays = |title: &SceneTitle| after.iter().any(|other| other.id == title.id);
    if !before.iter().any(stays) {
        return Vec::new();
    }
    let gone = before.iter().enumerate().filter(|(_, title)| !stays(title));
    gone.map(|(at, title)| (at, title.clone())).collect()
}

/// Où va la scène quand son titre s'en va : au suivant de la bande, sinon au précédent. PUR.
fn neighbour(before: &SceneTitles, after: &SceneTitles, gone: &str) -> Option<String> {
    let at = before.strip.iter().position(|title| title.id == gone)?;
    let (left, right) = before.strip.split_at(at);
    let mut beside = right.iter().skip(1).chain(left.iter().rev());
    beside
        .find(|title| after.find(&title.id).is_some())
        .map(|title| title.id.clone())
}

impl Scene {
    /// La bande suit ses données, ou garde sa photographie.
    pub(super) fn rehold(&mut self, cx: &mut Context<Self>) {
        let held = self.keeping.holds();
        if let Some((resume, _)) = &self.resume {
            resume.update(cx, |resume, cx| resume.hold(held, cx));
        }
    }

    /// Un état vient de changer d'un clic : son titre ne bouge plus tant que la main est là.
    pub(super) fn touch(&mut self, cx: &mut Context<Self>) {
        self.keeping.touched = true;
        self.release = None;
        self.rehold(cx);
    }

    /// Le pointeur a bougé dans la fenêtre.
    pub(super) fn follow_hand(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        self.wake(cx);
        let inside = self.hands.get().is_some_and(|zone| contains(zone, event.position));
        match self.keeping.moved(inside) {
            Move::Stay => self.release = None,
            Move::Leave if self.release.is_some() => {}
            Move::Leave => {
                self.release = Some(cx.spawn(async move |scene, cx| {
                    cx.background_executor().timer(GRACE).await;
                    let _ = scene.update(cx, |scene, cx| {
                        scene.release = None;
                        scene.keeping.touched = false;
                        scene.rehold(cx);
                        cx.notify();
                    });
                }));
            }
        }
    }

    /// Les titres ont changé : ceux qui s'en vont se replient, et la scène, si c'était le sien, va au voisin.
    pub(super) fn part(&mut self, before: &SceneTitles) {
        if !device::reduced_motion() && !before.strip.is_empty() {
            let since = Instant::now();
            let gone = departed(&before.strip, &self.titles.strip).into_iter();
            self.folding
                .extend(gone.map(|(at, title)| Folding { title, at, since }));
        }
        let Some(shown) = self.shown.clone().filter(|id| self.titles.find(id).is_none()) else {
            return;
        };
        if let Some(next) = neighbour(before, &self.titles, &shown) {
            self.turn_to(next);
        }
    }

    /// Les vignettes repliées ne se dessinent plus ; rend vrai tant qu'il en reste une en route.
    pub(super) fn fold(&mut self) -> bool {
        self.folding.retain(|folding| folding.since.elapsed() < FOLD);
        !self.folding.is_empty()
    }

    /// Les mesures pendant qu'une vignette se replie : les autres grandissent avec elle, sans saut.
    pub(super) fn folded(&self, before: Layout, after: Layout) -> Layout {
        let progress = self.folding.iter().map(Folding::progress).fold(1.0, f32::min);
        Layout {
            thumb: before.thumb + (after.thumb - before.thumb) * progress,
            ..after
        }
    }
}

fn contains(zone: Bounds<Pixels>, at: Point<Pixels>) -> bool {
    zone.contains(&at)
}

#[cfg(test)]
mod tests {
    use super::super::title::tests::{card, slide};
    use super::*;

    fn titles(ids: &[&str]) -> SceneTitles {
        let cards: Vec<_> = ids.iter().map(|id| card(id, "Movie", 1)).collect();
        SceneTitles::of(&cards, &[], true, |_| None)
    }

    #[test]
    fn a_touched_title_stays_while_the_hand_is_on_the_scene_or_in_its_menu() {
        let touched = Keeping {
            touched: true,
            ..Keeping::default()
        };
        assert!(touched.holds());
        assert_eq!(touched.moved(true), Move::Stay);
        assert_eq!(touched.moved(false), Move::Leave);
        // Le menu ouvert descend sous la bande : la main y est encore chez elle.
        assert_eq!(Keeping { menu: true, ..touched }.moved(false), Move::Stay);
        // Rien de touché : traverser la page ne lâche ni ne tient rien.
        assert!(!Keeping::default().holds());
        assert_eq!(Keeping::default().moved(false), Move::Stay);
    }

    #[test]
    fn the_scene_goes_to_the_next_title_then_to_the_one_before() {
        let before = titles(&["a", "b", "c"]);
        let go = |after: &[&str], gone: &str| neighbour(&before, &titles(after), gone);
        assert_eq!(go(&["a", "c"], "b").as_deref(), Some("c"));
        assert_eq!(go(&["a", "b"], "c").as_deref(), Some("b"));
        assert_eq!(go(&["a"], "b").as_deref(), Some("a"));
        // La dernière reprise partie : le bandeau dira quoi montrer.
        assert_eq!(go(&[], "b"), None);
    }

    #[test]
    fn only_what_left_folds_and_a_new_strip_does_not() {
        let before = titles(&["a", "b", "c"]);
        let gone = |after: &[&str]| -> Vec<(usize, String)> {
            let after = titles(after);
            let gone = departed(&before.strip, &after.strip).into_iter();
            gone.map(|(at, title)| (at, title.id)).collect()
        };
        assert_eq!(gone(&["a", "c"]), [(1, "b".to_owned())]);
        assert!(gone(&["a", "b", "c", "d"]).is_empty());
        assert!(gone(&["x", "y"]).is_empty());
        // Les reprises finies, la bande passe aux titres du bandeau : rien ne se replie.
        let slides = SceneTitles::of(&[], &[slide("x"), slide("y")], true, |_| None);
        assert!(departed(&before.strip, &slides.strip).is_empty());
    }
}
