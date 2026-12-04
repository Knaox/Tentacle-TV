//! « Qui regarde ? » SANS SERVEUR (`ErrorScreen` + `UnreachableExits.tsx`, règle `pickerUnreachableExits`) —
//! décision de Damien du 29/11 : la règle du 21/10 TIENT, hors ligne il n'y a que le compte de l'appareil, et
//! le code PIN ne se vérifie que chez le serveur. L'écran ne montre donc pas une rangée de profils qui ne
//! s'ouvrent pas : il DIT que le serveur ne répond pas, et offre ses sorties — « Réessayer », « Continuer hors
//! ligne » (seulement si le compte de l'appareil garde ici un titre complet : le MOTEUR en décide) et « Se
//! déconnecter ». « Sans serveur » : le moteur l'a constaté (hors ligne de lui-même) ; un choix refusé faute
//! de serveur relance sa sonde, sans rien conclure de lui-même.
use gpui::{Context, Div, ParentElement, Styled, Subscription, Task, Window, div, px};
use tentacle_client::{
    Client, OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent, OfflineKeepRight,
    OfflinePickerUnreachableInput, OfflineRightsAnswer, OfflineRightsIntent, OfflineStatus, SessionIntent,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::{Icon, connectivity, engine, route, t, theme};

use super::ops::Mode;
use super::screen::WhoIsWatching;
use crate::text::tracked_line;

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

/// Le compte de l'appareil garde-t-il ici un titre complet ? `None` : le moteur ne le sait pas (fermé).
async fn has_content(client: &Client) -> Option<bool> {
    let intent = OfflineIntent::Engine(Box::new(OfflineEngineIntent::List));
    match client.ask(intent).await {
        Ok(OfflineAnswer::Engine(answer)) => match *answer {
            OfflineEngineAnswer::List(entries) => {
                Some(entries.iter().any(|entry| entry.file.status == OfflineStatus::Complete))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Les sorties, décidées par le moteur (`pickerUnreachableExits`) : le bureau a le hors ligne.
async fn go_offline_offered(client: Client) -> bool {
    let input = OfflinePickerUnreachableInput {
        offline_supported: true,
        // Le droit du compte n'est pas relu ici : sans mot retenu, le contenu gardé décide.
        keep_right: OfflineKeepRight::Unknown,
        has_content: has_content(&client).await,
    };
    let intent = OfflineIntent::Rights(Box::new(OfflineRightsIntent::PickerUnreachableExits { input }));
    match client.ask(intent).await {
        Ok(OfflineAnswer::Rights(answer)) => {
            matches!(*answer, OfflineRightsAnswer::PickerUnreachableExits(exits) if exits.go_offline)
        }
        _ => false,
    }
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
        let (client, mode) = (engine::client(cx), self.mode);
        self.unreachable.relisting = Some(cx.spawn(async move |view, cx| {
            let fresh = super::ops::listing(client, mode).await;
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
        super::opened_in_this_process();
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

    /// L'écran (`ErrorScreen`) : le titre, la phrase, « Réessayer », puis les sorties (`mt-6 gap-3`).
    pub(super) fn unreachable_screen(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let exit = |button: Button, hint: String| {
            div().flex().flex_col().items_center().child(button).child(
                div()
                    .mt(px(6.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_tertiary)
                    .child(hint),
            )
        };
        let go_offline = (self.unreachable.go_offline == Some(true)).then(|| {
            exit(
                Button::new("profiles.go-offline", t!("profilePicker:unreachable.goOffline"))
                    .variant(ButtonVariant::Solid)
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
        div()
            .flex()
            .flex_col()
            .items_center()
            .child(tracked_line(
                t!("profilePicker:whoIsWatching"),
                super::view::TITLE_SMALL,
                p.text_primary,
                window,
            ))
            .child(
                div()
                    .mt(px(12.0))
                    .max_w(px(448.0))
                    .text_center()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(t!("profilePicker:refusal.offline")),
            )
            .child(
                div().mt(px(24.0)).child(
                    Button::new("profiles.retry", t!("profilePicker:retry"))
                        .variant(ButtonVariant::Soft)
                        .on_click(cx.listener(|view, _, _, cx| view.retry(cx))),
                ),
            )
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .children(go_offline)
                    .child(sign_out),
            )
    }
}
