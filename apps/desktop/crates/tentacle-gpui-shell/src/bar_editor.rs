//! « Personnaliser la colonne » (`NavBarEditorPanel.tsx`) : deux listes — ce qui est DANS la colonne, dans
//! son ordre (glisser la ligne, ou ↑ ↓ ; retirer), et ce qui n'y est pas, rangé sous « Autres » (l'y
//! remettre), pages des extensions comprises. Aucun « Enregistrer » : chaque geste change aussitôt la vraie
//! colonne, juste à côté (`column/gestures.rs`).
//!
//! Une VUE à elle : la ligne qu'on tient y bouge à chaque image (`bar_editor_lift.rs`) sans que la colonne
//! se redessine. Le panneau reste où il s'est ouvert, quoi qu'il arrive à la colonne : la ligne qu'on
//! vient de changer ne part pas sous la souris.
use std::cell::Cell;
use std::time::Instant;

use gpui::{
    App, AppContext, Context, DispatchPhase, Entity, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, ScrollHandle,
    Subscription, WeakEntity, Window, canvas, div, point, prelude::*, px,
};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::motion::spring::Clock;
use tentacle_gpui_kit::theme::{self, Scope};
use tentacle_gpui_kit::{bar, bench, device};

use crate::bar_editor_lift::{Shuffle, height};
use crate::column::arrange::{Kind, kind_of, page_key};
use crate::column::{Column, entries_of};

/// Ce que le panneau montre autour de ses listes : son en-tête, son pied.
pub(crate) const CHROME: f32 = 160.0;
/// L'air au-dessus et au-dessous des listes.
pub(crate) const PAD: f32 = 12.0;
/// Le bord des listes où une ligne tenue les fait défiler, et leur vitesse au ras du bord (par seconde).
const EDGE: f32 = 48.0;
const SCROLL: f32 = 640.0;
/// En deçà, un appui n'est pas encore un glisser.
const SLOP: f32 = 3.0;

/// Une destination, telle que l'éditeur la montre.
pub(crate) struct Entry {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) glyph: Icon,
    /// `kindLibrary`, `kindList`, `kindExtension` ; rien pour l'accueil et « Pour vous ».
    pub(crate) kind: Option<&'static str>,
}

/// Tout ce qui peut être dans la colonne.
fn entries(column: &Column, cx: &App) -> Vec<Entry> {
    let Some(view) = column.view() else {
        return Vec::new();
    };
    // Une bibliothèque sans titre à lire ne s'épingle pas.
    let empty = |key: &str| {
        let mut libraries = view.libraries.iter();
        libraries.any(|library| library.key == key && !library.watchable)
    };
    let known = entries_of(view).into_iter().filter(|(key, _)| !empty(key));
    let known = known.map(|(key, entry)| Entry {
        kind: match key.as_str() {
            "watchlist" | "favorites" => Some("nav:kindList"),
            _ if kind_of(&key) == Kind::Library => Some("nav:kindLibrary"),
            _ => None,
        },
        key,
        label: entry.label.to_string(),
        glyph: entry.icon,
    });
    let pages = bar::pages(cx).into_iter().filter(|page| page.pinnable);
    let pages = pages.map(|page| Entry {
        key: page_key(&page.key),
        label: page.label.to_string(),
        glyph: page.icon,
        kind: Some("nav:kindExtension"),
    });
    known.chain(pages).collect()
}

pub(crate) struct Editor {
    pub(crate) column: WeakEntity<Column>,
    pub(crate) shuffle: Shuffle,
    /// La ligne sous un appui qui n'est pas encore un glisser.
    pressed: Option<(String, Point<Pixels>)>,
    /// La hauteur de la souris dans la fenêtre.
    pointer: Pixels,
    pub(crate) scroll: ScrollHandle,
    clock: Clock,
    /// Où le panneau s'est ouvert ; `None` : pas encore dessiné.
    at: Cell<Option<Pixels>>,
    rows: usize,
    _column: Subscription,
}

impl Editor {
    pub(crate) fn of(column: &Entity<Column>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self {
            column: column.downgrade(),
            shuffle: Shuffle::default(),
            pressed: None,
            pointer: px(0.0),
            scroll: ScrollHandle::new(),
            clock: Clock::new(),
            at: Cell::new(None),
            rows: 0,
            _column: cx.observe(column, |_, _, cx| cx.notify()),
        })
    }

    /// Le panneau s'ouvre : ses lignes naissent à leur place, sa liste en haut. `rows` : ce qu'il montrera.
    pub(crate) fn opened(&mut self, column: &Column, cx: &App) {
        self.shuffle = Shuffle::default();
        self.pressed = None;
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        self.at.set(None);
        self.rows = entries(column, cx).len();
    }

    /// Le haut du panneau : à la hauteur de son bouton, remonté s'il ne tient pas au-dessus de `bottom`.
    pub(crate) fn top(&self, button: Pixels, bottom: Pixels) -> Pixels {
        let at = self.at.get().unwrap_or(button);
        self.at.set(Some(at));
        let tallest = px(CHROME + 2.0 * PAD + height(self.rows, 0));
        at.min(bottom - tallest).max(px(PAD))
    }

    /// La ligne qu'on tient revient à sa place ; faux si on n'en tenait pas.
    pub(crate) fn let_go(&mut self, cx: &mut Context<Self>) -> bool {
        self.pressed = None;
        cx.notify();
        self.shuffle.cancel()
    }

    pub(crate) fn press(&mut self, key: String, at: Point<Pixels>) {
        self.pressed = Some((key, at));
        self.pointer = at.y;
    }

    /// Une hauteur de la fenêtre, dans les listes.
    fn within(&self, y: Pixels) -> f32 {
        f32::from(y - self.scroll.bounds().top() - self.scroll.offset().y) - PAD
    }

    fn moved(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.pressed.is_none() && self.shuffle.held().is_none() {
            return;
        }
        // Lâchée hors de la fenêtre : le relâché n'est pas venu, elle se pose où on la voyait.
        if !event.dragging() {
            self.released(cx);
            return;
        }
        self.pointer = event.position.y;
        if let Some((key, from)) = &self.pressed {
            let slid = event.position - *from;
            if slid.x.abs().max(slid.y.abs()) < px(SLOP) {
                return;
            }
            let start = self.within(from.y);
            self.shuffle.grab(&key.clone(), start);
            self.pressed = None;
        }
        self.shuffle.drag(self.within(self.pointer));
        cx.notify();
    }

    fn released(&mut self, cx: &mut Context<Self>) {
        self.pressed = None;
        if self.shuffle.held().is_none() {
            return;
        }
        if let Some(order) = self.shuffle.drop() {
            self.column.update(cx, |column, cx| column.reorder(order, cx)).ok();
        }
        cx.notify();
    }

    /// Une image du mouvement : les listes défilent sous une ligne tenue à leur bord, puis tout avance.
    fn advance(&mut self, window: &mut Window) {
        let step = self.clock.tick(Instant::now());
        let mut moving = false;
        if self.shuffle.held().is_some() {
            let bounds = self.scroll.bounds();
            let above = f32::from(bounds.top() - self.pointer) + EDGE;
            let below = f32::from(self.pointer - bounds.bottom()) + EDGE;
            let push = (below.clamp(0.0, EDGE) - above.clamp(0.0, EDGE)) / EDGE;
            let (from, most) = (self.scroll.offset(), self.scroll.max_offset().y);
            let to = (from.y - px(push * SCROLL * step)).clamp(-most, px(0.0));
            if to != from.y {
                self.scroll.set_offset(point(from.x, to));
                self.shuffle.drag(self.within(self.pointer));
                moving = true;
            }
        }
        moving |= self.shuffle.step(step, device::reduced_motion());
        if moving {
            window.request_animation_frame();
        } else {
            self.clock = Clock::new();
        }
    }

    /// La souris, partout dans la fenêtre : la ligne tenue la suit hors du panneau.
    pub(crate) fn watch(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let me = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |_, (), window: &mut Window, _| {
                let moved = me.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        moved.update(cx, |editor, cx| editor.moved(event, cx)).ok();
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        me.update(cx, |editor, cx| editor.released(cx)).ok();
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(column) = self.column.upgrade() else {
            return div().into_any_element();
        };
        let entries = entries(column.read(cx), cx);
        let mut keys = column.read(cx).keys(cx);
        keys.retain(|key| entries.iter().any(|entry| entry.key == *key));
        let shelf = entries.iter().map(|entry| entry.key.clone());
        let shelf = shelf.filter(|key| !keys.contains(key)).collect();
        // Les repères de banc de lignes qui n'ont plus ces boutons s'en vont.
        bench::forget("nav-editor-");
        self.rows = entries.len();
        self.shuffle.sync(keys, shelf);
        self.advance(window);
        // Posé sur la page, il prend SES couleurs, pas celles de la colonne qui le porte.
        theme::scoped(Scope::Page, || self.panel(&entries, window, cx)).into_any_element()
    }
}
