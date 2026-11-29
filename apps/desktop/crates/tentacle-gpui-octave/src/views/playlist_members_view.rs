//! Le rendu de la boîte des personnes d'une playlist — `PlaylistMembersDialog.tsx` et `MemberRows.tsx` : l'emblème
//! et le titre, l'introduction (le propriétaire), « Ont accès » (le propriétaire pour un membre, puis les membres :
//! leur droit et « Retirer » pour le propriétaire), « Ajouter une personne » avec le droit, puis « Quitter la
//! playlist » (un membre) et « Fermer ». Cibles de 44 ; une personne : son initiale dans un rond de 36.

use gpui::{AnyElement, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_650};

use super::playlist_members::{PlaylistMembers, confirm_leave};
use super::playlist_members_rows::{eyebrow, person, right_select, round};

impl Render for PlaylistMembers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let oc = crate::theme::palette();
        let owner = self.owner();
        let name = self.playlist.name.clone();
        let sharing = self.sharing.clone().unwrap_or(Value::Null);
        let members: Vec<Value> = sharing["members"].as_array().cloned().unwrap_or_default();
        let mut body: Vec<AnyElement> = Vec::new();
        if self.sharing.is_none() && !self.unreadable {
            body.push(
                div()
                    .py_4()
                    .text_sm()
                    .text_color(p.text_tertiary)
                    .child(t!("musicPlaylistMembers:loading"))
                    .into_any_element(),
            );
        }
        if self.unreadable {
            body.push(
                div()
                    .py_4()
                    .text_sm()
                    .text_color(p.text_tertiary)
                    .child(t!("musicPlaylistMembers:unavailable"))
                    .into_any_element(),
            );
        }
        if self.sharing.is_some() {
            body.push(eyebrow(t!("musicPlaylistMembers:members")));
            if !owner {
                let who = sharing["owner"]["name"].as_str().unwrap_or_default();
                body.push(person(who, Some(t!("musicPlaylistMembers:owner")), Vec::new()));
            }
            for member in &members {
                let (user, who) = (
                    member["userId"].as_str().unwrap_or_default().to_owned(),
                    member["name"].as_str().unwrap_or_default().to_owned(),
                );
                let right = member["right"].as_str().unwrap_or("read");
                if owner {
                    let (set_user, remove_user, me) = (user.clone(), user.clone(), cx.entity().downgrade());
                    let me_remove = me.clone();
                    let select = right_select(format!("octave-member-right-{user}"), right, move |right, cx| {
                        let _ = me.update(cx, |view, cx| view.set_right(set_user.clone(), right, cx));
                    });
                    let busy = self.busy;
                    let remove = round(
                        SharedString::from(format!("octave-member-remove-{user}")),
                        Icon::X,
                        t!("musicPlaylistMembers:removeMember", name = who.clone()),
                        busy,
                    )
                    .on_click(move |_, _, cx| {
                        if !busy {
                            let _ = me_remove.update(cx, |view, cx| view.remove(remove_user.clone(), cx));
                        }
                    })
                    .into_any_element();
                    body.push(person(&who, None, vec![select, remove]));
                } else {
                    body.push(person(
                        &who,
                        Some(t!(&format!("musicPlaylistMembers:rights.{right}"))),
                        Vec::new(),
                    ));
                }
            }
            if owner && members.is_empty() {
                body.push(
                    div()
                        .py_3()
                        .text_sm()
                        .text_color(p.text_tertiary)
                        .child(t!("musicPlaylistMembers:empty"))
                        .into_any_element(),
                );
            }
        }
        if owner {
            let me = cx.entity().downgrade();
            let select = right_select(
                "octave-member-new-right".to_owned(),
                self.new_right,
                move |right, cx| {
                    let _ = me.update(cx, |view, cx| {
                        view.new_right = right;
                        cx.notify();
                    });
                },
            );
            body.push(
                div()
                    .mt_5()
                    .mb_1()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(eyebrow(t!("musicPlaylistMembers:addTitle")))
                    .child(select)
                    .into_any_element(),
            );
            let taken: Vec<&str> = members.iter().filter_map(|member| member["userId"].as_str()).collect();
            let free: Vec<Value> = self
                .candidates
                .clone()
                .unwrap_or_default()
                .into_iter()
                .filter(|person| !taken.contains(&person["userId"].as_str().unwrap_or_default()))
                .collect();
            if self.candidates.is_some() && free.is_empty() {
                body.push(
                    div()
                        .py_3()
                        .text_sm()
                        .text_color(p.text_tertiary)
                        .child(t!("musicPlaylistMembers:noCandidates"))
                        .into_any_element(),
                );
            }
            for candidate in free {
                let (user, who) = (
                    candidate["userId"].as_str().unwrap_or_default().to_owned(),
                    candidate["name"].as_str().unwrap_or_default().to_owned(),
                );
                let (me, busy, right) = (cx.entity().downgrade(), self.busy, self.new_right);
                let add = round(
                    SharedString::from(format!("octave-member-add-{user}")),
                    Icon::Plus,
                    t!("musicPlaylistMembers:addPerson", name = who.clone()),
                    busy,
                )
                .on_click(move |_, _, cx| {
                    if !busy {
                        let _ = me.update(cx, |view, cx| view.set_right(user.clone(), right, cx));
                    }
                })
                .into_any_element();
                body.push(person(&who, None, vec![add]));
            }
        }
        let leave = (sharing["role"] == "member").then(|| {
            let playlist = self.playlist.clone();
            let owner_name = sharing["owner"]["name"].as_str().map(str::to_owned);
            Button::new("octave-members-leave", t!("musicPlaylistMembers:leave"))
                .variant(ButtonVariant::Danger)
                .icon(Icon::SignOut)
                .on_click(move |_, _, cx| {
                    modal::close(cx);
                    confirm_leave(playlist.clone(), owner_name.clone(), cx);
                })
        });
        let title = if owner || self.sharing.is_none() {
            t!("musicPlaylistMembers:title", name = name)
        } else {
            t!("musicPlaylistMembers:peopleTitle", name = name)
        };
        div()
            .p(px(24.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .size_10()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(oc.accent_soft)
                            .child(icon(Icon::Users, px(20.0), oc.accent)),
                    )
                    .child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .font_weight(WEIGHT_650)
                            .text_size(px(18.0))
                            .text_color(p.text_primary)
                            .child(title),
                    ),
            )
            .when(owner, |dialog| {
                dialog.child(
                    div()
                        .mt_3()
                        .text_sm()
                        .line_height(px(22.0))
                        .text_color(p.text_secondary)
                        .child(t!("musicPlaylistMembers:intro")),
                )
            })
            .child(
                div()
                    .id("octave-members-body")
                    .mt_4()
                    .max_h(px(420.0))
                    .overflow_y_scroll()
                    .children(body),
            )
            .when(self.failed, |dialog| {
                dialog.child(
                    div()
                        .mt_3()
                        .text_size(px(13.0))
                        .text_color(p.status_error_fg)
                        .child(t!("musicPlaylistMembers:failed")),
                )
            })
            .child(
                div()
                    .mt_5()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .children(leave)
                    .child(div().flex_1())
                    .child(
                        Button::new("octave-members-close", t!("musicPlaylistMembers:close"))
                            .variant(ButtonVariant::Solid)
                            .on_click(|_, _, cx| modal::close(cx)),
                    ),
            )
    }
}
