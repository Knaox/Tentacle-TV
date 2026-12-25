//! TENTACLE (retouche n° 6) : LE DÉPLACEMENT VIVANT — un sous-arbre porte une clé ; où il se MONTRE (décalé, à
//! l'échelle, fondu, découvert en partie) se lit dans une table au moment où il entre dans la scène, même quand sa vue
//! se rejoue du cache. Bouger, c'est changer une ligne de la table et redemander une image : aucune vue ne se
//! reconstruit, ni celle qui bouge, ni sa page. C'est ce que fait un compositeur (`transform`, `opacity`, `clip-path`).
//!
//! La découpe de ses parents ne bouge pas avec lui (une affiche qui vole reste dans sa page), les siennes si. La mise
//! en page et la souris n'en savent rien. Ils s'emboîtent, et se composent avec l'échelle et le fondu d'une page
//! entière (retouches n° 1 et 4).
use std::cell::RefCell;
use std::rc::Rc;

use collections::FxHashMap;

use super::{PaintOperation, Primitive, Scene, SceneFade, SceneMarks, SceneZoom};
use crate::{Bounds, Pixels, Point, ScaledPixels, point};

/// Où et comment se montre ce qui porte une clé. `default()` : tel quel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneMove {
    /// Le décalage.
    pub shift: Point<Pixels>,
    /// L'échelle, autour de `pivot` (une part de sa boîte : `0.5, 0.5`, son milieu).
    pub scale: f32,
    /// Le point qui ne bouge pas quand elle change.
    pub pivot: Point<f32>,
    /// De 0 (peint, pas montré) à 1.
    pub opacity: f32,
    /// Ce qui en est caché, en parts de sa boîte : en haut, à droite, en bas, à gauche (`clip-path: inset()`).
    /// `None` : rien, ombres comprises.
    pub inset: Option<[f32; 4]>,
    /// Les bords de ses aplats, rentrés d'autant de parts de sa boîte (négatif : ils en sortent), dans le même ordre :
    /// une pastille s'étire, une barre pousse, coins ronds gardés. Textes et images n'en savent rien.
    pub edges: Option<[f32; 4]>,
    /// Ce qu'on voit des verres natifs qu'il contient (`SceneMarks`) ; `None` : ils y restent entiers.
    pub marks: Option<SceneMarks>,
}

impl Default for SceneMove {
    fn default() -> Self {
        Self {
            shift: Point::default(),
            scale: 1.0,
            pivot: point(0.5, 0.5),
            opacity: 1.0,
            inset: None,
            edges: None,
            marks: None,
        }
    }
}

/// Les places de l'instant, par clé ; à l'échelle de l'écran.
#[derive(Default)]
pub(crate) struct LiveMoves {
    pub(crate) table: FxHashMap<u64, SceneMove>,
    pub(crate) scale_factor: f32,
}

pub(crate) type SharedMoves = Rc<RefCell<LiveMoves>>;

/// Ce qui est vrai à l'intérieur d'un déplacement, ses parents comptés.
#[derive(Clone, Copy)]
pub(super) struct Moving {
    pub(super) zoom: SceneZoom<ScaledPixels>,
    opacity: f32,
    marks: Option<SceneMarks>,
    /// Les bords des aplats, en pixels de l'écran : ce qui s'ajoute en haut, à droite, en bas, à gauche.
    edges: Option<[ScaledPixels; 4]>,
}

const FAR: f32 = 1.0e9;

fn everywhere() -> Bounds<ScaledPixels> {
    let corner = |at: f32| point(ScaledPixels(at), ScaledPixels(at));
    Bounds::from_corners(corner(-FAR), corner(FAR))
}

/// Ce qu'on voit d'une boîte dont ces parts sont cachées. PUR.
fn uncovered(bounds: Bounds<ScaledPixels>, [top, right, bottom, left]: [f32; 4]) -> Bounds<ScaledPixels> {
    let (width, height) = (bounds.size.width, bounds.size.height);
    Bounds::from_corners(
        point(bounds.left() + width * left, bounds.top() + height * top),
        point(
            (bounds.right() - width * right).max(bounds.left() + width * left),
            (bounds.bottom() - height * bottom).max(bounds.top() + height * top),
        ),
    )
}

impl Moving {
    /// Un déplacement de plus, à l'intérieur de `outer`, vu à travers `clip` (dans le repère de `outer`). PUR.
    fn inside(
        outer: Option<Self>,
        clip: Option<Bounds<ScaledPixels>>,
        bounds: Bounds<ScaledPixels>,
        to: &SceneMove,
        scale_factor: f32,
    ) -> Self {
        let outer = outer.unwrap_or(Self {
            zoom: SceneZoom {
                factor: 1.0,
                offset: Point::default(),
                clip: everywhere(),
                hidden: false,
            },
            opacity: 1.0,
            marks: None,
            edges: None,
        });
        let still = |from: ScaledPixels, side: ScaledPixels, part: f32| (from + side * part) * (1.0 - to.scale);
        let offset = point(
            still(bounds.origin.x, bounds.size.width, to.pivot.x) + to.shift.x.scale(scale_factor),
            still(bounds.origin.y, bounds.size.height, to.pivot.y) + to.shift.y.scale(scale_factor),
        );
        let k = outer.zoom.factor;
        Self {
            zoom: SceneZoom {
                factor: k * to.scale,
                offset: point(
                    offset.x * k + outer.zoom.offset.x,
                    offset.y * k + outer.zoom.offset.y,
                ),
                clip: clip.map_or(outer.zoom.clip, |clip| {
                    outer.zoom.bounds(clip).intersect(&outer.zoom.clip)
                }),
                hidden: false,
            },
            opacity: outer.opacity * to.opacity,
            marks: to.marks.or(outer.marks),
            edges: to.edges.map(|[top, right, bottom, left]| {
                let (width, height) = (bounds.size.width, bounds.size.height);
                [height * top, width * -right, height * -bottom, width * left]
            }),
        }
    }

    /// Retouche n° 8 : rien n'y est déplacé, ni réduit, ni fondu.
    pub(super) fn rests(&self) -> bool {
        self.opacity >= 1.0 && self.zoom.factor == 1.0 && self.zoom.offset == Point::default()
    }

    /// Les bords d'un aplat, déplacés ; il peut ne plus rien en rester, jamais moins.
    fn reshape(&self, bounds: &mut Bounds<ScaledPixels>) {
        if let Some([top, right, bottom, left]) = self.edges {
            let from = point(bounds.left() + left, bounds.top() + top);
            let to = point(bounds.right() + right, bounds.bottom() + bottom);
            *bounds = Bounds::from_corners(from, point(to.x.max(from.x), to.y.max(from.y)));
        }
    }

    /// Le fondu à appliquer, celui de la page compté.
    pub(super) fn fade(&self, page: Option<SceneFade>) -> Option<SceneFade> {
        if self.opacity >= 1.0 && self.marks.is_none() {
            return page;
        }
        Some(SceneFade {
            opacity: self.opacity * page.map_or(1.0, |page| page.opacity),
            marks: page.and_then(|page| page.marks).or(self.marks),
        })
    }
}

impl Scene {
    /// Ce qui suit porte cette clé. `bounds` : sa boîte ; `within` : ce que ses parents en laissent voir.
    pub(crate) fn push_move(&mut self, id: u64, bounds: Bounds<ScaledPixels>, within: Bounds<ScaledPixels>) {
        self.open_parting(); // Retouche n° 8.
        self.paint_operations.push(PaintOperation::StartMove(id, bounds, within));
        let moves = self.moves.borrow();
        let to = moves.table.get(&id).copied().unwrap_or_default();
        let clip = self.carry_clip(within);
        let outer = self.moving.last().copied();
        let inner = Moving::inside(outer, Some(clip), bounds, &to, moves.scale_factor);
        drop(moves);
        self.moving.push(inner);
        self.carry.push(to.inset.map_or(everywhere(), |inset| uncovered(bounds, inset)));
    }

    pub(crate) fn pop_move(&mut self) {
        self.moving.pop();
        self.carry.pop();
        self.paint_operations.push(PaintOperation::EndMove);
        self.close_parting(); // Retouche n° 8.
    }

    /// Où se voit cette boîte, tous les déplacements comptés.
    pub(super) fn moved_bounds(&self, bounds: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
        self.moving
            .last()
            .map_or(bounds, |moving| moving.zoom.bounds(bounds).intersect(&moving.zoom.clip))
    }

    pub(super) fn move_primitive(&self, primitive: &mut Primitive) {
        if let Some(moving) = self.moving.last() {
            if let Primitive::Quad(quad) = &mut *primitive {
                moving.reshape(&mut quad.bounds);
                // Un aplat plus étroit que ses coins : ils se resserrent avec lui.
                let most = quad.bounds.size.width.min(quad.bounds.size.height) * 0.5;
                quad.corner_radii = quad.corner_radii.map(|radius| (*radius).min(most));
            }
            moving.zoom.apply(primitive);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{px, size};

    fn boxed(x: f32, y: f32, w: f32, h: f32) -> Bounds<ScaledPixels> {
        Bounds::new(
            point(ScaledPixels(x), ScaledPixels(y)),
            size(ScaledPixels(w), ScaledPixels(h)),
        )
    }

    #[test]
    fn at_rest_nothing_changes() {
        let at = boxed(100.0, 200.0, 160.0, 240.0);
        let moving = Moving::inside(None, Some(boxed(0.0, 0.0, 900.0, 900.0)), at, &SceneMove::default(), 2.0);
        assert_eq!(moving.zoom.bounds(at), at);
        assert_eq!(moving.zoom.clip, boxed(0.0, 0.0, 900.0, 900.0));
        assert_eq!(moving.fade(None), None);
    }

    #[test]
    fn it_grows_around_its_middle_and_its_parents_still_clip_it() {
        let at = boxed(100.0, 100.0, 100.0, 100.0);
        let page = boxed(0.0, 0.0, 300.0, 210.0);
        let to = SceneMove {
            shift: point(px(10.0), px(0.0)),
            scale: 2.0,
            ..SceneMove::default()
        };
        let moving = Moving::inside(None, Some(page), at, &to, 2.0);
        assert_eq!(moving.zoom.bounds(at), boxed(70.0, 50.0, 200.0, 200.0), "10 points : 20 pixels");
        assert_eq!(moving.zoom.clip, page);
    }

    #[test]
    fn one_inside_the_other_they_add_up() {
        let (card, picture) = (boxed(100.0, 100.0, 100.0, 100.0), boxed(100.0, 100.0, 50.0, 50.0));
        let grown = SceneMove {
            scale: 2.0,
            pivot: point(0.0, 0.0),
            opacity: 0.5,
            ..SceneMove::default()
        };
        let pushed = SceneMove {
            shift: point(px(5.0), px(0.0)),
            opacity: 0.5,
            ..SceneMove::default()
        };
        let outer = Moving::inside(None, None, card, &grown, 1.0);
        let inner = Moving::inside(Some(outer), None, picture, &pushed, 1.0);
        assert_eq!(inner.zoom.bounds(picture), boxed(110.0, 100.0, 100.0, 100.0));
        assert_eq!(inner.fade(None).map(|fade| fade.opacity), Some(0.25));
    }

    #[test]
    fn a_pill_stretches_between_two_places() {
        let at = boxed(0.0, 100.0, 80.0, 20.0);
        let to = SceneMove {
            edges: Some([-2.0, 0.0, 0.5, 0.0]),
            ..SceneMove::default()
        };
        let mut shape = at;
        Moving::inside(None, None, at, &to, 1.0).reshape(&mut shape);
        assert_eq!(shape, boxed(0.0, 60.0, 80.0, 50.0));
    }

    #[test]
    fn what_is_hidden_is_a_part_of_its_box() {
        let at = boxed(10.0, 10.0, 200.0, 20.0);
        assert_eq!(uncovered(at, [0.0, 0.25, 0.0, 0.0]), boxed(10.0, 10.0, 150.0, 20.0));
        assert_eq!(uncovered(at, [0.0, 0.9, 0.0, 0.9]).size.width, ScaledPixels(0.0));
    }
}
