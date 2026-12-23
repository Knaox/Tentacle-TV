//! Les briques des personnes : l'avatar (l'initiale sur la couleur du nom, la photo par-dessus), son anneau
//! d'état, et la carte d'une invitation reçue.
use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, ParentElement, Rgba, SharedString, Styled, Window, div,
    prelude::FluentBuilder, px, size as size2,
};
use tentacle_client::{WtAvatarFace, WtInvite, WtMemberStatus};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{t, theme};

/// `#rrggbb` du moteur → couleur ; illisible : l'encre neutre.
fn hex(color: &str) -> Rgba {
    u32::from_str_radix(color.trim_start_matches('#'), 16)
        .map_or(theme::palette().fill_strong, |value| theme::hex_alpha(value, 1.0))
}

/// L'anneau d'un état — en dur : l'avatar vit aussi sur la vidéo. Rien à dire : pas d'anneau.
pub fn ring(status: WtMemberStatus) -> Option<Rgba> {
    match status {
        WtMemberStatus::Watching => Some(theme::hex(0x34D399)),
        WtMemberStatus::Buffering => Some(theme::hex(0xFBBF24)),
        WtMemberStatus::Error => Some(theme::hex(0xF87171)),
        WtMemberStatus::None | WtMemberStatus::Offline => None,
    }
}

/// L'adresse d'une photo, demandée à la taille où elle se montre : le moteur la forme pour un petit rond (64
/// pixels), floue dans un fauteuil. PUR.
fn sharp(photo: &str, size: f32) -> String {
    let wanted = if size > 32.0 { 256 } else { 64 };
    photo.replacen("maxWidth=64", &format!("maxWidth={wanted}"), 1)
}

/// Le visage d'une personne : un rond de `size`, l'initiale blanche sur la couleur du nom, la photo du compte
/// par-dessus si elle vient. L'anneau se pose DEHORS : il ne change pas la place du rond.
pub fn portrait(face: &WtAvatarFace, size: f32, ring: Option<Rgba>) -> Div {
    let width = (size * 0.04).clamp(2.0, 3.5);
    div()
        .relative()
        .size(px(size))
        .flex_none()
        .children(ring.map(|color| {
            div()
                .absolute()
                .inset(px(-width - 1.5))
                .rounded(theme::RADIUS_PILL)
                .border(px(width))
                .border_color(color)
        }))
        .child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(hex(face.color))
                .text_size(px(size * 0.42))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::hex(0xFFFFFF))
                .child(face.initial.clone()),
        )
        .when_some(face.photo.as_deref(), |round, photo| {
            let photo = sharp(photo, size);
            round.child(
                div().absolute().inset_0().child(
                    ImageBox::new(SharedString::from(photo.clone()), Some(photo))
                        .display_size(size2(px(size), px(size)))
                        .rounded(px(size / 2.0))
                        .placeholder(Placeholder::None),
                ),
            )
        })
}

/// « Malo vous invite à regarder Sprite Fright ».
fn said(invite: &WtInvite) -> String {
    match &invite.item_name {
        Some(title) => t!(
            "watchTogether:invitedByWithItem",
            name = invite.from_username.clone(),
            title = title.clone()
        ),
        None => t!("watchTogether:invitedBy", name = invite.from_username.clone()),
    }
}

/// Une invitation reçue : qui, quoi, « Accepter », « Refuser ». `respond(accepter)` répond.
pub fn invite<F>(place: &str, invite: &WtInvite, busy: bool, respond: impl Fn(bool) -> F) -> Div
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let button = |key: &str, label: String, variant| {
        Button::new(
            ElementId::Name(format!("{place}-{key}-{}", invite.invite_id).into()),
            label,
        )
        .variant(variant)
        .disabled(busy)
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(14.0))
        .child(portrait(&WtAvatarFace::of(&invite.from_username), 46.0, None))
        .child(
            div()
                .min_w(px(180.0))
                .flex_1()
                .text_size(px(16.0))
                .line_height(px(22.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(theme::palette().text_primary)
                .child(said(invite)),
        )
        .child(
            div()
                .flex()
                .gap(px(8.0))
                .child(button("accept", t!("watchTogether:accept"), ButtonVariant::Play).on_click(respond(true)))
                .child(button("decline", t!("watchTogether:decline"), ButtonVariant::Soft).on_click(respond(false))),
        )
}

#[cfg(test)]
mod tests {
    use super::sharp;

    #[test]
    fn a_seat_asks_for_a_sharp_face_and_a_chip_for_a_small_one() {
        let url = "http://j/Users/u/Images/Primary?maxWidth=64&quality=90&tag=t";
        assert_eq!(sharp(url, 28.0), url);
        assert_eq!(sharp(url, 86.0), url.replace("=64", "=256"));
    }
}
