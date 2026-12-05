//! Le côté INTERFACE de la vidéo peinte par GPUI : l'image déposée par le fil de rendu devient une
//! `RenderImage`, peinte dans le cadre de la place de la vidéo — l'élément vient en tête de la scène
//! du lecteur : commandes, sous-titres de l'interface, chat se peignent par-dessus.
//!
//! Le réveil : une vue de GPUI mise en cache rejoue sa peinture tant qu'elle n'est pas notifiée
//! (l'hôte de page l'est). À chaque image déposée, c'est la vue qui PEINT la place (`current_view`,
//! relevée à la peinture) qui est notifiée — elle et ses parents se redessinent, rien d'autre.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use futures_channel::mpsc::UnboundedReceiver;
use futures_util::StreamExt;
use gpui::{App, Bounds, Corners, EntityId, Pixels, RenderImage, Window};
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

use super::worker::Picture;

/// Les images tenues dans l'atlas de GPUI : la peinte, et celle d'avant (la scène déjà dessinée la
/// référence encore). Partagées avec la tâche de réveil, qui les rend à l'atlas quand le fil s'arrête.
#[derive(Default)]
struct Held {
    current: Option<Arc<RenderImage>>,
    previous: Option<Arc<RenderImage>>,
}

impl Held {
    fn release(&mut self, cx: &mut App) {
        for image in [self.current.take(), self.previous.take()].into_iter().flatten() {
            cx.drop_image(image, None);
        }
    }
}

pub(super) struct Painter {
    held: Rc<RefCell<Held>>,
    /// La vue qui peint la place, notifiée à chaque image (relevée à chaque peinture).
    view: Rc<Cell<Option<EntityId>>>,
    /// Le réveil du fil de rendu, jusqu'à ce que la tâche de réveil le prenne (première peinture).
    ready: Option<UnboundedReceiver<()>>,
    /// Bancs : images peintes.
    pub(super) painted: u64,
}

impl Painter {
    pub(super) fn new(ready: UnboundedReceiver<()>) -> Self {
        Self {
            held: Rc::default(),
            view: Rc::default(),
            ready: Some(ready),
            painted: 0,
        }
    }

    /// À la peinture de la place : la nouvelle image s'il y en a une, sinon la dernière.
    pub(super) fn paint(
        &mut self,
        picture: Option<Picture>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.view.set(Some(window.current_view()));
        if let Some(ready) = self.ready.take() {
            self.listen(ready, cx);
        }
        if let Some(image) = picture.and_then(to_image) {
            let held = &mut *self.held.borrow_mut();
            // L'image d'il y a deux tours quitte l'atlas.
            if let Some(stale) = std::mem::replace(&mut held.previous, held.current.replace(image)) {
                cx.drop_image(stale, Some(window));
            }
        }
        let Some(image) = self.held.borrow().current.clone() else {
            return;
        };
        if window
            .paint_image(bounds, bounds, Corners::default(), image, 0, false)
            .is_ok()
        {
            self.painted += 1;
        }
    }

    /// La tâche de réveil : chaque dépôt du fil notifie la vue qui peint la place. Le fil arrêté (son
    /// réveil tombe), les images quittent l'atlas — détachée : elle finit seule, après la surface.
    fn listen(&self, mut ready: UnboundedReceiver<()>, cx: &mut App) {
        let (view, held) = (self.view.clone(), self.held.clone());
        cx.spawn(async move |cx| {
            while ready.next().await.is_some() {
                if let Some(view) = view.get() {
                    cx.update(|cx| cx.notify(view));
                }
            }
            cx.update(|cx| held.borrow_mut().release(cx));
        })
        .detach();
    }
}

fn to_image(picture: Picture) -> Option<Arc<RenderImage>> {
    let pixels = RgbaImage::from_raw(picture.width, picture.height, picture.pixels)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_elem(Frame::new(pixels), 1))))
}
