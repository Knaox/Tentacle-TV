//! La SURFACE de verre : une `div` (avec un identifiant). Son HABIT — ce qu'elle peint d'elle-même
//! (fond, liseré, ombre) et ses enfants d'habit (`habit_child`) — est le rendu sans verre.
//!
//! Verre coupé : elle se peint EXACTEMENT comme la `div` d'avant (enfants d'habit en tête), sans
//! sentinelle. Verre allumé : `Start`, l'habit, `Habit`, le contenu, `End` ; le rendu retire l'habit
//! quand la coquille pose le verre, et le dessine comme avant sinon.
use std::cell::Cell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId, InteractiveElement,
    Interactivity, IntoElement, LayoutId, ParentElement, Pixels, StatefulInteractiveElement, StyleRefinement, Styled,
    Window, div,
};

use super::habit::{self, Marker, MarkerCell, OwnHabit};
use super::sentinel::{self, Mark};
use super::{GlassRole, GlassSpec, GlassStyle, registry};
use crate::components::scroll_rows;
use crate::device;
use crate::paint::frost::{self, Grade, Plate};
use crate::theme::{self, ThemeMode};

/// `glass::surface(id, spec)` à la place de `div()` : mêmes styles, mêmes enfants, mêmes gestes.
pub fn surface(id: impl Into<ElementId>, spec: GlassSpec) -> GlassSurface {
    let id = id.into();
    let mut div = div();
    div.interactivity().element_id = Some(id.clone());
    GlassSurface {
        id,
        spec,
        div,
        habit: Vec::new(),
        content: Vec::new(),
        under: None,
        bounded: false,
    }
}

/// La surface : une `div` dont l'identifiant est posé (ses gestes à état marchent : clic,
/// défilement, survol de groupe…).
pub struct GlassSurface {
    id: ElementId,
    spec: GlassSpec,
    div: Div,
    habit: Vec<AnyElement>,
    content: Vec<AnyElement>,
    /// La matière peinte SOUS le vrai verre.
    under: Option<Plate>,
    /// Son contenu défile dans la hauteur de la fenêtre (`components::menu`).
    bounded: bool,
}

impl GlassSurface {
    /// Une surface qui s'allonge avec ses lignes ne sort jamais de la fenêtre : elles défilent.
    pub(crate) fn bounded(mut self) -> Self {
        self.bounded = true;
        self
    }

    /// Change l'identifiant (comme `div().id(…)` : une surface commune reçoit celui de sa page).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        let id = id.into();
        self.div.interactivity().element_id = Some(id.clone());
        self.id = id;
        self
    }

    /// Change la demande au verre (une barre, une surface claire…).
    pub fn glass_spec(mut self, spec: GlassSpec) -> Self {
        self.spec = spec;
        self
    }

    /// Un enfant d'HABIT (une plaque absolue, un liseré, une assise) : peint avant le contenu, et
    /// retiré quand le verre est posé.
    pub fn habit_child(mut self, child: impl IntoElement) -> Self {
        self.habit.push(child.into_any_element());
        self
    }
}

impl GlassSurface {
    /// Ses coins, et sa matière quand le vrai verre n'est pas là (`paint::frost`) : la teinte du lieu sur
    /// les couleurs de ce qui est derrière. À la place de `.rounded(…).bg(…)`.
    pub fn plate(self, radius: Pixels, grade: Grade) -> Self {
        self.plated(Plate::new(radius, grade), radius)
    }

    /// La plaque de la COLONNE : la même, et sa teinte ne saute pas quand les couleurs de l'app changent d'un coup.
    pub fn easing_plate(self, radius: Pixels, grade: Grade) -> Self {
        self.plated(Plate::new(radius, grade).easing(true), radius)
    }

    fn plated(mut self, plate: Plate, radius: Pixels) -> Self {
        self.under = Some(plate);
        // Le verre lui-même reste incolore : sa couleur est dessous.
        self.spec = self.spec.tint(gpui::rgba(0x0000_0001));
        self.spec.plated = true;
        self.habit_child(frost::plate(plate))
            .habit_child(frost::rim(radius))
            .rounded(radius)
    }
}

impl Styled for GlassSurface {
    fn style(&mut self) -> &mut StyleRefinement {
        self.div.style()
    }
}

impl ParentElement for GlassSurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl InteractiveElement for GlassSurface {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.div.interactivity()
    }
}

impl StatefulInteractiveElement for GlassSurface {}

impl IntoElement for GlassSurface {
    type Element = GlassElement;

    fn into_element(mut self) -> GlassElement {
        if self.bounded {
            self.content = vec![scroll_rows::of_menu(std::mem::take(&mut self.content)).into_any_element()];
        }
        let glass =
            (super::enabled() && !self.spec.off).then(|| (habit::take(self.div.style()), Rc::new(Cell::new(None))));
        let marker = glass
            .as_ref()
            .map(|(_, cell): &(OwnHabit, MarkerCell)| habit::habit_marker(cell.clone()));
        let child = self
            .div
            .children(self.habit)
            .children(marker)
            .children(self.content)
            .into_any_element();
        GlassElement {
            id: self.id,
            spec: self.spec,
            glass,
            child,
            under: self.under,
        }
    }
}

pub struct GlassElement {
    id: ElementId,
    spec: GlassSpec,
    glass: Option<(OwnHabit, MarkerCell)>,
    child: AnyElement,
    under: Option<Plate>,
}

impl IntoElement for GlassElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

/// L'identifiant de sentinelle d'une surface : son chemin d'identifiants, haché (24 bits, jamais 0).
fn sentinel_id(id: Option<&GlobalElementId>) -> u32 {
    let mut hasher = DefaultHasher::new();
    id.hash(&mut hasher);
    let value = (hasher.finish() & 0x00FF_FFFF) as u32;
    value.max(1)
}

impl Element for GlassElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((own, cell)) = &self.glass else {
            // Refermée, elle s'éteint au lieu de disparaître — ce que le vrai verre fait de lui-même (`shell/glass/
            // leaving.rs`). Une barre, un bouton font corps avec leur page : ils partent avec elle.
            if self.spec.role == GlassRole::Surface && !device::reduced_motion() {
                let id = u64::from(sentinel_id(id));
                window.with_scene_parting(id, bounds, |window| self.child.paint(window, cx));
            } else {
                self.child.paint(window, cx);
            }
            return;
        };
        // Là où le vrai verre trahit la couleur d'une plaque, la matière calculée reste : une plaque MINCE (la
        // colonne repliée, le bouton de retour), dont AppKit fait une autre matière ; et, en clair, une fenêtre
        // qui n'est plus active (il la grise et tache ses coins). Même couleur : le passage ne se voit pas.
        let faded = theme::mode() == ThemeMode::Light && !window.is_window_active();
        if self.under.is_some() && (faded || frost::slim(bounds)) {
            own.resolved().paint(bounds, window, cx, |_, _| {});
            self.child.paint(window, cx);
            return;
        }
        let glass = sentinel_id(id);
        let mut spec = self.spec;
        if self.under.is_some() {
            spec.style = GlassStyle::Clear;
        }
        registry::note(glass, spec);
        let style = own.resolved();
        let radius = match self.spec.radius {
            Some(radius) => gpui::px(radius)
                .min(bounds.size.height / 2.0)
                .min(bounds.size.width / 2.0),
            None => habit::radius(&style, bounds, window),
        };
        let seen = super::appear::released();
        let (opacity, appearing) = (own.opacity * seen, seen < 1.0);
        if appearing {
            window.request_animation_frame();
        }
        cell.set(Some(Marker {
            id: glass,
            bounds,
            radius,
            opacity,
            appearing,
        }));
        if let Some(under) = self.under {
            spec.backing = under.paint_under(bounds, radius, own.opacity, window, cx);
            registry::note(glass, spec);
        }
        sentinel::paint(window, Mark::Start, glass, bounds, radius, opacity, appearing);
        style.paint(bounds, window, cx, |_, _| {});
        // La `div` peint ses enfants d'habit, la sentinelle `Habit`, puis le contenu.
        self.child.paint(window, cx);
        sentinel::paint(window, Mark::End, glass, bounds, radius, opacity, appearing);
    }
}
