//! La case d'extension ENVELOPPÉE de son aperçu — ce que le volet d'une vue pose autour de la case
//! dont l'élément porte `subject` : la session (gardée tant que la case est dessinée), l'écoute du
//! pointeur sur toute la case (survol, mouvements, molette), la case cachée sous la mini-carte
//! montrée (`data-vgp-concealed` de l'extension sous CEF), et, posée sur l'image, la vue de la session (son
//! ancre, son image fixe, sa mini-carte).
use gpui::{
    AnyElement, App, ElementId, HoverListenerMode, IntoElement, MouseMoveEvent, Pixels, RenderOnce, ScrollEvent, Size,
    Window, canvas, div, prelude::*, size,
};
use tentacle_client::PreviewShape;

use super::session::{Ceiling, MiniContent, PreviewSession};
use super::title::TitleRef;

/// Une case et son aperçu.
#[derive(IntoElement)]
pub struct PreviewCard {
    id: ElementId,
    key: String,
    title: TitleRef,
    shape: PreviewShape,
    frame: Size<Pixels>,
    rail: Option<String>,
    ceiling: Option<Ceiling>,
    zones_key: Option<String>,
    card: AnyElement,
    content: MiniContent,
}

impl PreviewCard {
    /// `id` : l'identité de la case dans son volet (la session lui est gardée) ; `key` : son nom
    /// dans la trace et au banc (`card.<clé>.mini`) ; `frame` : la taille de son image, posée en
    /// haut de la case ; `card` : la case telle que le volet la dessine.
    pub fn new(
        id: impl Into<ElementId>,
        key: String,
        title: TitleRef,
        frame: (f32, f32),
        card: AnyElement,
        content: MiniContent,
    ) -> Self {
        Self {
            id: id.into(),
            key,
            title,
            shape: PreviewShape::Poster,
            frame: size(gpui::px(frame.0), gpui::px(frame.1)),
            rail: None,
            ceiling: None,
            zones_key: None,
            card,
            content,
        }
    }

    /// Une vignette 16:9 (la mini-carte part d'elle ; une affiche sinon).
    pub fn landscape(mut self, landscape: bool) -> Self {
        if landscape {
            self.shape = PreviewShape::Landscape;
        }
        self
    }

    /// La clé sous laquelle son plateau relève ses zones de commande (`controls::control_zone`),
    /// quand ce n'est pas `key` (la case ne connaît que son identité).
    pub fn controls(mut self, key: impl Into<String>) -> Self {
        self.zones_key = Some(key.into());
        self
    }

    /// Sa rangée (son nœud dans la vue) : ses voisines s'écartent pour la mini-carte. Sans elle,
    /// une grille : la mini-carte passe au-dessus.
    pub fn rail(mut self, rail: Option<String>) -> Self {
        self.rail = rail;
        self
    }

    /// Le bas d'une barre accrochée de la page (relevé par l'hôte) : la mini-carte d'une case sous
    /// elle ne monte pas dessus.
    pub fn ceiling(mut self, ceiling: Option<Ceiling>) -> Self {
        self.ceiling = ceiling;
        self
    }
}

impl RenderOnce for PreviewCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (key, title, shape, rail) = (self.key, self.title, self.shape, self.rail);
        let session = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            PreviewSession::new(key, title, shape, rail, cx)
        });
        let frame = self.frame;
        let (concealed, bounds, (left, right)) = session.update(cx, |session, _| {
            session.frame = frame;
            session.content = Some(self.content);
            if let Some(zones_key) = self.zones_key.filter(|wanted| *wanted != session.zones_key) {
                super::super::controls::forget(&session.zones_key, &session.controls);
                session.controls = super::super::controls::zones_of(&zones_key);
                session.zones_key = zones_key;
            }
            // Le plateau relève ses zones à la peinture qui suit : un plateau plus dessiné n'en a plus.
            session.controls.set([None; 2]);
            session.ceiling = self.ceiling;
            (session.concealed(), session.card_bounds.clone(), session.room())
        });
        // La place de la case entière, relevée à chaque peinture.
        let probe = canvas(
            move |area, _, _| bounds.set(Some((area, std::time::Instant::now()))),
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let (on_hover, on_move, on_wheel) = (session.clone(), session.clone(), session.clone());
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .w(frame.width)
            // Ouverte dans une rangée : la place de sa mini-carte de chaque côté (`rail.rs`).
            .ml(gpui::px(left))
            .mr(gpui::px(right))
            // Le survol tient malgré une touche (la référence ne le retire jamais au clavier).
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered: &bool, window, cx| {
                let hovered = *hovered;
                on_hover.update(cx, |session, cx| session.hover_changed(false, hovered, window, cx));
            })
            .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                let position = event.position;
                on_move.update(cx, |session, cx| {
                    let hovered = session.card_hover || session.mini_hover;
                    if crate::cards::pointer::hover_returns(event, hovered, window, cx) {
                        session.hover_changed(false, true, window, cx);
                    }
                    session.pointer_moved(position, cx)
                });
            })
            .on_scroll(move |event: &ScrollEvent, _, cx| {
                let position = event.position;
                on_wheel.update(cx, |session, cx| session.wheel_turned(position, cx));
            })
            .child(probe)
            // Cachée sous la mini-carte opaque (sa légende comprise), rendue à sa sortie.
            .child(div().opacity(if concealed { 0.0 } else { 1.0 }).child(self.card))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(frame.width)
                    .h(frame.height)
                    .child(session),
            )
    }
}
