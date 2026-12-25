//! Compte et sécurité › « Cet appareil » et « Zone de danger » (`SettingsSecurity.tsx`,
//! `ChangeServerSection.tsx`, `useProfileActions.ts`) : « Changer de serveur » (confirmé, rouge),
//! « Vider le cache » (confirmé), « Supprimer le compte » (rouge ; refusé d'emblée à un
//! administrateur). Les trois passent par la confirmation du kit ; le moteur fait le geste.
use gpui::{AnyElement, Context, IntoElement};
use tentacle_client::{AccountActionAnswer, AccountActionIntent, AccountsAnswer, AccountsIntent, SessionIntent};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, ConfirmSpec, confirm_dialog, modal, toast};
use tentacle_gpui_kit::{engine, route, session, t};

use super::page::SettingsPage;

/// Les trois dialogues sont ROUGES (`ConfirmDialog … danger`).
fn spec(title: String, message: String, confirm: String, cancel: String) -> ConfirmSpec {
    ConfirmSpec {
        title: title.into(),
        message: message.into(),
        confirm: confirm.into(),
        cancel: cancel.into(),
        danger: true,
    }
}

impl SettingsPage {
    /// « Se déconnecter » : la fenêtre de confirmation est celle du menu du compte.
    pub(super) fn sign_out_button(&self) -> AnyElement {
        Button::new("settings.signOut", t!("profile:signOut"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .on_click(|_, window, cx| {
                bar::run(BarAction::SignOut, None, window, cx);
            })
            .into_any_element()
    }

    /// « Changer de serveur » : le moteur dit au revoir au serveur et l'oublie, puis la connexion.
    pub(super) fn change_server_button(&self) -> AnyElement {
        Button::new("settings.changeServer", t!("profile:changeServer"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .on_click(|_, _, cx| {
                let words = spec(
                    t!("profile:changeServerTitle"),
                    t!("profile:changeServerMessage"),
                    t!("profile:changeServer"),
                    t!("common:cancel"),
                );
                confirm_dialog(cx, words, |dialog, _, cx| {
                    dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
                    let client = engine::client(cx);
                    cx.spawn(async move |cx| {
                        let _ = client.ask(SessionIntent::ChangeServer).await;
                        cx.update(|cx| {
                            modal::close(cx);
                            route::navigate("/login", cx);
                        });
                    })
                    .detach();
                });
            })
            .into_any_element()
    }

    /// « Vider le cache » : les réponses et les images gardées de l'app oubliées ; la session et la langue
    /// restent (`clearLocalCache` garde `KEPT_ON_CACHE_CLEAR`), puis la page se relit.
    pub(super) fn clear_cache_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let page = cx.entity().downgrade();
        Button::new("settings.clearCache", t!("profile:clearCacheConfirm"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| {
                let page = page.clone();
                let words = spec(
                    t!("profile:clearCacheTitle"),
                    t!("profile:clearCacheKeepsSessionMessage"),
                    t!("profile:clearCacheConfirm"),
                    t!("profile:clearCacheCancel"),
                );
                confirm_dialog(cx, words, move |_, _, cx| {
                    modal::close(cx);
                    engine::invalidate_all(cx);
                    tentacle_gpui_kit::images::clear_disk_cache();
                    page.update(cx, |page, cx| page.reload_documents(cx)).ok();
                    cx.refresh_windows();
                });
            })
            .into_any_element()
    }

    /// « Supprimer le compte » : un administrateur ne le peut pas (l'avis le dit) ; sinon, confirmé,
    /// le serveur supprime, la session se ferme, la connexion.
    pub(super) fn delete_account_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let admin = session::view(cx).is_some_and(|view| view.is_admin);
        Button::new("settings.deleteAccount", t!("profile:deleteAccountConfirm"))
            .variant(ButtonVariant::Danger)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| {
                if admin {
                    toast::failed(cx, t!("profile:deleteAccountAdminError"));
                    return;
                }
                let words = spec(
                    t!("profile:deleteAccountTitle"),
                    t!("profile:deleteAccountMessage"),
                    t!("profile:deleteAccountConfirm"),
                    t!("profile:deleteAccountCancel"),
                );
                confirm_dialog(cx, words, |dialog, _, cx| {
                    dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
                    let client = engine::client(cx);
                    cx.spawn(async move |cx| {
                        let intent = AccountsIntent::Action(AccountActionIntent::DeleteAccount);
                        let done = client.ask(intent).await;
                        let deleted = matches!(done, Ok(AccountsAnswer::Action(AccountActionAnswer::DeleteAccount)));
                        if deleted {
                            let _ = client.ask(SessionIntent::Logout).await;
                        }
                        cx.update(|cx| {
                            modal::close(cx);
                            match (deleted, &done) {
                                (true, _) => {
                                    toast::show(cx, t!("profile:deleteAccountSuccess"));
                                    route::navigate("/login", cx);
                                }
                                (false, Err(refused))
                                    if refused.code.contains("forbidden") || refused.code.contains("403") =>
                                {
                                    toast::failed(cx, t!("profile:deleteAccountAdminError"));
                                }
                                _ => toast::failed(cx, t!("profile:deleteAccountError")),
                            }
                        });
                    })
                    .detach();
                });
            })
            .into_any_element()
    }
}
