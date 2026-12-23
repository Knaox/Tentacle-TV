//! Le RENDU de la Famille en direct (`family_direct`) : la phrase d'ouverture, « Créer ma famille »
//! ou « Rejoindre » ; puis les profils en grandes images, comme avec un serveur (`family_card`), « Ajouter
//! un membre », « Créer un invité », le panneau du profil touché, et la sortie (quitter, dissoudre).
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px};
use tentacle_client::{
    AccountsIntent, DirectAccountsIntent, DirectFamilyGuestsBlock, DirectFamilyIntent, DirectFamilySource,
    DirectFamilyView, FamilyProfileKind,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, engine, session, t, theme};

use super::family_card::{facts, is_viewer, portraits};
use super::family_direct::{DirectFamilyPane, FamilyTarget};
use super::group::{framed, panel_title};
use super::line::{line_hint, line_with, lines};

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
        div()
            .mt(px(20.0))
            .mb(px(22.0))
            .child(div().flex().flex_wrap().gap(px(10.0)).children(add).children(guest))
            .children(can_add.then(|| line_hint(t!("familyDirect:addMemberCaption")).mt(px(10.0))))
            .children(block.map(|block| line_hint(tentacle_gpui_kit::i18n::tr(block_key(block))).mt(px(6.0))))
    }

    /// « Créer ma famille », « Rejoindre la famille de … » : quand il n'y en a pas encore.
    fn openings(&self, view: &DirectFamilyView, cx: &mut Context<Self>) -> Option<Div> {
        let me = cx.entity().downgrade();
        let mut rows: Vec<AnyElement> = Vec::new();
        if view.can_found {
            let me = me.clone();
            let button = Button::new("family-direct-found", t!("familyDirect:foundTitle"))
                .variant(ButtonVariant::Solid)
                .icon(Icon::UsersThree)
                .disabled(self.busy)
                .on_click(move |_, _, cx| {
                    me.update(cx, |pane, cx| pane.act(DirectFamilyIntent::DirectFamilyFound, cx))
                        .ok();
                });
            rows.push(
                line_with(
                    line_hint(t!("familyDirect:foundCaption")),
                    Some(button.into_any_element()),
                )
                .into_any_element(),
            );
        }
        for (index, offer) in view.joinable.iter().enumerate() {
            let (me, owner) = (me.clone(), offer.owner.clone());
            let button = Button::new(
                SharedString::from(format!("family-direct-join-{index}")),
                t!("familyDirect:join", name = offer.owner_name),
            )
            .disabled(self.busy)
            .on_click(move |_, _, cx| {
                let intent = DirectFamilyIntent::DirectFamilyJoin { owner: owner.clone() };
                me.update(cx, |pane, cx| pane.act(intent, cx)).ok();
            });
            rows.push(
                line_with(
                    line_hint(t!("familyDirect:joinCaption")),
                    Some(button.into_any_element()),
                )
                .into_any_element(),
            );
        }
        (!rows.is_empty()).then(|| framed("family.open").py(px(10.0)).child(lines(rows)))
    }

    /// Les grandes images, et le panneau du profil touché.
    fn profiles(&self, view: &DirectFamilyView, cx: &mut Context<Self>) -> Div {
        let me = cx.entity().downgrade();
        let viewer = session::view(cx).map(|view| view.user_id).unwrap_or_default();
        let profiles: Vec<serde_json::Value> = view
            .profiles
            .iter()
            .map(|tile| serde_json::to_value(tile).unwrap_or_default())
            .collect();
        let wanted = self.open.as_deref();
        let at = profiles
            .iter()
            .position(|profile| wanted.is_some_and(|id| is_viewer(profile, id)))
            .or_else(|| view.profiles.iter().position(|tile| !tile.gestures.is_empty()));
        let grid = portraits(
            &profiles,
            &viewer,
            at.and_then(|at| profiles[at]["userId"].as_str()),
            move |id, _, cx| {
                me.update(cx, |pane, cx| {
                    pane.open = Some(id);
                    cx.notify();
                })
                .ok();
            },
            cx,
        );
        let panel = at.map(|at| {
            let rows = self.gestures(&view.profiles[at], cx);
            let body = if rows.is_empty() {
                line_hint(t!("mueSettings:family.nothing")).py(px(14.0))
            } else {
                lines(rows)
            };
            framed("family.profile")
                .pb(px(10.0))
                .child(panel_title(
                    t!("mueSettings:family.profileOf", name = view.profiles[at].name),
                    None,
                ))
                .child(line_hint(facts(&profiles[at])).mb(px(4.0)))
                .child(body)
        });
        div()
            .child(grid)
            .child(self.footer(view.can_add_member, view.guests_block, cx))
            .children(panel)
    }
}

impl Render for DirectFamilyPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let error = self
            .error
            .clone()
            .map(|text| line_hint(text).mb(px(14.0)).text_color(p.status_error_fg));
        let Some(view) = self.view.clone() else {
            let waiting = error.is_none().then(|| line_hint(t!("familyTv:loading")));
            return div().children(error).children(waiting);
        };
        let source = match view.source {
            Some(DirectFamilySource::Snapshot) => Some(t!("familyDirect:sourceSnapshot")),
            Some(DirectFamilySource::Cache) => Some(t!("familyDirect:sourceCache")),
            _ => None,
        };
        let head = div()
            .mb(px(18.0))
            .child(line_hint(t!("familyDirect:intro")))
            .children(source.map(line_hint));
        let body = view.role.is_some().then(|| self.profiles(&view, cx));
        let foot = view.role.is_some().then(|| {
            div()
                .mb(px(18.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(line_hint(t!("familyDirect:security")))
                // F-24 : ce que la déconnexion fait de la famille — rien — est dit ici.
                .child(line_hint(t!("familyDirect:signOutKeeps")))
        });
        div()
            .child(head)
            .children(error)
            .children(self.openings(&view, cx))
            .children(body)
            .children(foot)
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
