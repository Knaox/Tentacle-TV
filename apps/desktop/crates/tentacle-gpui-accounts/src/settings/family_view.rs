//! Le panneau « Famille » avec un serveur : les invitations reçues, les profils en grandes images,
//! « Inviter un compte » et « Ajouter un invité », puis le panneau du profil touché, avec ses gestes.
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use serde_json::Value;
use tentacle_client::ServerFamily;
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::family_card::{facts, family_words, is_viewer, portraits, short_date};
use super::group::{framed, panel_title};
use super::line::{line_hint, line_title, line_with, lines};
use super::page::SettingsPage;

/// Le profil ouvert : celui qu'on a touché, sinon le premier — hors soi — qui a quelque chose à régler. PUR.
fn opened<'a>(profiles: &'a [Value], wanted: Option<&str>, viewer: &str, settable: &[bool]) -> Option<&'a Value> {
    let touched = wanted.and_then(|id| profiles.iter().find(|profile| is_viewer(profile, id)));
    touched.or_else(|| {
        let mut pairs = profiles.iter().zip(settable);
        pairs
            .find(|(profile, settable)| **settable && !is_viewer(profile, viewer))
            .map(|(profile, _)| profile)
    })
}

impl SettingsPage {
    /// La rubrique « Les profils » : ce qu'il y a à montrer à CETTE session.
    pub(super) fn family_panel(&self, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(pane) = &self.docs.direct_family {
            return Some(pane.clone().into_any_element());
        }
        if let Some(refusal) = self.family_refusal(cx) {
            return Some(framed("profiles").child(refusal).into_any_element());
        }
        let found = self.docs.family.get()?.as_ref()?.clone();
        Some(self.server_family(&found, cx).into_any_element())
    }

    /// Les lignes d'un profil : ses droits, son rôle, ses gestes.
    fn profile_lines(&self, found: &ServerFamily, profile: &Value, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut rows: Vec<AnyElement> = Vec::new();
        rows.extend(self.parental_line(found, profile, cx));
        rows.extend(self.libraries_line(profile, cx));
        rows.extend(self.right_line(found, profile, cx));
        rows.extend(self.role_line(found, profile, cx));
        rows.extend(self.guest_pin_line(profile, cx));
        rows.extend(self.remove_line(profile, cx));
        rows
    }

    fn server_family(&self, found: &ServerFamily, cx: &mut Context<Self>) -> gpui::Div {
        let viewer = tentacle_gpui_kit::session::view(cx)
            .map(|view| view.user_id)
            .unwrap_or_default();
        let profiles = found.overview["family"]["profiles"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let mut all: Vec<Vec<AnyElement>> = profiles
            .iter()
            .map(|profile| self.profile_lines(found, profile, cx))
            .collect();
        let settable: Vec<bool> = all.iter().map(|rows| !rows.is_empty()).collect();
        let open = opened(&profiles, self.family_open.as_deref(), &viewer, &settable).cloned();
        let open_id = open
            .as_ref()
            .and_then(|profile| profile["userId"].as_str())
            .map(str::to_owned);
        let rows = open_id
            .as_deref()
            .and_then(|id| profiles.iter().position(|profile| is_viewer(profile, id)))
            .map(|at| std::mem::take(&mut all[at]))
            .unwrap_or_default();
        let page = cx.entity().downgrade();
        let grid = portraits(
            &profiles,
            &viewer,
            open_id.as_deref(),
            move |id, _, cx| {
                page.update(cx, |page, cx| {
                    page.family_open = Some(id);
                    cx.notify();
                })
                .ok();
            },
            cx,
        );
        let (title, caption) = family_words(found);
        let panel = open.map(|profile| {
            let name = profile["name"].as_str().unwrap_or_default().to_owned();
            let body = if rows.is_empty() {
                line_hint(t!("mueSettings:family.nothing")).py(px(14.0))
            } else {
                lines(rows)
            };
            framed("family.profile")
                .pb(px(10.0))
                .child(panel_title(t!("mueSettings:family.profileOf", name = name), None))
                .child(line_hint(facts(&profile)).mb(px(4.0)))
                .child(body)
        });
        div()
            .children(self.incoming_panel(found))
            .child(
                div()
                    .mb(px(18.0))
                    .child(line_title(title).text_size(px(16.0)))
                    .children(caption.map(line_hint)),
            )
            .child(grid)
            .child(self.growth_buttons(found, cx))
            .children(panel)
    }

    /// « Inviter un compte », « Ajouter un invité » : ce que la famille et la session permettent.
    fn growth_buttons(&self, found: &ServerFamily, cx: &mut Context<Self>) -> gpui::Div {
        let page = cx.entity().downgrade();
        let personal = found.overview["account"]["personalSession"].as_bool() == Some(true);
        let invite_page = page.clone();
        let invite = (personal && found.reading.growth.invite).then(|| {
            Button::new("settings.family.invite", t!("familyWeb:owned.invite"))
                .variant(ButtonVariant::Solid)
                .icon(Icon::UserPlus)
                .disabled(found.reading.actions.invite.is_some())
                .on_click(move |_, _, cx| super::invite_dialog::InviteDialog::open(invite_page.clone(), cx))
        });
        // Grisé s'il est refusé (la famille est complète).
        let add = found.reading.growth.add_guest.then(|| {
            Button::new("settings.family.addGuest", t!("familyWeb:owned.addGuest"))
                .icon(Icon::PlusBold)
                .disabled(found.reading.actions.add_guest.is_some())
                .on_click(move |_, _, cx| {
                    super::guest_dialog::GuestDialog::open(super::family_direct::FamilyTarget::Server(page.clone()), cx)
                })
        });
        div()
            .mt(px(20.0))
            .mb(px(22.0))
            .flex()
            .flex_wrap()
            .gap(px(10.0))
            .children(invite)
            .children(add)
    }

    /// « Invitations reçues » : sans famille, en session personnelle. « Répondre » rouvre l'AFFICHE.
    fn incoming_panel(&self, found: &ServerFamily) -> Option<gpui::Div> {
        let personal = found.overview["account"]["personalSession"].as_bool() == Some(true);
        if !personal || !found.overview["family"].is_null() {
            return None;
        }
        let answerable = |item: &&Value| {
            let id = item["id"].as_str().unwrap_or_default();
            found.reading.answerable_invitations.iter().any(|known| known == id)
        };
        let incoming = found.overview["incoming"].as_array()?;
        let rows: Vec<AnyElement> = incoming.iter().filter(answerable).map(incoming_line).collect();
        (!rows.is_empty()).then(|| {
            framed("incoming")
                .pb(px(10.0))
                .child(panel_title(t!("familyWeb:incoming.title"), None))
                .child(lines(rows))
        })
    }
}

fn incoming_line(item: &Value) -> AnyElement {
    let p = theme::palette();
    let id = item["id"].as_str().unwrap_or_default().to_owned();
    let owner = item["ownerName"].as_str().unwrap_or_default().to_owned();
    let expires = short_date(item["expiresAt"].as_str().unwrap_or_default());
    let words = div()
        .flex()
        .items_center()
        .gap(px(14.0))
        .child(icon(Icon::EnvelopeSimple, px(20.0), p.accent))
        .child(
            div()
                .min_w_0()
                .child(line_title(t!("familyWeb:incoming.row", owner = owner)))
                .child(line_hint(t!("familyWeb:incoming.expires", date = expires))),
        );
    let answer = Button::new(
        SharedString::from(format!("family-incoming-{id}")),
        t!("familyWeb:incoming.open"),
    )
    .variant(ButtonVariant::Solid)
    .on_click(move |_, _, cx| crate::family_invite::request(id.clone(), cx));
    line_with(words, Some(answer.into_any_element())).into_any_element()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_first_profile_to_set_up_opens_and_a_touch_wins() {
        let profiles = [
            json!({ "userId": "me" }),
            json!({ "userId": "malo" }),
            json!({ "userId": "theo" }),
        ];
        let id = |found: Option<&Value>| found.and_then(|p| p["userId"].as_str()).map(str::to_owned);
        let settable = [true, false, true];
        assert_eq!(id(opened(&profiles, None, "ME", &settable)).as_deref(), Some("theo"));
        assert_eq!(
            id(opened(&profiles, Some("MALO"), "me", &settable)).as_deref(),
            Some("malo")
        );
        // Un profil parti entre-temps ne laisse pas un panneau vide.
        assert_eq!(
            id(opened(&profiles, Some("lou"), "me", &settable)).as_deref(),
            Some("theo")
        );
        assert_eq!(id(opened(&profiles, None, "me", &[true, false, false])), None);
    }
}
