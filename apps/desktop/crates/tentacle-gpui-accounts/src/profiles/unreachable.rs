//! « Qui regarde ? » SANS SERVEUR (`ErrorScreen` + `UnreachableExits.tsx`, règle `pickerUnreachableExits`) —
//! décision de Damien du 29/11 : la règle du 21/10 TIENT, hors ligne il n'y a que le compte de l'appareil, et
//! le code PIN ne se vérifie que chez le serveur. L'écran ne montre donc pas une rangée de profils qui ne
//! s'ouvrent pas : il DIT que le serveur ne répond pas, et offre ses sorties — « Réessayer », « Continuer hors
//! ligne » (seulement si le compte de l'appareil garde ici un titre complet : le MOTEUR en décide) et « Se
//! déconnecter ». « Sans serveur » : le moteur l'a constaté (hors ligne de lui-même) ; un choix refusé faute
//! de serveur relance sa sonde, sans rien conclure de lui-même.
use gpui::{Context, Div, ParentElement, Styled, Subscription, Task, Window, div, px};
use tentacle_client::{Client, FamilyWhoAnswer, FamilyWhoIntent, RetryPhase, SessionIntent};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, SEA, TitleSize, great_mascot, retry_note, title,
};
use tentacle_gpui_kit::theme::{self, Scope};
use tentacle_gpui_kit::{Icon, connectivity, engine, route, t};

use super::Mode;
use super::model::listing_of;
use super::ops;
use super::screen::WhoIsWatching;
use crate::auth::{form_width, halves, lead};

/// Ce que l'écran sait du serveur injoignable.
#[derive(Default)]
pub(super) struct Unreachable {
    /// Le passage hors ligne pour lequel les sorties ont été lues.
    episode: Option<u64>,
    /// « Continuer hors ligne » s'offre ; `None` : le moteur n'a pas encore répondu.
    go_offline: Option<bool>,
    reading: Option<Task<()>>,
    relisting: Option<Task<()>>,
    _connectivity: Option<Subscription>,
}

/// « Continuer hors ligne » s'offre-t-il ? Le moteur le sait : le compte de l'appareil garde ici un
/// titre complet, et aucun serveur ne lui a refusé d'en garder.
async fn go_offline_offered(client: Client) -> bool {
    let intent = FamilyWhoIntent::WhoExits { has_content: None };
    matches!(ops::who(&client, intent).await, Ok(FamilyWhoAnswer::WhoExits(exits)) if exits.go_offline)
}

impl WhoIsWatching {
    /// Suit la connectivité du moteur (à poser une fois, à la naissance de l'écran).
    pub(super) fn watch_connectivity(&mut self, cx: &mut Context<Self>) {
        self.unreachable._connectivity = Some(connectivity::observe(cx, Self::follow_connectivity));
        self.follow_connectivity(cx);
    }

    fn follow_connectivity(&mut self, cx: &mut Context<Self>) {
        let episode = connectivity::auto_episode(cx);
        if episode == self.unreachable.episode {
            return;
        }
        let back = self.unreachable.episode.is_some() && episode.is_none();
        self.unreachable.episode = episode;
        self.unreachable.go_offline = None;
        self.unreachable.reading = episode.map(|_| {
            let client = engine::client(cx);
            cx.spawn(async move |view, cx| {
                let offered = go_offline_offered(client).await;
                let _ = view.update(cx, |view, cx| {
                    view.unreachable.go_offline = Some(offered);
                    cx.notify();
                });
            })
        });
        // Le serveur revenu : la liste se relit (le miroir montré n'était plus sûr).
        if back {
            // L'avis d'un choix refusé faute de serveur ne vaut plus.
            self.notice = None;
            if self.listing.get().is_some() {
                self.relist(cx);
            }
        }
        cx.notify();
    }

    /// Relit la liste — à l'ouverture, avec la question de l'ouverture (`refreshed`).
    fn relist(&mut self, cx: &mut Context<Self>) {
        if !self.at_launch {
            return self.reload(cx);
        }
        let client = engine::client(cx);
        self.unreachable.relisting = Some(cx.spawn(async move |view, cx| {
            let fresh = ops::fresh(&client).await.map(|fresh| listing_of(&fresh.board));
            let _ = view.update(cx, |view, cx| view.refreshed(fresh, cx));
        }));
    }

    /// Le serveur ne répond pas (le moteur l'a constaté) : la rangée cède la place aux sorties. Avec
    /// un serveur seulement — en direct, les comptes de l'appareil se lisent sans réseau.
    pub(super) fn server_unreachable(&self) -> bool {
        self.mode == Mode::Server && self.unreachable.episode.is_some() && self.entering.is_none()
    }

    /// Un choix refusé faute de serveur : le moteur resonde tout de suite (l'écran suit son verdict).
    pub(super) fn suspect_server(&mut self, cx: &mut Context<Self>) {
        // Un soupçon, pas le geste « Réessayer » : une sonde sans attente montrée.
        connectivity::probe(cx);
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        connectivity::retry(cx);
        if self.listing.get().is_none() {
            self.relist(cx);
        }
    }

    /// « Continuer hors ligne » : l'app, au nom du compte de l'appareil (une séance de profil gardée y
    /// revient d'elle-même au passage hors ligne, et le message de passage le dit).
    fn go_offline(&mut self, cx: &mut Context<Self>) {
        if self.overlay {
            super::switch::close(cx);
            return;
        }
        super::launch::settle(cx);
        route::replace(super::return_address(), cx);
    }

    /// « Se déconnecter » (pour un autre serveur, un autre compte) : comme le menu du compte.
    fn sign_out(&mut self, cx: &mut Context<Self>) {
        if self.overlay {
            super::switch::close(cx);
        }
        let client = engine::client(cx);
        cx.spawn(async move |_, cx| {
            let _ = client.ask(SessionIntent::Logout).await;
            cx.update(|cx| route::replace("/login", cx));
        })
        .detach();
    }

    /// L'écran : la grande mascotte éteinte, ce qui se passe, « Réessayer » et les sorties, chacune avec
    /// ce qu'elle entraîne. Aux couleurs du large, en calque sur l'app comme à l'ouverture.
    pub(super) fn unreachable_screen(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let exit = |button: Button, hint: String| {
            div().flex().items_center().gap(px(14.0)).child(button).child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(theme::palette().text_tertiary)
                    .child(hint),
            )
        };
        let phase = connectivity::retry_phase(cx);
        let width = form_width(window);
        div().absolute().inset_0().child(theme::scoped(Scope::Film(SEA), || {
            let go_offline = (self.unreachable.go_offline == Some(true)).then(|| {
                exit(
                    Button::new("profiles.go-offline", t!("profilePicker:unreachable.goOffline"))
                        .variant(ButtonVariant::Soft)
                        .icon(Icon::CloudSlash)
                        .on_click(cx.listener(|view, _, _, cx| view.go_offline(cx))),
                    t!("profilePicker:unreachable.goOfflineHint"),
                )
            });
            let sign_out = exit(
                Button::new("profiles.sign-out", t!("profilePicker:unreachable.signOut"))
                    .variant(ButtonVariant::Soft)
                    .icon(Icon::SignOut)
                    .on_click(cx.listener(|view, _, _, cx| view.sign_out(cx))),
                t!("profilePicker:unreachable.signOutHint"),
            );
            let retry = Button::new("profiles.retry", t!("mue:trouble.retry"))
                .variant(ButtonVariant::Solid)
                .size(ButtonSize::Large)
                .icon(Icon::ArrowClockwiseBold)
                .disabled(phase == Some(RetryPhase::Checking))
                .on_click(cx.listener(|view, _, _, cx| view.retry(cx)));
            let left = div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .text_color(theme::palette().text_primary)
                .child(
                    title(t!("mue:trouble.seaSilent"), TitleSize::D1)
                        .max_width(width)
                        .lines(3),
                )
                .child(lead(t!("profilePicker:refusal.offline")))
                .child(
                    div()
                        .my(px(8.0))
                        .flex()
                        .items_center()
                        .gap(px(14.0))
                        .child(retry)
                        .children(retry_note(phase)),
                )
                .children(go_offline)
                .child(sign_out);
            halves("profiles-unreachable", left, great_mascot().dimmed(true), window, cx).bg(theme::palette().surface_0)
        }))
    }
}
