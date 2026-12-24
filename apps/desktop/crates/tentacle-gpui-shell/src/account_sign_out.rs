//! « SE DÉCONNECTER ? » (H-14, variante A de `vague4h/direct/H14-MAQUETTE.md`, en attendant le
//! choix de Damien) : la fenêtre de confirmation du kit (mêmes mesures que `ConfirmDialog`) dit à
//! quel serveur on est relié — l'adresse EXACTE (H-16) — et, devant un serveur Tentacle, une case
//! DÉCOCHÉE d'office : « Oublier aussi ce serveur sur cet appareil ». Décochée (le geste de CEF) :
//! le compte se ferme et la connexion de CE serveur s'ouvre (le moteur, `connect/entry`, H-13) ;
//! cochée : le serveur est oublié aussi (`session/changeServer`), le champ « votre serveur ».
use std::rc::Rc;

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use tentacle_client::{DirectFamilyAnswer, DirectFamilyIntent, FamilyAnswer, FamilyIntent, SessionIntent, SessionMode};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal, toast};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, engine, i18n, icon, route, session};

/// Le geste appartient à la coquille ; le menu du compte et les réglages l'appellent (`BarAction::SignOut`).
/// Rien à proposer sans session.
pub(crate) fn install(cx: &mut App) {
    bar::provide_when(
        cx,
        BarAction::SignOut,
        |cx| session::view(cx).is_some(),
        |_, _, cx| ask(cx),
    );
}

/// D'abord « Se déconnecter ? » (H-14), puis la session du moteur se ferme — et, si la case est cochée, le
/// serveur est oublié — et l'app revient à la connexion que le moteur désigne (H-13).
pub(crate) fn ask(cx: &mut App) {
    let Some(view) = session::view(cx) else {
        return;
    };
    // La case « oublier ce serveur » : devant un serveur Tentacle, hors séance de profil.
    let offer_forget = view.mode == SessionMode::Server && session::profile_session(cx).is_none();
    let name = view.user_name.clone();
    let on_sign_out: OnSignOut = std::rc::Rc::new(move |forget, cx| {
        let client = engine::client(cx);
        let name = name.clone();
        cx.spawn(async move |cx| {
            // En direct, le compte d'une famille : la déconnexion ne la dissout pas, et c'est DIT
            // (F-24). Le moteur répond de la famille ; avec un serveur, il refuse et rien n'est dit.
            let family = FamilyIntent::Direct(Box::new(DirectFamilyIntent::DirectFamily));
            let kept = matches!(
                client.ask(family).await,
                Ok(FamilyAnswer::Direct(DirectFamilyAnswer::DirectFamily(view))) if view.role.is_some()
            );
            let _ = client.ask(SessionIntent::Logout).await;
            if forget {
                let _ = client.ask(SessionIntent::ChangeServer).await;
            }
            cx.update(|cx| {
                crate::column::forget_last(cx);
                modal::close(cx);
                if kept {
                    toast::show(cx, i18n::tr_with("familyDirect:signedOutKept", &[("name", name)]));
                }
                route::navigate("/login", cx);
            });
        })
        .detach();
    });
    open(cx, &view.server_url, &view.user_name, offer_forget, on_sign_out);
}

/// Le geste choisi : `true` = oublier aussi le serveur.
pub type OnSignOut = Rc<dyn Fn(bool, &mut App)>;

pub struct SignOutDialog {
    title: SharedString,
    message: SharedString,
    /// La case n'existe que devant un serveur Tentacle, hors séance de profil.
    offer_forget: bool,
    forget: bool,
    pending: bool,
    on_sign_out: OnSignOut,
}

/// Ouvre la fenêtre. `server` : l'adresse de la session, `name` : son compte.
pub fn open(cx: &mut App, server: &str, name: &str, offer_forget: bool, on_sign_out: OnSignOut) {
    let message = i18n::tr_with(
        "auth:signOutMessage",
        &[
            ("server", tentacle_client::server_address_label(server)),
            ("name", name.to_owned()),
        ],
    );
    modal::open(cx, 420.0, move |_, cx| {
        cx.new(|_| SignOutDialog {
            title: i18n::tr("auth:signOutTitle").into(),
            message: message.into(),
            offer_forget,
            forget: false,
            pending: false,
            on_sign_out,
        })
        .into()
    });
}

impl SignOutDialog {
    fn forget_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let on = self.forget;
        let check = div()
            .mt(px(2.0))
            .size(px(16.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.0))
            .border_1()
            .border_color(if on { p.accent } else { p.border_strong })
            .when(on, |b| b.bg(p.accent))
            .children(on.then(|| icon(Icon::Check, px(12.0), theme::hex(0xFFFFFF))));
        div()
            .id("sign-out-forget")
            .mt(px(16.0))
            .flex()
            .items_start()
            .gap(px(10.0))
            .cursor_pointer()
            .child(check)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .text_color(p.text_primary)
                            .child(i18n::tr("auth:signOutForgetServer")),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .line_height(px(18.0))
                            .text_color(p.text_tertiary)
                            .child(i18n::tr("auth:signOutForgetServerHint")),
                    ),
            )
            .on_click(cx.listener(|dialog, _, _, cx| {
                if !dialog.pending {
                    dialog.forget = !dialog.forget;
                    cx.notify();
                }
            }))
    }
}

impl Render for SignOutDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let cancel = Button::new("sign-out-cancel", i18n::tr("common:cancel"))
            .variant(ButtonVariant::Soft)
            .disabled(self.pending)
            .on_click(|_, _, cx| modal::close(cx));
        // Le geste qui oublie le serveur se dit en rouge ; le geste ordinaire reste l'action principale.
        let confirm = Button::new("sign-out-confirm", i18n::tr("auth:signOutConfirm"))
            .variant(if self.forget {
                ButtonVariant::Danger
            } else {
                ButtonVariant::Solid
            })
            .disabled(self.pending)
            .on_click(cx.listener(|dialog, _, _, cx| {
                dialog.pending = true;
                cx.notify();
                (dialog.on_sign_out)(dialog.forget, cx);
            }));
        div()
            .p(px(24.0))
            .child(
                div()
                    .font_family(theme::FONT_DISPLAY)
                    .text_scale(theme::HEADING_3)
                    .text_color(p.text_primary)
                    .child(self.title.clone()),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_tertiary)
                    .child(self.message.clone()),
            )
            .when(self.offer_forget, |body| body.child(self.forget_row(cx)))
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(cancel)
                    .child(confirm),
            )
    }
}
