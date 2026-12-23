//! LE PANNEAU qui flotte (`.side`) : qui est là en tête — les visages, « 4 dans le groupe » —, le fil, puis de
//! quoi répondre. Sur la vidéo, du graphite : un vrai verre sombre quand il est allumé, une encre dense sinon.
//! Il se déplace par son en-tête et se redimensionne par son coin.
use gpui::{
    Animation, AnimationExt, Context, CursorStyle, Div, Entity, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Rgba, Styled, div, prelude::*, px,
};
use tentacle_client::ChatView;
use tentacle_gpui_kit::components::{InputState, Titled as _};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::paint::frost::{self, Grade};
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::super::rows::{portrait, ring};
use super::super::seat_view;
use super::placement::GrabKind;
use super::{Chat, Skin};

const RADIUS: f32 = 22.0;
const PAD: f32 = 18.0;
/// Les visages en tête ; au-delà, le compte suffit.
const FACES: usize = 5;

fn surface(skin: &Skin) -> GlassSurface {
    if !skin.on_video {
        return glass::surface("wt-chat-panel", GlassSpec::surface().radius(RADIUS)).plate(px(RADIUS), Grade::Deep);
    }
    // Comme les panneaux du lecteur : dans le verre, le graphite à demi.
    let tint = Rgba { a: 0.5, ..skin.surface };
    glass::surface("wt-chat-panel", GlassSpec::surface().radius(RADIUS).dark().tint(tint))
        .rounded(px(RADIUS))
        .bg(skin.surface)
        .habit_child(frost::rim(px(RADIUS)))
}

impl Chat {
    /// Qui est là, et « Réduire ».
    fn head(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let view = seat_view(cx);
        let count = view
            .as_ref()
            .and_then(|view| Some(view.room.as_ref()?.members.len()))
            .unwrap_or(0);
        let faces = view
            .iter()
            .flat_map(|view| view.member_rows.iter().zip(&view.member_faces));
        let others = faces.filter(|(row, _)| !row.is_self).take(FACES);
        let others: Vec<Div> = others
            .map(|(row, face)| portrait(face, 32.0, ring(row.status)))
            .collect();
        let fill = skin.fill_hover;
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .mb(px(8.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor(CursorStyle::OpenHand)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|chat, event: &MouseDownEvent, _, cx| chat.grab(GrabKind::Move, false, event, cx)),
                    )
                    .min_h(px(32.0))
                    .children(others)
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_right()
                            .text_size(px(14.0))
                            .text_color(skin.fg3)
                            .child(if count > 0 {
                                t!("watchTogether:chatInGroup", count = count)
                            } else {
                                t!("watchTogether:chatTitle")
                            }),
                    ),
            )
            .child(
                div()
                    .id("wt-chat-collapse")
                    .children(bench::probe("wt-chat-collapse"))
                    .title(t!("watchTogether:chatCollapse"))
                    .size(px(32.0))
                    .mr(px(-8.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .cursor_pointer()
                    .hover(move |style| style.bg(fill))
                    .child(icon(Icon::CaretDownBold, px(15.0), skin.fg2))
                    .on_click(cx.listener(|chat, _, _, cx| chat.set_open(false, cx))),
            )
    }

    pub(super) fn panel(
        &mut self,
        view: &ChatView,
        skin: &Skin,
        draft: &Entity<InputState>,
        picker: Option<Div>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let size = self.place.size;
        let list = self.messages(view, size.width - px(PAD * 2.0), skin, cx);
        surface(skin)
            .occlude()
            .relative()
            .w(size.width)
            .h(size.height)
            .p(px(PAD))
            .flex()
            .flex_col()
            .overflow_hidden()
            .shadow(skin.shadow())
            .text_color(skin.fg)
            .children(bench::probe("wt-chat-panel"))
            .child(self.head(skin, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(list)
                    .child(self.status(view, skin))
                    .children(picker),
            )
            .child(self.composer(view, skin, draft, cx))
            .child(self.resize_handle(cx))
            .with_animation(
                "wt-chat-panel-in",
                Animation::new(theme::DURATION_MENU_IN).with_easing(theme::ease_out()),
                |panel, t| panel.opacity(t),
            )
    }
}
