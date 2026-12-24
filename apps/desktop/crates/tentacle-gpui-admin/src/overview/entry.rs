//! Une entrée de la vue d'ensemble (`.ln` de la maquette) : son signe, un titre, UNE phrase ; à droite son
//! geste, le détail à déplier, et « Masquer » pour une recommandation (préférence du COMPTE, par le
//! moteur : `accounts.setHint`) ; masquée, elle se montre en retrait avec « Rétablir » pour seul geste.
use gpui::{Context, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::FluentBuilder, px};
use tentacle_client::{AccountPrefsIntent, AccountsIntent};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, engine, icon, route, t, theme};

use super::copy::{EntryAction, entry_action, entry_text, has_text_details};
use super::details::{entry_icon, has_link_details, link_details, text_details};
use super::{OverviewPage, jellyfin_details};
use crate::pan;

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

/// `first` : la première de sa famille porte le geste plein.
pub fn render(entry: Entry<'_>, first: bool, page: &OverviewPage, cx: &mut Context<OverviewPage>) -> Div {
    let p = theme::palette();
    let values = page.values(entry.items);
    let params: Vec<(&str, String)> = values.iter().map(|(name, value)| (*name, value.clone())).collect();
    let id = entry.id.clone();
    let title = entry_text(&id, entry.variant, "title", &params);
    let body = entry_text(&id, entry.variant, "body", &params);
    let action = entry_action(&id);
    let open = !entry.hidden && page.open.contains(&id);
    let foldable = !matches!(action, EntryAction::Toggle { .. }) && (has_text_details(&id) || has_link_details(&id));
    let ink = match (entry.hidden, entry.blocking) {
        (true, _) => p.text_tertiary,
        (false, true) => p.status_error_fg,
        (false, false) => p.text_secondary,
    };
    let mut gestures = pan::aside();
    if !entry.hidden {
        gestures = gestures.child(action_button(&id, action, open, first, cx));
        if foldable {
            gestures = gestures.child(quiet_toggle(&id, open, cx));
        }
    }
    if let Some(hint) = entry.hint {
        gestures = gestures.child(dismiss_button(hint, entry.hidden, &title, cx));
    }
    let details = open.then(|| {
        if has_text_details(&id) {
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
        }
    });
    let glyph = icon(entry_icon(&id, entry.variant), px(20.0), ink);
    div()
        .when(entry.hidden, |row| row.opacity(0.7))
        .child(pan::line(
            Some(glyph.into_any_element()),
            title.clone(),
            Some(body.into()),
            Some(gestures.into_any_element()),
        ))
        .children(details.map(|details| div().pl(px(36.0)).pb(px(14.0)).child(details)))
}

/// L'unique action d'une entrée.
fn action_button(
    id: &str,
    action: EntryAction,
    open: bool,
    first: bool,
    cx: &mut Context<OverviewPage>,
) -> impl IntoElement {
    let label = match action {
        EntryAction::Link { label, .. } | EntryAction::Anchor { label, .. } => label,
        EntryAction::Toggle { label, hide } => {
            if open {
                hide
            } else {
                label
            }
        }
    };
    let key = id.to_owned();
    Button::new(
        SharedString::from(format!("admin-entry-action-{id}")),
        t!(&format!("adminOverview:{label}")),
    )
    .size(ButtonSize::Small)
    .variant(if first {
        ButtonVariant::Solid
    } else {
        ButtonVariant::Soft
    })
    .on_click(cx.listener(move |page, _, _, cx| match action {
        EntryAction::Link { section, .. } => route::navigate(format!("/admin/{section}").as_str(), cx),
        EntryAction::Anchor { .. } => page.scroll_to_server_card(cx),
        EntryAction::Toggle { .. } => page.toggle(&key, cx),
    }))
}

/// « Détails », et son chevron qui se retourne.
fn quiet_toggle(id: &str, open: bool, cx: &mut Context<OverviewPage>) -> impl IntoElement {
    let key = id.to_owned();
    Button::new(
        SharedString::from(format!("admin-entry-details-{id}")),
        t!("adminOverview:details"),
    )
    .size(ButtonSize::Small)
    .variant(ButtonVariant::Ghost)
    .icon(if open { Icon::CaretUp } else { Icon::CaretDown })
    .on_click(cx.listener(move |page, _, _, cx| page.toggle(&key, cx)))
}

/// « Masquer » / « Rétablir » : une préférence du compte.
fn dismiss_button(hint: &'static str, hidden: bool, title: &str, cx: &mut Context<OverviewPage>) -> impl IntoElement {
    let (label, full) = if hidden {
        ("adminOverview:restore", "adminOverview:restoreLabel")
    } else {
        ("adminOverview:dismiss", "adminOverview:dismissLabel")
    };
    Button::new(SharedString::from(format!("admin-entry-dismiss-{hint}")), t!(label))
        .size(ButtonSize::Small)
        .variant(ButtonVariant::Ghost)
        .title(t!(full, title = title.to_owned()))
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
