//! Une invitation (`InviteCard.tsx`) : la clé, son statut, la jauge des utilisations, l'échéance
//! (en orange sous 24 h), qui l'a créée et quand, qui s'en est servi, « Copier le lien », la corbeille.
use gpui::{
    App, ClipboardItem, Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px, relative,
};
use tentacle_client::{AdminInviteRow, AdminInviteStatus};
use tentacle_gpui_kit::components::{panel, tip, toast};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::InvitesPage;
use crate::kit::{self, Tone};

/// Les utilisateurs montrés avant « +N ».
const SHOWN: usize = 6;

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

/// « 2 / 5 utilisations » et la jauge (grise une fois l'invitation éteinte) ; à usage unique, une phrase.
fn uses(row: &AdminInviteRow) -> Div {
    let p = theme::palette();
    let card = &row.card;
    if card.max_uses == 1 {
        let key = if card.current_uses > 0 {
            "usesSingleUsed"
        } else {
            "usesSingleUnused"
        };
        return div()
            .text_size(px(14.0))
            .text_color(p.text_secondary)
            .child(t!(&format!("adminInvites:{key}")));
    }
    let active = card.status == AdminInviteStatus::Active;
    let fill = div().h_full().w(relative(row.ratio as f32)).rounded(theme::RADIUS_PILL);
    let fill = if active {
        fill.bg(theme::gauge_gradient())
    } else {
        fill.bg(p.text_quaternary)
    };
    div()
        .child(div().text_size(px(14.0)).text_color(p.text_secondary).child(t!(
            "adminInvites:usesCount",
            current = card.current_uses,
            max = card.max_uses
        )))
        .child(
            div()
                .mt(px(6.0))
                .h(px(4.0))
                .w_full()
                .rounded(theme::RADIUS_PILL)
                .bg(p.gauge_track)
                .child(fill),
        )
}

/// Qui s'en est servi : une pastille par nom (six au plus), puis « +N ».
fn users(row: &AdminInviteRow) -> Option<Div> {
    let usages = &row.card.usages;
    if usages.is_empty() {
        return None;
    }
    let p = theme::palette();
    let mut list = div().flex().flex_wrap().gap(px(6.0));
    for usage in usages.iter().take(SHOWN) {
        let letter = usage
            .username
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_subtle)
                .py(px(2.0))
                .pl(px(2.0))
                .pr(px(10.0))
                .text_size(px(12.0))
                .text_color(p.text_secondary)
                .child(
                    div()
                        .size(px(22.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.fill_medium)
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(letter),
                )
                .child(usage.username.clone()),
        );
    }
    if usages.len() > SHOWN {
        list = list.child(
            div()
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_subtle)
                .px(px(10.0))
                .py(px(2.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_tertiary)
                .child(t!("adminInvites:moreUsers", count = usages.len() - SHOWN)),
        );
    }
    Some(list)
}

pub fn card(row: &AdminInviteRow, page: &InvitesPage, cx: &mut Context<InvitesPage>) -> Div {
    let p = theme::palette();
    let card = &row.card;
    let active = card.status == AdminInviteStatus::Active;
    let tone = match card.status {
        AdminInviteStatus::Active => Tone::Success,
        AdminInviteStatus::Expired => Tone::Neutral,
        AdminInviteStatus::Exhausted => Tone::Brand,
    };
    let copied = page.copied.as_deref() == Some(card.id.as_str());
    let mut dates = div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .text_size(px(12.0))
        .text_color(p.text_tertiary);
    if let Some(expiry) = &row.expiry {
        dates = dates.child(
            div()
                .when(row.soon, |line| {
                    line.font_weight(FontWeight::MEDIUM).text_color(p.status_warning_fg)
                })
                .child(line_text(&expiry.key, expiry.when.as_deref(), None)),
        );
    }
    dates = dates.child(line_text(
        &row.created.key,
        row.created.when.as_deref(),
        row.created.name.as_deref(),
    ));
    let url = card.url.clone();
    let id = card.id.clone();
    let copy = div()
        .id(gpui::ElementId::Name(format!("invite-copy-{}", card.id).into()))
        .min_w_0()
        .flex_1()
        .h(px(40.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.cta_secondary_bg)
        .hover(|style| style.bg(theme::palette().cta_secondary_bg_hover))
        .text_size(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.cta_secondary_fg)
        .cursor_pointer()
        .child(icon(
            if copied { Icon::Check } else { Icon::Copy },
            px(16.0),
            p.cta_secondary_fg,
        ))
        .child(if copied {
            t!("adminInvites:copied")
        } else {
            t!("adminInvites:copyLink")
        })
        .on_click(cx.listener(move |page, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
            page.mark_copied(id.clone(), cx);
        }));
    let removed = row.clone();
    let trash_group = format!("invite-trash-{}", card.id);
    let trash = div()
        .id(gpui::ElementId::Name(trash_group.clone().into()))
        .group(trash_group.clone())
        .size(px(40.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.cta_secondary_bg)
        .hover(|style| style.bg(theme::palette().danger_surface))
        .cursor_pointer()
        .tooltip(tip(t!("adminInvites:deleteConfirm")))
        .child(
            icon(Icon::Trash, px(16.0), p.cta_secondary_fg)
                .group_hover(trash_group, |style| style.text_color(theme::palette().status_error_fg)),
        )
        .on_click(cx.listener(move |page, _, _, cx| page.ask_delete(removed.clone(), cx)));
    panel()
        .relative()
        .h_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(16.0))
        .when(page.highlight.as_deref() == Some(card.id.as_str()), |card| {
            card.border_2().border_color(p.accent)
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    // Coupé, le code se lit entier au survol (H-6).
                    tentacle_gpui_kit::components::clipped(
                        gpui::ElementId::Name(format!("invite-key-{}", card.id).into()),
                        card.key.clone(),
                    )
                    .font_family(tentacle_gpui_kit::theme::FONT_MONO)
                    .text_size(px(13.0))
                    .text_color(if active { p.text_primary } else { p.text_tertiary }),
                )
                .child(kit::pill(
                    tone,
                    t!(&format!("adminInvites:status_{}", status_key(card.status))),
                    true,
                )),
        )
        .child(uses(row))
        .child(dates)
        .children(users(row))
        .child(
            div()
                .mt_auto()
                .pt(px(4.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(if active {
                    copy
                } else {
                    div().id("invite-spacer").flex_1()
                })
                .child(trash),
        )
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
