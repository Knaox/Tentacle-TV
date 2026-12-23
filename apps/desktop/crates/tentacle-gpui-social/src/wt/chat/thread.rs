//! LE FIL : les messages en SUITES, la marque « Nouveaux messages », l'état vide, puis « X est en train
//! d'écrire » ou « Doucement ». Il reste en bas quand un message arrive. Le même dans la salle, dans le lecteur
//! et partout ailleurs ; seuls changent son habit et sa largeur.
use gpui::{
    Animation, AnimationExt, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels,
    StatefulInteractiveElement, Styled, div, px,
};
use tentacle_client::ChatView;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::super::face_of;
use super::words::typing_text;
use super::{Chat, Skin, row};

impl Chat {
    /// Les messages, dans une boîte qui défile et prend la hauteur de son parent.
    pub(super) fn messages(
        &mut self,
        view: &ChatView,
        room: Pixels,
        skin: &Skin,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // Une ligne de plus : le fil descend au dernier message.
        if view.rows.len() != self.seen_rows {
            self.seen_rows = view.rows.len();
            self.scroll.scroll_to_bottom();
        }
        let list = div()
            .id("wt-chat-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        if view.rows.is_empty() {
            return list.child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0))
                    .px(px(24.0))
                    .text_center()
                    .text_size(px(15.0))
                    .line_height(px(22.0))
                    .text_color(skin.fg3)
                    .child(icon(Icon::ChatCircleText, px(28.0), skin.fg3))
                    .child(t!("watchTogether:chatEmpty")),
            );
        }
        // Les lignes dans UNE boîte : GPUI mesure ce qui défile du haut du premier enfant, et la marge de la
        // première ligne manquerait au bas du fil.
        let mut lines = div().flex().flex_col().pb(px(4.0));
        for line in &view.rows {
            if view.first_unread_id.as_deref() == Some(line.message.id.as_str()) {
                lines = lines.child(row::unread_mark(t!("watchTogether:chatNewDivider"), skin));
            }
            if line.is_admin {
                lines = lines.child(super::admin_note::admin_note(&line.message, skin));
                continue;
            }
            let face = face_of(&line.message.user_id, &line.message.username, cx);
            // L'arrivée d'un message : un fondu et une montée de 8 en 180 ms.
            let said = row::Line {
                message: &line.message,
                is_self: line.is_self,
                first: line.first,
                last: line.last,
                emoji_only: line.emoji_only,
            };
            lines = lines.child(row::line(&said, face, room, skin).with_animation(
                gpui::ElementId::Name(format!("wt-row-{}", line.message.id).into()),
                Animation::new(theme::DURATION_MENU_IN).with_easing(theme::ease_out()),
                |line, t| line.opacity(t).top(px(8.0 * (1.0 - t))),
            ));
        }
        list.child(lines)
    }

    /// Sous le fil : le débit refusé, ce qui attend de partir, qui écrit. Sa place est toujours tenue.
    pub(super) fn status(&self, view: &ChatView, skin: &Skin) -> Div {
        let said = if self.refused {
            Some(t!("watchTogether:chatSlowDown"))
        } else if view.held > 0 {
            Some(t!("watchTogether:chatHeld", count = view.held))
        } else {
            view.typing.as_ref().map(typing_text)
        };
        div()
            .flex_none()
            .h(px(22.0))
            .truncate()
            .text_size(px(12.5))
            .line_height(px(22.0))
            .text_color(skin.fg3)
            .children(said)
    }
}
