//! LE CLIC DROIT sur une vignette de la bande : Ma liste, favori, vu — les entrées, l'ordre et les mots du
//! menu des cartes (`cards::context_menu`).
use gpui::{Anchor, AnyElement, App, Context, MouseDownEvent, Pixels, Point, Subscription, div, point, prelude::*, px};
use tentacle_client::CARD_STATUS_ORDER;
use tentacle_gpui_kit::cards::tray::{slot, toggle_glyph, toggle_label_key};
use tentacle_gpui_kit::components::{MenuItem, floating, menu};
use tentacle_gpui_kit::{comeback, i18n, theme};

use super::Scene;

pub struct StripMenu {
    id: String,
    at: Point<Pixels>,
    _escape: Subscription,
}

impl Scene {
    pub(super) fn open_menu(&mut self, id: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let scene = cx.entity().downgrade();
        let escape = App::intercept_keystrokes(cx, move |event, _, cx| {
            if event.keystroke.key == "escape" {
                let _ = scene.update(cx, |scene, cx| scene.close_menu(cx));
                comeback::escape_spent();
            }
        });
        self.menu = Some(StripMenu {
            id: id.to_owned(),
            at,
            _escape: escape,
        });
        self.keeping.menu = true;
        self.rehold(cx);
        cx.notify();
    }

    fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            self.keeping.menu = false;
            self.rehold(cx);
            cx.notify();
        }
    }

    pub(super) fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let open = self.menu.as_ref()?;
        let title = self.titles.find(&open.id)?;
        let (p, states) = (theme::palette(), self.states_of(title));
        let rows = CARD_STATUS_ORDER.into_iter().map(|kind| {
            let active = states[slot(kind)];
            let id = title.id.clone();
            MenuItem::new(
                gpui::SharedString::from(format!("scene-menu.{}", kind.as_str())),
                i18n::tr(toggle_label_key(kind, active)),
            )
            .icon(toggle_glyph(kind, active))
            .icon_ink(if active { p.accent } else { p.text_tertiary })
            .strong(active)
            .on_click(cx.listener(move |scene, _: &gpui::ClickEvent, _, cx| {
                cx.stop_propagation();
                // D'abord l'état : le menu fermé, le titre touché tient encore.
                scene.toggle(&id, kind, cx);
                scene.close_menu(cx);
            }))
        });
        let panel = div().child(menu().min_w(px(240.0)).children(rows));
        let close = cx.listener(|scene: &mut Self, _: &MouseDownEvent, _, cx| scene.close_menu(cx));
        Some(
            floating(
                "scene-menu",
                Anchor::TopLeft,
                open.at + point(px(0.0), px(2.0)),
                panel,
                close,
            )
            .into_any_element(),
        )
    }
}
