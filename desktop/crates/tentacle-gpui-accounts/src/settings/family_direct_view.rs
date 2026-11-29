//! Le RENDU de la Famille en direct (`family_direct`) : la phrase d'ouverture, « Créer ma famille »
//! ou « Rejoindre », puis les profils aux lignes de la carte du serveur (`family_card::row`), leurs
//! gestes dessous (code PIN, Parent, droit de créer des invités, retirer), le pied (« Ajouter un
//! membre », « Créer un invité ») et la sortie (quitter, dissoudre). Les boutons du kit, comme
//! `FamilySection.tsx` : l'action principale pleine et neutre, les secondaires douces.
use gpui::{Context, Div, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px};
use tentacle_client::{
    AccountsIntent, DirectAccountsIntent, DirectFamilyGuestsBlock, DirectFamilyIntent, DirectFamilySource,
    FamilyProfileKind,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, engine, session, t, theme};

use super::family_direct::{DirectFamilyPane, FamilyTarget};

pub(super) fn caption(text: String) -> Div {
    div()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

fn block_key(block: DirectFamilyGuestsBlock) -> &'static str {
    match block {
        DirectFamilyGuestsBlock::NotAdministrator => "familyDirect:guestsNotAdministrator",
        DirectFamilyGuestsBlock::NoRight => "familyDirect:guestsNoRight",
        DirectFamilyGuestsBlock::FamilyFull => "familyDirect:familyFull",
        DirectFamilyGuestsBlock::GuestsFull => "familyDirect:guestsFull",
        DirectFamilyGuestsBlock::ReadOnly => "familyDirect:readOnly",
    }
}

impl DirectFamilyPane {
    /// Le pied de la liste : « Ajouter un membre » (il se connecte ICI, au même Jellyfin, puis
    /// accepte) et « Créer un invité » (administrateur de Jellyfin), ou pourquoi pas.
    fn footer(&self, can_add: bool, block: Option<DirectFamilyGuestsBlock>, cx: &mut Context<Self>) -> Div {
        let me = cx.entity().downgrade();
        let add = can_add.then(|| {
            Button::new("family-direct-add-member", t!("familyDirect:addMember"))
                .variant(ButtonVariant::Solid)
                .icon(Icon::UserPlus)
                .disabled(self.busy)
                .on_click(|_, _, cx| {
                    let server_url = session::view(cx).map(|view| view.server_url).unwrap_or_default();
                    let client = engine::client(cx);
                    // Le compte ouvert se quitte (sa tuile et son jeton restent) ; la garde mène à la
                    // connexion, qui s'ouvre sur l'adresse EXACTE de ce Jellyfin.
                    crate::connect::prepare_sign_in_on(server_url, cx);
                    cx.spawn(async move |_| {
                        let _ = client
                            .ask(AccountsIntent::Direct(DirectAccountsIntent::DirectLeave))
                            .await;
                    })
                    .detach();
                })
        });
        let guest = block.is_none().then(|| {
            Button::new("family-direct-add-guest", t!("familyDirect:createGuest"))
                .disabled(self.busy)
                .on_click(move |_, _, cx| super::guest_dialog::GuestDialog::open(FamilyTarget::Direct(me.clone()), cx))
        });
        let p = theme::palette();
        div()
            .px(px(16.0))
            .py(px(12.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .child(div().flex().flex_wrap().gap(px(8.0)).children(add).children(guest))
            .children(can_add.then(|| caption(t!("familyDirect:addMemberCaption")).mt(px(8.0))))
            .children(block.map(|block| caption(tentacle_gpui_kit::i18n::tr(block_key(block))).mt(px(8.0))))
    }
}

impl Render for DirectFamilyPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let error = self
            .error
            .clone()
            .map(|text| div().text_size(px(13.0)).text_color(p.status_error_fg).child(text));
        let Some(view) = self.view.clone() else {
            let waiting = error.is_none().then(|| caption(t!("familyTv:loading")));
            return div().px(px(16.0)).py(px(12.0)).children(error).children(waiting);
        };
        let me = cx.entity().downgrade();
        let viewer = session::view(cx).map(|view| view.user_id).unwrap_or_default();
        let mut head = div()
            .px(px(16.0))
            .py(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(caption(t!("familyDirect:intro")));
        if view.can_found {
            let me = me.clone();
            head = head
                .child(
                    div().flex().child(
                        Button::new("family-direct-found", t!("familyDirect:foundTitle"))
                            .variant(ButtonVariant::Solid)
                            .icon(Icon::UsersThree)
                            .disabled(self.busy)
                            .on_click(move |_, _, cx| {
                                me.update(cx, |pane, cx| pane.act(DirectFamilyIntent::DirectFamilyFound, cx))
                                    .ok();
                            }),
                    ),
                )
                .child(caption(t!("familyDirect:foundCaption")));
        }
        for (index, offer) in view.joinable.iter().enumerate() {
            let (me, owner) = (me.clone(), offer.owner.clone());
            head = head
                .child(
                    div().flex().child(
                        Button::new(
                            SharedString::from(format!("family-direct-join-{index}")),
                            t!("familyDirect:join", name = offer.owner_name),
                        )
                        .disabled(self.busy)
                        .on_click(move |_, _, cx| {
                            let intent = DirectFamilyIntent::DirectFamilyJoin { owner: owner.clone() };
                            me.update(cx, |pane, cx| pane.act(intent, cx)).ok();
                        }),
                    ),
                )
                .child(caption(t!("familyDirect:joinCaption")));
        }
        let source = match view.source {
            Some(DirectFamilySource::Snapshot) => Some(t!("familyDirect:sourceSnapshot")),
            Some(DirectFamilySource::Cache) => Some(t!("familyDirect:sourceCache")),
            _ => None,
        };
        let head = head.children(source.map(caption)).children(error);
        if view.role.is_none() {
            return div().child(head);
        }
        let count = view.profiles.len();
        let rows = view.profiles.iter().enumerate().map(|(index, tile)| {
            let profile = serde_json::to_value(tile).unwrap_or_default();
            let right = self.gestures(tile, cx);
            super::family_card::row(&profile, &viewer, index + 1 == count, right, cx)
        });
        let rows: Vec<Div> = rows.collect();
        div()
            .child(head)
            .child(div().border_t_1().border_color(p.border_subtle).children(rows))
            .child(self.footer(view.can_add_member, view.guests_block, cx))
            .child(
                div()
                    .px(px(16.0))
                    .pb(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(caption(t!("familyDirect:security")))
                    // F-24 : ce que la déconnexion fait de la famille — rien — est dit ici.
                    .child(caption(t!("familyDirect:signOutKeeps"))),
            )
    }
}

impl DirectFamilyPane {
    /// La ligne « Quitter » de Réglages › Famille : « Quitter la famille » (un membre),
    /// « Dissoudre la famille » (le propriétaire qui l'écrit) ; rien sans famille.
    pub(crate) fn exit(pane: &gpui::Entity<Self>, cx: &gpui::App) -> Option<gpui::AnyElement> {
        let this = pane.read(cx);
        let view = this.view.as_ref()?;
        let me = pane.downgrade();
        let (id, label, words, intent) = match view.role? {
            FamilyProfileKind::Member => (
                "family-direct-leave",
                t!("familyDirect:leave"),
                (
                    t!("familyDirect:leave"),
                    t!("familyWeb:confirm.leaveBody"),
                    t!("familyWeb:confirm.leaveAction"),
                ),
                DirectFamilyIntent::DirectFamilyLeave,
            ),
            FamilyProfileKind::Owner if view.writable => (
                "family-direct-dissolve",
                t!("familyDirect:dissolve"),
                (
                    t!("familyDirect:dissolve"),
                    t!("familyDirect:dissolveConfirm"),
                    t!("familyDirect:confirm"),
                ),
                DirectFamilyIntent::DirectFamilyDissolve,
            ),
            _ => return None,
        };
        let button = Button::new(id, label)
            .variant(ButtonVariant::Danger)
            .size(ButtonSize::Small)
            .disabled(this.busy)
            .on_click(move |_, _, cx| DirectFamilyPane::confirm(me.clone(), words.clone(), intent.clone(), cx));
        Some(div().flex().child(button).into_any_element())
    }
}
