//! Une entrée de la vue d'ensemble (`AttentionEntry.tsx`) : l'icône dans sa tuile, un titre, UNE
//! phrase, UNE action, le détail replié. Une recommandation se masque (préférence du COMPTE, par le
//! moteur : `accounts.setHint`) ; masquée, elle se montre en retrait avec « Rétablir » pour seul geste.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AccountPrefsIntent, AccountsIntent};
use tentacle_gpui_kit::{Icon, engine, icon, route, t, theme};

use super::copy::{EntryAction, entry_action, entry_text, has_text_details};
use super::details::{entry_icon, has_link_details, link_details, text_details};
use super::{OverviewPage, jellyfin_details};

/// Ce qu'une entrée montre : son identifiant, sa variante, ses éléments, son rang.
pub struct Entry<'a> {
    pub id: String,
    pub variant: Option<&'a str>,
    pub items: &'a [String],
    pub blocking: bool,
    /// La clé de masquage (recommandations seulement).
    pub hint: Option<&'static str>,
    pub hidden: bool,
}

pub fn render(entry: Entry<'_>, page: &OverviewPage, cx: &mut Context<OverviewPage>) -> Div {
    let p = theme::palette();
    let values = page.values(entry.items);
    let params: Vec<(&str, String)> = values.iter().map(|(name, value)| (*name, value.clone())).collect();
    let id = entry.id.clone();
    let title = entry_text(&id, entry.variant, "title", &params);
    let body = entry_text(&id, entry.variant, "body", &params);
    let action = entry_action(&id);
    let open = page.open.contains(&id);
    let foldable = !matches!(action, EntryAction::Toggle { .. }) && (has_text_details(&id) || has_link_details(&id));
    let (tile, ink) = match (entry.hidden, entry.blocking) {
        (true, _) => (p.fill_soft, p.text_tertiary),
        (false, true) => (p.status_error_bg, p.status_error_fg),
        (false, false) => (p.accent_soft, p.accent),
    };
    let mut text = div()
        .min_w_0()
        .flex_1()
        .child(
            div()
                .pt(px(6.0))
                .when(entry.hint.is_some(), |heading| heading.pr(px(112.0)))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if entry.hidden { p.text_secondary } else { p.text_primary })
                .child(title.clone()),
        )
        .child(
            div()
                .mt(px(4.0))
                .max_w(px(768.0))
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_tertiary)
                .child(body),
        );
    if !entry.hidden {
        let mut actions = div()
            .mt(px(12.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(action_button(&id, action, open, cx));
        if foldable {
            actions = actions.child(quiet_toggle(&id, open, cx));
        }
        text = text.child(actions);
        if open {
            let details = if has_text_details(&id) {
                text_details(entry_text(&id, entry.variant, "details", &params))
            } else if has_link_details(&id) {
                let check = page
                    .overview_links()
                    .and_then(|links| links.iter().find(|check| check.id == id.as_str()));
                link_details(check, entry.variant)
            } else if id == "jellyfin" {
                jellyfin_details::render(entry.items)
            } else {
                div()
            };
            text = text.child(div().mt(px(12.0)).child(details));
        }
    }
    let mut row = div()
        .relative()
        .flex()
        .gap(px(12.0))
        .px(px(20.0))
        .py(px(16.0))
        .child(
            div()
                .mt(px(2.0))
                .size(px(36.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_MD)
                .bg(tile)
                .child(icon(entry_icon(&id, entry.variant), px(18.0), ink)),
        )
        .child(text);
    if let Some(hint) = entry.hint {
        row = row.child(dismiss_button(hint, entry.hidden, &title, cx));
    }
    row
}

/// `lg-content-control btn btn-soft btn-sm` : l'unique action, son chevron.
fn action_button(id: &str, action: EntryAction, open: bool, cx: &mut Context<OverviewPage>) -> impl IntoElement {
    let p = theme::palette();
    let (label, caret) = match action {
        EntryAction::Link { label, .. } => (label, Icon::CaretRightBold),
        EntryAction::Anchor { label, .. } => (label, Icon::CaretDownBold),
        EntryAction::Toggle { label, hide } => (if open { hide } else { label }, Icon::CaretDownBold),
    };
    let key = id.to_owned();
    div()
        .id(gpui::ElementId::Name(format!("admin-entry-action-{id}").into()))
        .h(px(32.0))
        .px(px(13.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.cta_secondary_bg)
        .hover(|style| style.bg(theme::palette().cta_secondary_bg_hover))
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.cta_secondary_fg)
        .cursor_pointer()
        .child(t!(&format!("adminOverview:{label}")))
        .child(icon(caret, px(14.0), p.text_tertiary))
        .on_click(cx.listener(move |page, _, _, cx| match action {
            EntryAction::Link { section, .. } => route::navigate(format!("/admin/{section}").as_str(), cx),
            EntryAction::Anchor { .. } => page.scroll_to_server_card(cx),
            EntryAction::Toggle { .. } => page.toggle(&key, cx),
        }))
}

/// « Détails » (`btn btn-ghost btn-sm`) et son chevron qui se retourne.
fn quiet_toggle(id: &str, open: bool, cx: &mut Context<OverviewPage>) -> impl IntoElement {
    let p = theme::palette();
    let key = id.to_owned();
    div()
        .id(gpui::ElementId::Name(format!("admin-entry-details-{id}").into()))
        .h(px(32.0))
        .px(px(13.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .hover(|style| style.bg(theme::palette().cta_ghost_bg_hover))
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .cursor_pointer()
        .child(t!("adminOverview:details"))
        .child(icon(
            if open { Icon::CaretUp } else { Icon::CaretDownBold },
            px(14.0),
            p.text_secondary,
        ))
        .on_click(cx.listener(move |page, _, _, cx| page.toggle(&key, cx)))
}

/// « Masquer » / « Rétablir » (`btn btn-ghost btn-sm`, en haut à droite) : une préférence du compte.
fn dismiss_button(hint: &'static str, hidden: bool, title: &str, cx: &mut Context<OverviewPage>) -> impl IntoElement {
    let p = theme::palette();
    let label = if hidden {
        t!("adminOverview:restoreLabel", title = title.to_owned())
    } else {
        t!("adminOverview:dismissLabel", title = title.to_owned())
    };
    div()
        .id(gpui::ElementId::Name(format!("admin-entry-dismiss-{hint}").into()))
        .absolute()
        .right(px(12.0))
        .top(px(12.0))
        .h(px(32.0))
        .px(px(13.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .hover(|style| style.bg(theme::palette().cta_ghost_bg_hover))
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .cursor_pointer()
        .tooltip(tentacle_gpui_kit::components::tip(label))
        .child(icon(
            if hidden { Icon::Eye } else { Icon::EyeSlash },
            px(14.0),
            p.text_secondary,
        ))
        .child(if hidden {
            t!("adminOverview:restore")
        } else {
            t!("adminOverview:dismiss")
        })
        .on_click(cx.listener(move |_, _, _, cx| {
            let client = engine::client(cx);
            let intent = AccountsIntent::Prefs(AccountPrefsIntent::SetHint {
                hint: hint.to_owned(),
                dismissed: !hidden,
                mark: None,
            });
            cx.spawn(async move |page, cx| {
                let _ = client.ask(intent).await;
                let _ = page.update(cx, |page, cx| page.reload(cx));
            })
            .detach();
        }))
}
