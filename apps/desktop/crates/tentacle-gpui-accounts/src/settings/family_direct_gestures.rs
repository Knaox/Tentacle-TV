//! Les GESTES d'un profil de la Famille en direct (`family/direct/sheet.rs`, dans l'ordre de sa
//! fiche) : son code PIN (un invité), « Parent » et « Peut créer des invités » (un membre),
//! retirer ou supprimer — des lignes, comme ceux de la famille du serveur.
use gpui::{AnyElement, Context, IntoElement, SharedString};
use tentacle_client::{DirectFamilyGesture, DirectFamilyIntent, DirectFamilyTile, FamilyMemberRights};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Switch};
use tentacle_gpui_kit::{Icon, t};

use super::family_direct::{DirectFamilyPane, FamilyTarget};
use super::line::{line, line_hint};

/// Un interrupteur et sa ligne (Parent, « Peut créer des invités »).
fn switch_line(
    id: String,
    label: String,
    hint: Option<String>,
    on: bool,
    busy: bool,
    flip: impl Fn(bool, &mut gpui::App) + 'static,
) -> AnyElement {
    let toggle = Switch::new(SharedString::from(id), on)
        .disabled(busy)
        .on_change(move |on, _, cx| flip(on, cx));
    line(label, hint.map(Into::into), Some(toggle.into_any_element())).into_any_element()
}

impl DirectFamilyPane {
    /// Les gestes d'un profil, dans l'ordre de sa fiche ; vide : rien à régler.
    pub(super) fn gestures(&self, tile: &DirectFamilyTile, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let me = cx.entity().downgrade();
        let mut rows: Vec<AnyElement> = Vec::new();
        if !tile.on_device {
            rows.push(line_hint(t!("familyDirect:notOnDevice")).into_any_element());
        }
        for gesture in &tile.gestures {
            let (me, user_id, name) = (me.clone(), tile.user_id.clone(), tile.name.clone());
            rows.push(match gesture.clone() {
                DirectFamilyGesture::Pin { has_pin } => {
                    let (said, label) = if has_pin {
                        (t!("familyWeb:myPin.on"), t!("familyWeb:myPin.change"))
                    } else {
                        (t!("familyWeb:myPin.off"), t!("familyWeb:myPin.set"))
                    };
                    let button = Button::new(SharedString::from(format!("family-direct-pin-{user_id}")), label)
                        .size(ButtonSize::Small)
                        .icon(Icon::Lock)
                        .on_click(move |_, _, cx| {
                            let target = FamilyTarget::Direct(me.clone());
                            super::own_pin::OwnPinDialog::open_guest(
                                target,
                                has_pin,
                                user_id.clone(),
                                name.clone(),
                                cx,
                            );
                        });
                    line(
                        t!("familyDirect:pin"),
                        Some(said.into()),
                        Some(button.into_any_element()),
                    )
                    .into_any_element()
                }
                DirectFamilyGesture::ParentRole { on, blocked } => switch_line(
                    format!("family-direct-parent-{user_id}"),
                    t!("familyDirect:parent"),
                    Some(t!("familyDirect:parentCaption")),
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
                ),
                DirectFamilyGesture::CreateGuests { on } => switch_line(
                    format!("family-direct-guests-{user_id}"),
                    t!("familyDirect:allowGuests"),
                    None,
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
                ),
                DirectFamilyGesture::Delete => {
                    let intent = DirectFamilyIntent::DirectFamilyRemoveGuest {
                        user_id: user_id.clone(),
                    };
                    let words = (
                        t!("familyWeb:confirm.deleteGuestTitle", name = name),
                        t!("familyDirect:removeGuestConfirm"),
                        t!("familyWeb:confirm.deleteGuestAction"),
                    );
                    let button = (t!("familyDirect:removeGuest"), t!("familyWeb:owned.delete"));
                    Self::leave_line(me, &user_id, button, words, intent)
                }
                DirectFamilyGesture::Remove => {
                    let intent = DirectFamilyIntent::DirectFamilyRemoveMember {
                        user_id: user_id.clone(),
                    };
                    let words = (
                        t!("familyWeb:confirm.removeTitle", name = name),
                        t!("familyWeb:confirm.removeBody"),
                        t!("familyWeb:confirm.removeAction"),
                    );
                    let button = (t!("familyDirect:removeMember"), t!("familyWeb:owned.remove"));
                    Self::leave_line(me, &user_id, button, words, intent)
                }
            });
        }
        rows
    }

    /// Retirer un membre, supprimer un invité : la ligne et son bouton, confirmé.
    fn leave_line(
        me: gpui::WeakEntity<Self>,
        user_id: &str,
        (title, label): (String, String),
        words: (String, String, String),
        intent: DirectFamilyIntent,
    ) -> AnyElement {
        let hint = words.1.clone();
        let button = Button::new(SharedString::from(format!("family-direct-remove-{user_id}")), label)
            .variant(ButtonVariant::Danger)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| DirectFamilyPane::confirm(me.clone(), words.clone(), intent.clone(), cx));
        line(title, Some(hint.into()), Some(button.into_any_element())).into_any_element()
    }
}
