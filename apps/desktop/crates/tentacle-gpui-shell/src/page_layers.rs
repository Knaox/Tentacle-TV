//! Les CALQUES de la racine : la place de la page (`page::Place`), la page elle-même, la colonne — chacun
//! en vue mise en cache, avec ses images à lui.
use gpui::{AnyView, App, Div, Entity, Pixels, Point, StyleRefinement, Window, div, point, prelude::*, px};
use tentacle_gpui_kit::page::{self, COLUMN_INSET, COLUMN_THIN, COLUMN_WIDTH, Place};
use tentacle_gpui_kit::route::Chrome;
use tentacle_gpui_kit::{images, theme};

use crate::column::{self, Column};
use crate::page_host::PageHost;

/// La largeur de la colonne à cet instant.
fn column_width() -> f32 {
    if column::thin() { COLUMN_THIN } else { COLUMN_WIDTH }
}

/// Ce qui entoure la page sous cet habillage. `own_scroll` : elle défile dans SON cadre (une page
/// d'extension) et n'a pas de gouttière. `bleeds` : elle va bord à bord (`page::claim_bleed`).
pub(crate) fn place_for(chrome: Chrome, own_scroll: bool, bleeds: bool, window: &Window) -> Place {
    let gutter = px(if own_scroll { 0.0 } else { page::SCROLLBAR_WIDTH });
    match chrome {
        Chrome::Shell => Place {
            left: px(COLUMN_INSET + column_width()),
            top: px(0.0),
            right: gutter,
        },
        // Sans colonne, les feux ont leur bandeau — sauf en plein écran, où ils n'y sont plus, et sur une
        // page bord à bord, qui leur laisse elle-même leur place (`page::lights`).
        Chrome::Bare => Place {
            left: px(0.0),
            top: if bleeds || window.is_fullscreen() {
                px(0.0)
            } else {
                theme::BAND_HEIGHT
            },
            right: gutter,
        },
        Chrome::Stage => Place::default(),
    }
}

/// Où se posent les feux de macOS : dans la colonne ; repliée, serrés dans sa largeur ; sans elle, dans
/// le bandeau.
pub(crate) fn lights_at(chrome: Chrome) -> Point<Pixels> {
    match (chrome, column::thin()) {
        (Chrome::Shell, false) => point(px(26.0), px(24.0)),
        // macOS 26 : trois ronds de 14, tous les 23 — 60 dans une colonne de 64.
        (Chrome::Shell, true) => point(px(12.0), px(22.0)),
        _ => point(px(16.0), px(13.0)),
    }
}

/// Une page dans son calque (voir `PageHost` : cache de vue, cache des images).
pub(crate) struct PageLayer<'a> {
    pub host: &'a Entity<PageHost>,
    pub cached: bool,
    pub place: Place,
    /// Elle passe SOUS la colonne et la barre de défilement (`page::claim_bleed`).
    pub bleeds: bool,
    /// La scène du lecteur : du graphite neutre, jamais les couleurs du thème.
    pub video: bool,
    /// Une page quittée : elle ne parle plus pour l'app.
    pub left: bool,
    /// Sa plaque, posée SOUS elle le temps d'un fondu.
    pub backdrop: Option<Div>,
}

impl PageLayer<'_> {
    pub fn build(self) -> Div {
        let left = self.left;
        let host = || PageHost::element(self.host, self.cached);
        let (place, bleeds) = (self.place, self.bleeds);
        let page = move || {
            if left {
                theme::silent(place, bleeds, host).into_any_element()
            } else {
                host()
            }
        };
        div()
            .absolute()
            .top(self.place.top)
            .left(if self.bleeds { px(0.0) } else { self.place.left })
            .bottom_0()
            .right(if self.bleeds { px(0.0) } else { self.place.right })
            .children(self.backdrop)
            .child(if self.video {
                theme::scoped(theme::Scope::Video, page).into_any_element()
            } else {
                page()
            })
            // Ses images à elle : rien de ce qui suit ne lui est compté (I-6).
            .child(images::release())
    }
}

/// La colonne, à 10 du bord, aux couleurs du THÈME — en vue mise en cache, sauf quand elle s'efface
/// avec la page quittée.
pub(crate) fn column_layer(column: &Entity<Column>, cached: bool) -> Div {
    let view: AnyView = column.clone().into();
    let content = move || {
        if cached {
            view.cached(StyleRefinement::default().size_full()).into_any_element()
        } else {
            view.into_any_element()
        }
    };
    div()
        .absolute()
        .top(px(COLUMN_INSET))
        .left(px(COLUMN_INSET))
        .bottom(px(COLUMN_INSET))
        .w(px(column::seen_width()))
        .child(theme::scoped(theme::Scope::Frame, content))
        .child(images::release())
}

/// La poignée de la fenêtre au-dessus d'une page sans bandeau (macOS) : le haut de la page se TIRE pour
/// déplacer la fenêtre, comme une barre de titre — sans prendre les clics de ce qui passe dessous.
pub(crate) fn window_grip(_: &App) -> Option<Div> {
    const HEIGHT: f32 = 28.0;
    /// En deçà, un clic ; au-delà, un déplacement.
    const SLOP: f32 = 4.0;
    cfg!(target_os = "macos").then(|| {
        let pressed = std::rc::Rc::new(std::cell::Cell::new(None::<Point<Pixels>>));
        let (down, up, drag) = (pressed.clone(), pressed.clone(), pressed);
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(HEIGHT))
            .on_mouse_down(gpui::MouseButton::Left, move |event, window, _| {
                if event.click_count == 2 {
                    window.titlebar_double_click();
                } else {
                    down.set(Some(event.position));
                }
            })
            .on_mouse_up(gpui::MouseButton::Left, move |_, _, _| up.set(None))
            .on_mouse_move(move |event, window, _| {
                let Some(from) = drag.get().filter(|_| event.dragging()) else {
                    return;
                };
                let moved = (event.position.x - from.x).abs().max((event.position.y - from.y).abs());
                if moved > px(SLOP) {
                    drag.set(None);
                    window.start_window_move();
                }
            })
    })
}
