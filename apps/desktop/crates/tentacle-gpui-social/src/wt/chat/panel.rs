//! LE PANNEAU qui flotte (`.side`) : qui est là en tête — les visages, leurs noms —, le fil, puis de quoi répondre.
//! Sur la vidéo, la matière des panneaux du lecteur (`chrome/panel.rs` › `surface`) : un vrai verre sombre quand il
//! est allumé, une encre dense sinon. Il se déplace par son en-tête et se redimensionne par son coin.
use gpui::{
    Animation, AnimationExt, Context, CursorStyle, Div, Entity, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Rgba, Styled, Window, div, prelude::*, px,
};
use tentacle_client::ChatView;
use tentacle_gpui_kit::components::{InputState, Titled as _};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::paint::frost::{self, Grade};
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::super::rows::{portrait, ring};
use super::super::{page, seat_view};
use super::placement::GrabKind;
use super::{Chat, Skin};

const RADIUS: f32 = 22.0;
const PAD: f32 = 16.0;
/// Les visages en tête ; au-delà, leur compte.
const FACES: usize = 3;
const FACE: f32 = 34.0;

fn surface(skin: &Skin) -> GlassSurface {
    if !skin.on_video {
        return glass::surface("wt-chat-panel", GlassSpec::surface().radius(RADIUS)).plate(px(RADIUS), Grade::Deep);
    }
    // Comme les panneaux du lecteur : dans le verre, le graphite un peu plus qu'à demi.
    let tint = Rgba {
        a: 0.58,
        ..skin.surface
    };
    glass::surface("wt-chat-panel", GlassSpec::surface().radius(RADIUS).dark().tint(tint))
        .rounded(px(RADIUS))
        .bg(skin.surface)
        .habit_child(frost::rim(px(RADIUS)))
}

/// Ceux qui sont là, sans moi : « Malo », « Malo et Inès », « Malo, Inès et 3 autres ». PUR.
pub(super) fn names(others: &[String]) -> Option<String> {
    Some(match others {
        [] => return None,
        [one] => one.clone(),
        [a, b] => t!("watchTogether:chatTwo", a = a.clone(), b = b.clone()),
        [a, b, rest @ ..] => {
            t!(
                "watchTogether:chatMany",
                a = a.clone(),
                b = b.clone(),
                count = rest.len()
            )
        }
    })
}

impl Chat {
    /// Un bouton rond de l'en-tête.
    fn head_button(id: &'static str, said: String, sign: Icon, skin: &Skin) -> gpui::Stateful<Div> {
        let fill = skin.fill_hover;
        div()
            .id(id)
            .children(bench::probe(id))
            .title(said)
            .size(px(32.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .hover(move |style| style.bg(fill))
            .child(icon(sign, px(16.0), skin.fg2))
    }

    /// Qui est là, « Aller à la salle » et « Réduire ».
    fn head(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let view = seat_view(cx);
        let count = view
            .as_ref()
            .and_then(|view| Some(view.room.as_ref()?.members.len()))
            .unwrap_or(0);
        let people = view
            .iter()
            .flat_map(|view| view.member_rows.iter().zip(&view.member_faces));
        let others: Vec<_> = people.filter(|(row, _)| !row.is_self).collect();
        let who: Vec<String> = others.iter().map(|(row, _)| row.member.username.clone()).collect();
        let faces: Vec<Div> = others
            .iter()
            .take(FACES)
            .enumerate()
            .map(|(rank, (row, face))| {
                let away = row.status == tentacle_client::WtMemberStatus::Offline;
                div()
                    .when(rank > 0, |face| face.ml(px(-10.0)))
                    .child(portrait(face, FACE, ring(row.status)).opacity(if away { 0.5 } else { 1.0 }))
            })
            .collect();
        let title = names(&who).unwrap_or_else(|| t!("watchTogether:yourGroup"));
        let line = if count > 0 {
            t!("watchTogether:chatInGroup", count = count)
        } else {
            t!("watchTogether:chatTitle")
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(2.0))
            .mb(px(6.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(px(11.0))
                    .cursor(CursorStyle::OpenHand)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|chat, event: &MouseDownEvent, _, cx| chat.grab(GrabKind::Move, false, event, cx)),
                    )
                    .min_h(px(40.0))
                    .when(!faces.is_empty(), |head| {
                        head.child(div().flex_none().flex().children(faces))
                    })
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(15.0))
                                    .line_height(px(20.0))
                                    .font_weight(theme::WEIGHT_650)
                                    .text_color(skin.fg)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.5))
                                    .line_height(px(17.0))
                                    .text_color(skin.fg3)
                                    .child(line),
                            ),
                    ),
            )
            .when(!skin.on_video, |head| {
                head.child(
                    Self::head_button("wt-chat-hall", t!("watchTogether:chatToHall"), Icon::UsersThree, skin)
                        .on_click(|_, _, cx| page::open(cx)),
                )
            })
            .child(
                Self::head_button(
                    "wt-chat-collapse",
                    t!("watchTogether:chatCollapse"),
                    Icon::CaretDownBold,
                    skin,
                )
                .mr(px(-6.0))
                .on_click(cx.listener(|chat, _, _, cx| chat.set_open(false, cx))),
            )
    }

    pub(super) fn panel(
        &mut self,
        view: &ChatView,
        skin: &Skin,
        draft: &Entity<InputState>,
        picker: Option<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let size = self.place.size;
        let list = self.messages(view, size.width - px(PAD * 2.0), skin, window, cx);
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

#[cfg(test)]
mod tests {
    use super::names;

    #[test]
    fn the_head_names_two_people_and_counts_the_others() {
        let who = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
        assert_eq!(names(&[]), None);
        assert_eq!(names(&who(&["Malo"])).as_deref(), Some("Malo"));
        let many = names(&who(&["Malo", "Inès", "Théo", "Jo"])).unwrap();
        assert!(
            many.contains("Malo") && many.contains("Inès") && many.contains('2'),
            "{many}"
        );
    }
}
