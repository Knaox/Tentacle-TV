//! Les SORTIES de « Qui regarde ? » : l'arrivée dans un profil (le rideau), « Retour aux
//! profils », « Gérer les profils », « Annuler » — sur une route (l'ouverture) comme posé sur
//! l'app (« Changer de profil »).
use gpui::Context;
use tentacle_gpui_kit::route;

use super::model::Tile;
use super::screen::WhoIsWatching;

/// La page de la Famille (`FAMILY_SETTINGS_PATH`).
const FAMILY_SETTINGS: &str = "/settings/family";

impl WhoIsWatching {
    /// L'ARRIVÉE (`commitPick.ts`, `ProfileLaunchScreen.tsx`) : SON profil retrouvé depuis la
    /// barre — l'écran s'efface sur la page, rien ne bascule ; sinon le rideau tombe au nom du
    /// profil, sur la colonne ouverte à toute la fenêtre, puis l'app du profil se pose DESSOUS et il se lève.
    pub(super) fn arrive(&mut self, tile: Tile, switched: bool, cx: &mut Context<Self>) {
        let landing = self.landing.take();
        // « Ne plus proposer » a pu changer : « Changer de profil » et Réglages se relisent.
        super::offer::refresh(cx);
        if self.overlay && !switched {
            super::switch::close(cx);
            if let Some(landing) = landing {
                route::navigate(landing, cx);
            }
            return;
        }
        // Le rideau est le portrait ouvert : il prend sa place quand la colonne l'est, pas avant. D'un code tapé, il se fond.
        let (open, opening) = (self.entering.is_some(), self.opening_left());
        let to = match (landing, self.overlay) {
            (Some(landing), _) => landing.to_owned(),
            (None, true) => "/".to_owned(),
            (None, false) => super::return_address(),
        };
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(opening).await;
            let falls = cx.update(|cx| super::curtain::fall(tile, open, cx));
            if !falls.is_zero() {
                cx.background_executor().timer(falls).await;
            }
            cx.update(|cx| {
                super::switch::dismiss(cx);
                route::replace(to, cx);
            });
        })
        .detach();
    }

    /// « Retour aux profils » : le pavé se ferme, la destination de « Gérer » s'oublie.
    pub(super) fn back(&mut self, cx: &mut Context<Self>) {
        self.pin = None;
        self.landing = None;
        cx.notify();
    }

    /// « Gérer les profils » : la page de la Famille — à l'ouverture, SON profil d'abord
    /// (derrière son code) ; depuis sa session déjà ouverte, tout droit.
    pub(super) fn manage(&mut self, cx: &mut Context<Self>) {
        let Some(listing) = self.listing.get() else { return };
        if self.overlay {
            super::switch::close(cx);
            route::navigate(FAMILY_SETTINGS, cx);
            return;
        }
        if !self.at_launch {
            route::replace(FAMILY_SETTINGS, cx);
            return;
        }
        let own = listing
            .manager
            .as_ref()
            .and_then(|id| listing.tiles.iter().position(|tile| &tile.id == id));
        if let Some(index) = own {
            self.landing = Some(FAMILY_SETTINGS);
            self.pick(index, cx);
        }
    }

    /// Un compte DÉCONNECTÉ de l'appareil a été choisi : sa connexion, sur l'adresse exacte de son
    /// Jellyfin. Depuis un compte ouvert (« Changer de profil »), celui-ci se quitte d'abord — sa
    /// tuile et son jeton restent — et c'est la garde qui mène à la connexion : tant qu'une session
    /// est ouverte, `/login` renvoie à l'accueil (la tuile restait sans effet, F-20).
    pub(super) fn reconnect(&mut self, server_url: String, cx: &mut Context<Self>) {
        if tentacle_gpui_kit::session::view(cx).is_none() {
            crate::connect::sign_in_on(server_url, cx);
            return;
        }
        crate::connect::prepare_sign_in_on(server_url, cx);
        if self.overlay {
            super::switch::close(cx);
        }
        let client = tentacle_gpui_kit::engine::client(cx);
        cx.spawn(async move |_, _| {
            use tentacle_client::{AccountsIntent, DirectAccountsIntent};
            let _ = client
                .ask(AccountsIntent::Direct(DirectAccountsIntent::DirectLeave))
                .await;
        })
        .detach();
    }

    /// « Annuler » : retour là d'où l'on venait.
    pub(super) fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.overlay {
            super::switch::close(cx);
            return;
        }
        if !route::back(cx) {
            route::replace("/", cx);
        }
    }
}
