//! Les GESTES d'un profil de la Famille en direct (`family/direct/sheet.rs`, dans l'ordre de sa
//! fiche) : son code PIN (un invité), « Parent » et « Peut créer des invités » (un membre),
//! retirer ou supprimer — sous sa ligne, comme ceux de la famille du serveur.
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::{DirectFamilyGesture, DirectFamilyIntent, DirectFamilyTile, FamilyMemberRights};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Switch};
use tentacle_gpui_kit::{Icon, t, theme};

use super::family_direct::{DirectFamilyPane, FamilyTarget};
use super::family_direct_view::caption;

/// Un interrupteur et son libellé (Parent, « Peut créer des invités »).
fn switch_line(id: String, label: String, on: bool, busy: bool, flip: impl Fn(bool, &mut gpui::App) + 'static) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_size(px(13.0))
        .text_color(theme::palette().text_secondary)
        .child(
            Switch::new(SharedString::from(id), on)
                .disabled(busy)
                .on_change(move |on, _, cx| flip(on, cx)),
        )
        .child(label)
}

impl DirectFamilyPane {
    /// Les gestes d'un profil, dans l'ordre de sa fiche (`family/direct/sheet.rs`).
    pub(super) fn gestures(&self, tile: &DirectFamilyTile, cx: &mut Context<Self>) -> Option<AnyElement> {
        let me = cx.entity().downgrade();
        let mut buttons: Vec<AnyElement> = Vec::new();
        let mut switches: Vec<AnyElement> = Vec::new();
        let (user_id, name) = (tile.user_id.clone(), tile.name.clone());
        for gesture in &tile.gestures {
            let (me, user_id, name) = (me.clone(), user_id.clone(), name.clone());
            match gesture.clone() {
                DirectFamilyGesture::Pin { has_pin } => buttons.push(
                    Button::new(
                        SharedString::from(format!("family-direct-pin-{user_id}")),
                        t!("familyDirect:pin"),
                    )
                    .size(ButtonSize::Small)
                    .icon(Icon::Lock)
                    .on_click(move |_, _, cx| {
                        let target = FamilyTarget::Direct(me.clone());
                        super::own_pin::OwnPinDialog::open_guest(target, has_pin, user_id.clone(), name.clone(), cx);
                    })
                    .into_any_element(),
                ),
                DirectFamilyGesture::ParentRole { on, blocked } => switches.push(
                    switch_line(
                        format!("family-direct-parent-{user_id}"),
                        t!("familyDirect:parent"),
                        on,
                        self.busy || blocked,
                        move |on, cx| {
                            let intent = DirectFamilyIntent::DirectFamilySetMember {
                                user_id: user_id.clone(),
                                parent: Some(on),
                                rights: None,
                            };
                            me.update(cx, |pane, cx| pane.act(intent, cx)).ok();
                        },
                    )
                    .into_any_element(),
                ),
                DirectFamilyGesture::CreateGuests { on } => switches.push(
                    switch_line(
                        format!("family-direct-guests-{user_id}"),
                        t!("familyDirect:allowGuests"),
                        on,
                        self.busy,
                        move |on, cx| {
                            let rights = Some(FamilyMemberRights { create_guests: on });
                            let intent = DirectFamilyIntent::DirectFamilySetMember {
                                user_id: user_id.clone(),
                                parent: None,
                                rights,
                            };
                            me.update(cx, |pane, cx| pane.act(intent, cx)).ok();
                        },
                    )
                    .into_any_element(),
                ),
                DirectFamilyGesture::Delete | DirectFamilyGesture::Remove => {
                    let guest = matches!(gesture, DirectFamilyGesture::Delete);
                    let label = if guest {
                        t!("familyWeb:owned.delete")
                    } else {
                        t!("familyWeb:owned.remove")
                    };
                    buttons.push(
                        Button::new(SharedString::from(format!("family-direct-remove-{user_id}")), label)
                            .variant(ButtonVariant::Danger)
                            .size(ButtonSize::Small)
                            .on_click(move |_, _, cx| {
                                let (words, intent) = if guest {
                                    let words = (
                                        t!("familyWeb:confirm.deleteGuestTitle", name = name),
                                        t!("familyDirect:removeGuestConfirm"),
                                        t!("familyWeb:confirm.deleteGuestAction"),
                                    );
                                    (
                                        words,
                                        DirectFamilyIntent::DirectFamilyRemoveGuest {
                                            user_id: user_id.clone(),
                                        },
                                    )
                                } else {
                                    let words = (
                                        t!("familyWeb:confirm.removeTitle", name = name),
                                        t!("familyWeb:confirm.removeBody"),
                                        t!("familyWeb:confirm.removeAction"),
                                    );
                                    (
                                        words,
                                        DirectFamilyIntent::DirectFamilyRemoveMember {
                                            user_id: user_id.clone(),
                                        },
                                    )
                                };
                                DirectFamilyPane::confirm(me.clone(), words, intent, cx);
                            })
                            .into_any_element(),
                    );
                }
            }
        }
        let away = (!tile.on_device).then(|| caption(t!("familyDirect:notOnDevice")).mt(px(2.0)));
        (away.is_some() || !buttons.is_empty() || !switches.is_empty()).then(|| {
            div()
                .children(away)
                .when(!switches.is_empty(), |block| {
                    block.child(div().mt(px(8.0)).flex().flex_col().gap(px(8.0)).children(switches))
                })
                .when(!buttons.is_empty(), |block| {
                    block.child(div().mt(px(8.0)).flex().flex_wrap().gap(px(8.0)).children(buttons))
                })
                .into_any_element()
        })
    }
}
