//! Compte et sécurité › « Comptes liés » (`LinkedAccounts.tsx`) : TMDB (session invitée : activer,
//! délier) puis la synchronisation des notes (comptes, « Resynchroniser maintenant »). Gestes du
//! moteur (`accounts/accountAction` : `linkedAccounts`, `linkTmdb`, `resyncRatings`), état relu.
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use tentacle_client::{
    AccountActionAnswer, AccountActionIntent, AccountsAnswer, AccountsIntent, Client, LinkedAccounts,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::engine::{self, Refused};
use tentacle_gpui_kit::{t, theme};

use super::line::{line_title, line_with, lines};
use super::page::SettingsPage;

pub async fn read_linked(client: Client) -> Result<LinkedAccounts, Refused> {
    ask(client, AccountActionIntent::LinkedAccounts).await
}

async fn ask(client: Client, intent: AccountActionIntent) -> Result<LinkedAccounts, Refused> {
    match client.ask(AccountsIntent::Action(intent)).await? {
        AccountsAnswer::Action(
            AccountActionAnswer::LinkedAccounts { accounts }
            | AccountActionAnswer::LinkTmdb { accounts }
            | AccountActionAnswer::ResyncRatings { accounts },
        ) => Ok(accounts),
        _ => Err(Refused::internal()),
    }
}

/// Une ligne : le titre, ce qu'elle dit, son bouton.
fn sub(title: String, body: gpui::Div, button: Button) -> AnyElement {
    line_with(
        div().child(line_title(title)).child(
            body.max_w(px(560.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(theme::palette().text_tertiary),
        ),
        Some(button.into_any_element()),
    )
    .into_any_element()
}

impl SettingsPage {
    pub(super) fn linked_accounts(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = theme::palette();
        let linked = self.docs.linked.get()?.clone();
        let tmdb_text = div()
            .child(if linked.tmdb_configured {
                t!("preferences:persoTmdbHint")
            } else {
                t!("preferences:persoTmdbUnavailable")
            })
            .children(linked.tmdb_linked.then(|| {
                div()
                    .mt(px(4.0))
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .text_color(p.status_success_fg)
                    .child(t!("preferences:persoTmdbLinked"))
            }));
        let link = !linked.tmdb_linked;
        let tmdb_button = Button::new(
            "settings.linked.tmdb",
            if linked.tmdb_linked {
                t!("preferences:persoUnlink")
            } else {
                t!("preferences:persoTmdbCreate")
            },
        )
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .disabled(!linked.tmdb_configured)
        .on_click(cx.listener(move |page, _, _, cx| page.linked_gesture(AccountActionIntent::LinkTmdb { link }, cx)));
        let counts = t!(
            "preferences:persoSyncCounts",
            synced = linked.synced as i64,
            pending = linked.pending as i64,
            failed = linked.failed as i64
        );
        let sync_text = div().child(counts).children((linked.failed > 0.0).then(|| {
            div()
                .mt(px(4.0))
                .text_color(p.status_error_fg)
                .child(t!("preferences:persoSyncFailedHint"))
        }));
        let sync_button = Button::new("settings.linked.resync", t!("preferences:persoSyncNow"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .on_click(cx.listener(|page, _, _, cx| page.linked_gesture(AccountActionIntent::ResyncRatings, cx)));
        Some(
            lines([
                sub(t!("preferences:persoTmdbTitle"), tmdb_text, tmdb_button),
                sub(t!("preferences:persoSyncTitle"), sync_text, sync_button),
            ])
            .into_any_element(),
        )
    }

    fn linked_gesture(&mut self, intent: AccountActionIntent, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let read = ask(client, intent).await;
            let _ = page.update(cx, |page, cx| {
                if let Ok(read) = read {
                    page.docs.linked.set(read);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
