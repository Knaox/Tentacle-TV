//! Le PANNEAU (`ChatPanel`, `ChatMessages`, `chatThread.css`) : l'en-tête (titre, membres,
//! « Réduire »), le fil en SUITES — avatar, nom et heure sur le premier message d'une suite, les
//! siens à droite, coins refermés entre deux bulles d'une suite, emojis seuls en grand —, la marque
//! « Nouveaux messages », l'état vide, puis « X est en train d'écrire » ou « Doucement ».
use gpui::{
    Animation, AnimationExt, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use tentacle_client::{ChatView, WtAvatarFace};
use tentacle_gpui_kit::components::InputState;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::words::{clock, typing_text};
use super::{Chat, Skin};
use tentacle_gpui_kit::components::Titled as _;

/// L'avatar d'un membre dans le fil : 28, l'initiale sur la couleur du nom.
fn avatar(name: &str) -> Div {
    let face = WtAvatarFace::of(name);
    let color = u32::from_str_radix(face.color.trim_start_matches('#'), 16).unwrap_or(0x7C3AED);
    div()
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(theme::hex_alpha(color, 1.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex_alpha(0xFFFFFF, 1.0))
        .child(face.initial)
}

impl Chat {
    pub(super) fn panel(
        &mut self,
        view: &ChatView,
        skin: &Skin,
        draft: &Entity<InputState>,
        picker: Option<Div>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // Une ligne de plus : le fil descend au dernier message.
        if view.rows.len() != self.seen_rows {
            self.seen_rows = view.rows.len();
            self.scroll.scroll_to_bottom();
        }
        // Le nombre de membres du groupe, lu dans la séance (`room.members`).
        let members = cx
            .try_global::<super::super::SeatHandle>()
            .and_then(|seat| {
                seat.0
                    .read(cx)
                    .view
                    .as_ref()?
                    .room
                    .as_ref()
                    .map(|room| room.members.len())
            })
            .unwrap_or(0);
        let head = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .py(px(8.0))
            .pr(px(8.0))
            .pl(px(16.0))
            .border_b_1()
            .border_color(skin.line)
            .child(
                // L'en-tête se saisit pour déplacer le chat (ses boutons restent des boutons).
                div()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor(gpui::CursorStyle::OpenHand)
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|chat, event: &gpui::MouseDownEvent, _, cx| {
                            chat.grab(super::placement::GrabKind::Move, false, event, cx)
                        }),
                    )
                    .font_family(theme::FONT_DISPLAY)
                    .text_size(px(15.0))
                    .font_weight(FontWeight(650.0))
                    .text_color(skin.fg)
                    .child(icon(Icon::ChatCircleText, px(20.0), skin.fg2))
                    .child(div().truncate().child(t!("watchTogether:chatTitle")))
                    // Qui est là (`wtc-head__count`) : 12 / 500, encre discrète ; 0 : rien.
                    .children((members > 0).then(|| {
                        div()
                            .flex_none()
                            .font_family(theme::FONT_TEXT)
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(skin.fg3)
                            .child(t!("watchTogether:membersCount", count = members))
                    })),
            )
            .child(
                div()
                    .id("wt-chat-collapse")
                    .title(t!("watchTogether:chatCollapse"))
                    .size(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .cursor_pointer()
                    .hover({
                        let fill = skin.fill_hover;
                        move |style| style.bg(fill)
                    })
                    .child(icon(Icon::CaretDownBold, px(16.0), skin.fg2))
                    .on_click(cx.listener(|chat, _, _, cx| chat.set_open(false, cx))),
            );
        let mut list = div()
            .id("wt-chat-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .pt(px(4.0))
            .px(px(12.0))
            .pb(px(8.0));
        if view.rows.is_empty() {
            list = list.child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .px(px(24.0))
                    .text_center()
                    .text_size(px(13.0))
                    .line_height(px(18.2))
                    .text_color(skin.fg3)
                    .child(icon(Icon::ChatCircleText, px(28.0), skin.fg3).opacity(0.7))
                    .child(t!("watchTogether:chatEmpty")),
            );
        }
        for row in &view.rows {
            if view.first_unread_id.as_deref() == Some(row.message.id.as_str()) {
                list = list.child(
                    div()
                        .mt(px(12.0))
                        .mx(px(4.0))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight(650.0))
                        .text_color(skin.accent)
                        .child(div().flex_1().h(px(1.0)).bg(skin.accent).opacity(0.35))
                        .child(t!("watchTogether:chatNewDivider").to_uppercase())
                        .child(div().flex_1().h(px(1.0)).bg(skin.accent).opacity(0.35)),
                );
            }
            if row.is_admin {
                list = list.child(super::admin_note::admin_note(&row.message, skin));
                continue;
            }
            let message = &row.message;
            let time = clock(message.at);
            let corner = |first_or_last: bool| px(if first_or_last { 18.0 } else { 6.0 });
            let mut bubble = div()
                .max_w_full()
                .text_color(skin.fg)
                .rounded(px(18.0))
                .child(message.text.clone());
            bubble = if row.emoji_only {
                bubble.py(px(2.0)).px(px(4.0)).text_size(px(32.0)).line_height(px(36.8))
            } else if row.is_self {
                bubble
                    .py(px(7.0))
                    .px(px(12.0))
                    .text_size(px(14.0))
                    .line_height(px(19.3))
                    .bg(skin.bubble_self)
                    .rounded_tr(corner(row.first))
                    .rounded_br(corner(row.last))
            } else {
                bubble
                    .py(px(7.0))
                    .px(px(12.0))
                    .text_size(px(14.0))
                    .line_height(px(19.3))
                    .bg(skin.bubble)
                    .rounded_tl(corner(row.first))
                    .rounded_bl(corner(row.last))
            };
            let meta = row.first.then(|| {
                div()
                    .mx(px(4.0))
                    .mb(px(3.0))
                    .flex()
                    .items_baseline()
                    .gap(px(6.0))
                    .text_size(px(12.0))
                    .line_height(px(15.6))
                    .when(!row.is_self, |meta| {
                        meta.child(
                            div()
                                .truncate()
                                .font_weight(FontWeight(650.0))
                                .text_color(skin.accent)
                                .child(message.username.clone()),
                        )
                    })
                    .child(div().flex_none().text_color(skin.fg3).child(time.clone()))
            });
            let line = div()
                .relative()
                .flex()
                .gap(px(8.0))
                .mt(px(if row.first { 12.0 } else { 2.0 }))
                .when(row.is_self, |line| line.flex_row_reverse())
                .when(!row.is_self, |line| {
                    line.child(
                        div()
                            .w(px(28.0))
                            .flex_none()
                            .when(row.first, |slot| slot.child(avatar(&message.username))),
                    )
                })
                .child(
                    div()
                        .min_w_0()
                        .max_w((self.place.size.width - px(24.0)) * 0.82)
                        .flex()
                        .flex_col()
                        .when(row.is_self, |body| body.items_end())
                        .when(!row.is_self, |body| body.items_start())
                        .children(meta)
                        .child(bubble),
                );
            // L'arrivée d'un message (`wtc-row--in`) : un fondu et une montée de 8 en 180 ms.
            list = list.child(line.with_animation(
                gpui::ElementId::Name(format!("wt-row-{}", message.id).into()),
                Animation::new(theme::DURATION_MENU_IN).with_easing(theme::ease_out()),
                |line, t| line.opacity(t).top(px(8.0 * (1.0 - t))),
            ));
        }
        let status = if self.refused {
            Some(t!("watchTogether:chatSlowDown"))
        } else if view.held > 0 {
            // Au-delà du débit, le moteur retient réactions et GIF : il le dit, sobrement.
            Some(t!("watchTogether:chatHeld", count = view.held))
        } else {
            view.typing.as_ref().map(typing_text)
        };
        let typing = div()
            .flex_none()
            .h(px(20.0))
            .px(px(16.0))
            .text_size(px(12.0))
            .text_color(skin.fg3)
            .children(status);
        div()
            .id("wt-chat-panel")
            .occlude()
            .relative()
            .w(self.place.size.width)
            .h(self.place.size.height)
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(theme::RADIUS_2XL)
            .bg(skin.surface)
            .shadow(skin.shadow())
            .children(tentacle_gpui_kit::bench::probe("wt-chat-panel"))
            .child(head)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(list)
                    .child(typing)
                    .children(picker),
            )
            .child(self.composer(view, skin, draft, cx))
            .child(self.resize_handle(cx))
            .with_animation(
                "wt-chat-panel-in",
                Animation::new(theme::DURATION_MENU_IN).with_easing(theme::ease_out()),
                |panel, t| panel.opacity(t),
            )
            .into_any_element()
    }
}
