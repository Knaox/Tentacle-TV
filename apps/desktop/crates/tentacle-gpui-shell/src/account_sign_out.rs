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
use tentacle_gpui_kit::components::{Button, ButtonVariant, CheckRow, dialog, modal, toast};
use tentacle_gpui_kit::{engine, i18n, route, session};

/// La fenêtre.
const WIDTH: f32 = 440.0;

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
    modal::open(cx, WIDTH, move |_, cx| {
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
        div().mt(px(14.0)).mx(px(-10.0)).child(
            CheckRow::new("sign-out-forget", i18n::tr("auth:signOutForgetServer"), self.forget)
                .hint(i18n::tr("auth:signOutForgetServerHint"))
                .disabled(self.pending)
                .on_click(cx.listener(|dialog, _, _, cx| {
                    dialog.forget = !dialog.forget;
                    cx.notify();
                })),
        )
    }
}

impl Render for SignOutDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .p(dialog::PAD)
            .child(dialog::title(self.title.clone(), WIDTH))
            .child(dialog::text(self.message.clone()))
            .when(self.offer_forget, |body| body.child(self.forget_row(cx)))
            .child(dialog::foot().child(cancel).child(confirm))
    }
}
