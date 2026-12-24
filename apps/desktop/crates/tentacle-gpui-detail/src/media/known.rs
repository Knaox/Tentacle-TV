//! CE QU'ON SAIT DÉJÀ d'une fiche, avant qu'elle ne réponde : son titre et ses couleurs, que la carte cliquée porte
//! (`arrival::hand_over`), à la place où ils seront. La réponse arrivée, le titre GLISSE jusqu'à sa place exacte — son
//! résumé, sa phrase d'accroche décident de combien de lignes il y a dessous —, le reste monte autour de lui, et son
//! image, plus lourde, se fond derrière dès qu'elle est décodée. La scène est sombre d'emblée, dans les deux schémas :
//! elle ne change pas de couleurs sous le texte quand l'image arrive.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, Context, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    Window, canvas, div, point, prelude::*, px,
};
use tentacle_gpui_kit::theme::{Scope, film, scoped};
use tentacle_gpui_kit::{comeback, device, theme};

use super::geometry::{Geometry, PAD_LEFT};
use super::{MediaPage, title};

/// Ce qu'une fiche a d'ordinaire sous son titre : les faits, deux lignes de résumé, les gestes, la marge.
const BELOW: f32 = 210.0;

/// L'image de la scène : attendue sous les yeux, elle se fond ; déjà là, elle est posée.
#[derive(Default)]
pub struct LateImage(Cell<Late>);

#[derive(Clone, Copy, Default)]
enum Late {
    #[default]
    Never,
    Awaited,
    Since(Instant),
}

impl LateImage {
    /// Un voyage l'amène, déjà peinte (`shell/voyage`) : elle ne se fond pas une seconde fois.
    pub fn posed(&self) {
        self.0.set(Late::Never);
    }

    /// Ce qu'on voit d'elle à cette image ; vrai tant qu'elle se fond.
    pub fn opacity(&self, ready: bool) -> (f32, bool) {
        match (self.0.get(), ready) {
            (Late::Never | Late::Awaited, false) => {
                self.0.set(Late::Awaited);
                (0.0, false)
            }
            (Late::Awaited, true) => {
                self.0.set(Late::Since(Instant::now()));
                (0.0, true)
            }
            (Late::Since(at), _) => {
                let t = at.elapsed().as_secs_f32() / theme::DURATION_CARD.as_secs_f32();
                ((theme::ease_out_css())(t.min(1.0)), t < 1.0)
            }
            (Late::Never, true) => (1.0, false),
        }
    }
}

/// Où le titre connu s'est montré, et son glissement vers sa vraie place.
#[derive(Clone, Default)]
pub struct KnownTitle(Rc<Cell<Known>>);

#[derive(Clone, Copy, Default)]
enum Known {
    #[default]
    Never,
    /// Son haut, dans la fenêtre.
    Shown(f32),
    /// Parti de cet écart, à cet instant.
    Gliding(f32, Instant),
    Settled,
}

impl KnownTitle {
    /// Le titre s'est montré avant sa fiche : il n'entre pas une seconde fois.
    pub fn shown(&self) -> bool {
        !matches!(self.0.get(), Known::Never)
    }

    /// Ce qui reste à parcourir, le haut de sa vraie place connu ; vrai tant qu'il glisse.
    fn offset(&self, top: f32) -> (f32, bool) {
        if let Known::Shown(from) = self.0.get() {
            self.0.set(Known::Gliding(from - top, Instant::now()));
        }
        let Known::Gliding(from, since) = self.0.get() else {
            return (0.0, false);
        };
        let t = since.elapsed().as_secs_f32() / theme::DURATION_BASE.as_secs_f32();
        if t >= 1.0 || device::reduced_motion() {
            self.0.set(Known::Settled);
            return (0.0, false);
        }
        (from * (1.0 - (theme::ease_out())(t)), true)
    }
}

impl MediaPage {
    /// Le logo de ce titre, si la carte l'avait.
    pub(super) fn card_logo(&self) -> Option<&str> {
        let card = self.handed.as_ref().filter(|card| card.item.id == self.item_id)?;
        (card.logo_url.as_deref()).filter(|url| title::is_of(url, &self.item_id))
    }

    /// La fiche qui n'a pas encore répondu : le titre de la carte, dans ses couleurs.
    pub(super) fn waiting(&mut self, geometry: &Geometry, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let card = self.handed.as_ref().filter(|card| card.item.id == self.item_id);
        if let Some(card) = card {
            film::show_any(&[card.banner_halo_url.as_deref(), card.poster_url.as_deref()], cx);
            comeback::name(card.item.name.clone(), cx);
        }
        let name = card.map(|card| card.item.name.clone());
        let logo = self.card_logo().map(str::to_owned);
        let known = self.known.clone();
        scoped(Scope::Dark, || {
            let told = canvas(
                |_, _, _| (),
                move |bounds, (), _, _| known.0.set(Known::Shown(bounds.top().into())),
            );
            super::stage::placeholder(geometry)
                .relative()
                .child(super::stage::ground(geometry))
                .children(name.map(|name| {
                    div()
                        .absolute()
                        .left(px(PAD_LEFT))
                        .bottom(px(BELOW))
                        .child(told.absolute().size_full())
                        .child(title::title(&name, logo.as_deref(), title::room(geometry), window))
                }))
        })
        .into_any_element()
    }
}

/// Le titre de la fiche, qui rejoint sa place depuis celle où il s'est montré.
pub fn joining(known: &KnownTitle, title: AnyElement) -> Joining {
    Joining {
        known: known.clone(),
        title,
    }
}

pub struct Joining {
    known: KnownTitle,
    title: AnyElement,
}

impl IntoElement for Joining {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Joining {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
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
    ) -> (LayoutId, ()) {
        (self.title.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let (left, gliding) = self.known.offset(bounds.top().into());
        if gliding {
            window.request_animation_frame();
        }
        window.with_element_offset(point(px(0.0), px(left)), |window| self.title.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.title.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_already_there_does_not_fade_in() {
        assert_eq!(LateImage::default().opacity(true), (1.0, false));
        let late = LateImage::default();
        assert_eq!(late.opacity(false), (0.0, false));
        assert_eq!(late.opacity(true), (0.0, true), "attendue sous les yeux, elle se fond");
        late.0.set(Late::Since(Instant::now() - theme::DURATION_CARD));
        assert_eq!(late.opacity(true), (1.0, false));
    }

    #[test]
    fn a_title_shown_before_its_page_glides_to_its_place_once() {
        let known = KnownTitle::default();
        assert!(!known.shown());
        assert_eq!(
            known.offset(500.0),
            (0.0, false),
            "jamais montré avant : à sa place d'emblée"
        );
        known.0.set(Known::Shown(540.0));
        let (left, gliding) = known.offset(500.0);
        assert!(gliding && left > 30.0, "il part d'où on l'a vu : {left}");
        known.0.set(Known::Gliding(40.0, Instant::now() - theme::DURATION_BASE));
        assert_eq!(known.offset(500.0), (0.0, false));
        assert!(known.shown(), "il n'entre pas une seconde fois");
    }
}
