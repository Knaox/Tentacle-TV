//! Le PLATEAU du survol d'une case : le voile qui assombrit l'image par le bas, puis ses gestes —
//! l'action principale en tête, un bouton rond par geste qui a une icône (son libellé en infobulle,
//! l'anneau quand il est en vol), et le menu « ⋯ » pour ceux qui n'en ont pas. Monté au survol
//! seulement.
use gpui::{AnyElement, Context, Div, div, linear_color_stop, linear_gradient, prelude::*, px};
use tentacle_client::{ViewAction, ViewGridItem};
use tentacle_gpui_kit::cards::markers::ON_MEDIA_PILL;
use tentacle_gpui_kit::components::{ButtonSize, tip};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon};

use super::buttons::label_of;
use super::card::WHITE;
use crate::act::run_key;
use crate::look;
use crate::pane::Pane;
use crate::parts::spinner;

impl Pane {
    /// Un bouton rond du plateau : l'icône du geste, son libellé en infobulle, l'anneau s'il est en vol.
    fn tray_button(&mut self, scope: &str, action: &ViewAction, glyph: Icon, cx: &mut Context<Self>) -> AnyElement {
        let id = look::id(scope, &format!("tray-{}", action.id));
        let ring = look::id(scope, &format!("tray-{}-ring", action.id));
        let busy = self.running.contains(&run_key(scope, &action.id));
        let (action_owned, scope_owned) = (action.clone(), scope.to_owned());
        let round = div()
            .id(id)
            .flex_none()
            .size(px(34.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(ON_MEDIA_PILL)
            .tooltip(tip(label_of(action, None)));
        if busy {
            return round.child(spinner(ring, 16.0, WHITE)).into_any_element();
        }
        round
            .child(icon(glyph, px(17.0), WHITE))
            .when(action.disabled, |round| round.opacity(0.4))
            .when(!action.disabled, |round| {
                round
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::hex_alpha(0x0B0B0C, 0.9)))
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        cx.stop_propagation();
                        pane.act(&action_owned, &scope_owned, Default::default(), None, cx);
                    }))
            })
            .into_any_element()
    }

    /// Le plateau du survol : le voile par le bas, l'action principale puis les gestes.
    pub(super) fn tray(
        &mut self,
        scope: &str,
        item: &ViewGridItem,
        lift: f32,
        radius: gpui::Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
        let mut row = div().flex().flex_wrap().items_center().justify_center().gap(px(6.0));
        // L'action principale : le PREMIER bouton, avec ses mots (« Demander », « Regarder »).
        if let Some(primary) = &item.primary {
            row = row.child(self.action_button_sized(primary, scope, ButtonSize::Small, cx));
        }
        let mut plain = Vec::new();
        for action in &item.actions {
            match look::action_glyph(action) {
                Some(glyph) => row = row.child(self.tray_button(scope, action, glyph, cx)),
                None => plain.push(action.clone()),
            }
        }
        // Les gestes sans icône : le menu « ⋯ ».
        row = row.children(self.action_menu(&plain, scope, cx));
        div()
            .absolute()
            .inset_0()
            .rounded(radius)
            .bg(linear_gradient(180.0, stop(0.0, 0.35), stop(0.82, 1.0)))
            .flex()
            .flex_col()
            .justify_end()
            .child(div().w_full().px(px(8.0)).pb(px(10.0 + lift)).child(row))
    }
}
