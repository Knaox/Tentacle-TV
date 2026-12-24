//! Une invitation. En grand (la première, ou celle qu'on a choisie) : le code à l'affiche, ses places en
//! cases, l'échéance (en orange sous 24 h), qui l'a créée et qui s'en est servi, « Copier le lien »,
//! « Supprimer ». En ligne, dans la liste à côté : le code, ses places, son échéance, son état.
use gpui::{
    App, ClipboardItem, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, relative,
};
use tentacle_client::{AdminInviteRow, AdminInviteStatus};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, IconButton, TitleSize, Titled as _, title, toast,
};
use tentacle_gpui_kit::{Icon, bench, t, theme};

use super::InvitesPage;
use crate::kit::{self, Tone};
use crate::pan;

/// Les utilisateurs montrés avant « +N ».
const SHOWN: usize = 6;
/// Au-delà, des cases seraient des traits : une jauge.
const SEATS: i64 = 12;

pub fn status_key(status: AdminInviteStatus) -> &'static str {
    match status {
        AdminInviteStatus::Active => "active",
        AdminInviteStatus::Expired => "expired",
        AdminInviteStatus::Exhausted => "exhausted",
    }
}

fn line_text(key: &str, when: Option<&str>, name: Option<&str>) -> String {
    t!(
        &format!("adminInvites:{key}"),
        when = when.unwrap_or_default().to_owned(),
        name = name.unwrap_or_default().to_owned()
    )
}

fn status_tag(row: &AdminInviteRow) -> Div {
    let tone = match row.card.status {
        AdminInviteStatus::Active => Tone::Success,
        AdminInviteStatus::Expired | AdminInviteStatus::Exhausted => Tone::Neutral,
    };
    kit::pill(
        tone,
        t!(&format!("adminInvites:status_{}", status_key(row.card.status))),
        true,
    )
}

/// « 2 / 5 utilisations », ou la phrase d'une invitation à usage unique.
fn uses(row: &AdminInviteRow) -> String {
    let card = &row.card;
    if card.max_uses == 1 {
        let key = if card.current_uses > 0 {
            "usesSingleUsed"
        } else {
            "usesSingleUnused"
        };
        return t!(&format!("adminInvites:{key}"));
    }
    t!(
        "adminInvites:usesCount",
        current = card.current_uses,
        max = card.max_uses
    )
}

fn expiry(row: &AdminInviteRow) -> Option<String> {
    row.expiry
        .as_ref()
        .map(|expiry| line_text(&expiry.key, expiry.when.as_deref(), None))
}

/// Les places : une case chacune, prises de la couleur vive ; trop nombreuses, une jauge.
fn seats(row: &AdminInviteRow) -> Div {
    let p = theme::palette();
    let card = &row.card;
    let taken = if card.status == AdminInviteStatus::Active {
        p.accent
    } else {
        p.text_quaternary
    };
    let band = || div().h(px(10.0)).rounded(px(5.0));
    if card.max_uses > SEATS {
        return band()
            .w_full()
            .bg(p.fill_medium)
            .child(band().w(relative(row.ratio as f32)).bg(taken));
    }
    div().flex().gap(px(6.0)).children((0..card.max_uses).map(|seat| {
        let ground = if seat < card.current_uses { taken } else { p.fill_medium };
        band().flex_1().bg(ground)
    }))
}

/// Qui s'en est servi : un visage et un nom (six au plus), puis « +N ».
fn users(row: &AdminInviteRow) -> Option<Div> {
    let usages = &row.card.usages;
    if usages.is_empty() {
        return None;
    }
    let p = theme::palette();
    let pill = || {
        div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_subtle)
            .py(px(3.0))
            .pl(px(3.0))
            .pr(px(11.0))
            .text_size(px(13.0))
            .line_height(px(20.0))
            .text_color(p.text_secondary)
    };
    let more = usages.len().saturating_sub(SHOWN);
    Some(
        div()
            .flex()
            .flex_wrap()
            .gap(px(6.0))
            .children(usages.iter().take(SHOWN).map(|usage| {
                pill()
                    .child(kit::face(&usage.username, 22.0))
                    .child(div().max_w(px(160.0)).truncate().child(usage.username.clone()))
            }))
            .when(more > 0, |list| {
                list.child(pill().pl(px(11.0)).child(t!("adminInvites:moreUsers", count = more)))
            }),
    )
}

/// L'invitation en grand, dans `width`.
pub fn hero(row: &AdminInviteRow, width: Pixels, page: &InvitesPage, cx: &mut Context<InvitesPage>) -> Div {
    let p = theme::palette();
    let card = &row.card;
    let active = card.status == AdminInviteStatus::Active;
    let copied = page.copied.as_deref() == Some(card.id.as_str());
    let (url, id, removed) = (card.url.clone(), card.id.clone(), row.clone());
    let copy = Button::new(
        SharedString::from(format!("invite-copy-{}", card.id)),
        if copied {
            t!("adminInvites:copied")
        } else {
            t!("adminInvites:copyLink")
        },
    )
    .variant(ButtonVariant::Solid)
    .icon(if copied { Icon::Check } else { Icon::Link })
    .on_click(cx.listener(move |page, _, _, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
        page.mark_copied(id.clone(), cx);
    }));
    let remove = Button::new(
        SharedString::from(format!("invite-delete-{}", card.id)),
        t!("adminInvites:deleteConfirm"),
    )
    .variant(ButtonVariant::Ghost)
    .on_click(cx.listener(move |page, _, _, cx| page.ask_delete(removed.clone(), cx)));
    let made = line_text(
        &row.created.key,
        row.created.when.as_deref(),
        row.created.name.as_deref(),
    );
    pan::pan()
        .w(width)
        .p(px(26.0))
        .when(page.highlight.as_deref() == Some(card.id.as_str()), |hero| {
            hero.p(px(24.0)).border_2().border_color(p.accent)
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(pan::hint(made).min_w_0())
                .child(status_tag(row)),
        )
        .child(
            div()
                .id(SharedString::from(format!("invite-key-{}", card.id)))
                .relative()
                .children(bench::probe("admin.invite.key"))
                .title(card.key.clone())
                .mt(px(8.0))
                .mb(px(14.0))
                .child(
                    title(card.key.clone(), TitleSize::D1)
                        .points(px(64.0))
                        .max_width(width - px(52.0))
                        .color(if active { p.text_primary } else { p.text_tertiary }),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_x(px(8.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(uses(row))
                .children(expiry(row).map(|said| {
                    div()
                        .when(row.soon, |said| {
                            said.font_weight(theme::WEIGHT_SEMIBOLD)
                                .text_color(theme::palette().status_warning_fg)
                        })
                        .child(format!("· {said}"))
                })),
        )
        .child(seats(row).mt(px(16.0)))
        .children(users(row).map(|users| users.mt(px(16.0))))
        .child(
            div()
                .mt(px(20.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .children(active.then_some(copy))
                .child(remove),
        )
}

/// Une invitation de la liste : un clic la montre en grand.
pub fn line(row: &AdminInviteRow, cx: &mut Context<InvitesPage>) -> impl IntoElement {
    let card = &row.card;
    let active = card.status == AdminInviteStatus::Active;
    let phrase = match expiry(row) {
        Some(expiry) => format!("{}, {}", uses(row), expiry.to_lowercase()),
        None => uses(row),
    };
    let (id, url, copied) = (card.id.clone(), card.url.clone(), card.id.clone());
    let trailing = if active {
        IconButton::new(SharedString::from(format!("invite-line-copy-{}", card.id)), Icon::Copy)
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Ghost)
            .title(t!("adminInvites:copyLink"))
            .on_click(cx.listener(move |page, _, _, cx| {
                cx.stop_propagation();
                cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
                page.mark_copied(copied.clone(), cx);
                toast::show(cx, t!("adminInvites:copied"));
            }))
            .into_any_element()
    } else {
        status_tag(row).into_any_element()
    };
    div()
        .id(SharedString::from(format!("invite-line-{}", card.id)))
        .py(px(14.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .cursor_pointer()
        .on_click(cx.listener(move |page, _, _, cx| {
            page.chosen = Some(id.clone());
            cx.notify();
        }))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(pan::name(card.key.clone()).truncate())
                .child(pan::hint(phrase)),
        )
        .child(div().flex_none().child(trailing))
}

/// L'avis d'une suppression faite (ou refusée).
pub fn said(ok: bool, cx: &mut App) {
    toast::show(
        cx,
        t!(if ok {
            "adminInvites:deleted"
        } else {
            "adminInvites:deleteFailed"
        }),
    );
}
