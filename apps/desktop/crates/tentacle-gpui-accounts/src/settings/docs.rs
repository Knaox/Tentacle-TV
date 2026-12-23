//! Les DOCUMENTS du compte que les lignes des réglages lisent et règlent, demandés au moteur à
//! l'ouverture de la page : la Famille du serveur, le mode de lecture, « Vous regardez encore ? »,
//! les recommandations, mes appareils jumelés. Un refus (hors ligne, direct) laisse la ligne sans
//! contrôle.
use gpui::{AppContext, Context};
use serde_json::Value;
use tentacle_client::{
    AccountActionAnswer, AccountActionIntent, AccountsAnswer, AccountsIntent, Client, PairedDevice, PlaybackPrefsView,
    ServerFamily,
};
use tentacle_gpui_kit::engine::{Refused, Resource};

use super::page::SettingsPage;

pub struct Docs {
    /// `None` dedans : ce serveur n'a pas de Famille.
    pub family: Resource<Option<ServerFamily>>,
    /// Les réglages de lecture du compte et le mode qui les décrit (`accounts/playbackPrefs`).
    pub playback: Resource<PlaybackPrefsView>,
    pub still_watching: Resource<Value>,
    pub reco: Resource<Value>,
    pub devices: Resource<Vec<PairedDevice>>,
    pub linked: Resource<tentacle_client::LinkedAccounts>,
    /// La mise en page de l'accueil du compte (`home-layout`).
    pub layout: Resource<Value>,
    /// L'éditeur des rangées de l'accueil (`accounts/homeRows`).
    pub home_rows: Resource<Vec<tentacle_client::HomeRowEntry>>,
    /// En direct, la Famille gardée chez Jellyfin (D-26) ; `None` avec un serveur.
    pub direct_family: Option<gpui::Entity<super::family_direct::DirectFamilyPane>>,
    /// Le volet change (un geste) : la page se redessine (sa ligne « Quitter » en dépend).
    _direct_family_watch: Option<gpui::Subscription>,
    /// Les bibliothèques du compte (sans la musique) : les cibles des règles « avant la fin ».
    pub libraries: Resource<Vec<(String, String)>>,
    /// De vraies affiches de la bibliothèque (`showcase`).
    pub showcase: Resource<Vec<tentacle_client::WhatsNewScenePoster>>,
    /// L'aperçu « À suivre » de « D'un épisode à l'autre » (REC-45) : il part avec la page.
    pub next_preview: gpui::Entity<super::up_next_preview::NextPreview>,
}

pub(super) async fn read_devices(client: Client) -> Result<Vec<PairedDevice>, Refused> {
    match client
        .ask(AccountsIntent::Action(AccountActionIntent::PairedDevices))
        .await?
    {
        AccountsAnswer::Action(AccountActionAnswer::PairedDevices { devices }) => Ok(devices),
        _ => Err(Refused::internal()),
    }
}

impl Docs {
    pub fn load(cx: &mut Context<SettingsPage>) -> Self {
        let direct_family = tentacle_gpui_kit::session::view(cx)
            .filter(|view| view.mode == tentacle_client::SessionMode::Direct)
            .map(|_| super::family_direct::DirectFamilyPane::create(cx));
        Self {
            family: Resource::load(cx, |page| &mut page.docs.family, super::family_card::read_family),
            playback: Resource::load(cx, |page| &mut page.docs.playback, super::playback_rows::read_playback),
            still_watching: Resource::load(
                cx,
                |page| &mut page.docs.still_watching,
                super::still_watching::read_still_watching,
            ),
            reco: Resource::load(cx, |page| &mut page.docs.reco, super::reco_rows::read_reco),
            devices: Resource::load(cx, |page| &mut page.docs.devices, read_devices),
            layout: Resource::load(cx, |page| &mut page.docs.layout, super::hero_rows::read_layout),
            linked: Resource::load(cx, |page| &mut page.docs.linked, super::linked_rows::read_linked),
            home_rows: Resource::load(
                cx,
                |page| &mut page.docs.home_rows,
                super::home_rows_editor::read_home_rows,
            ),
            _direct_family_watch: direct_family
                .as_ref()
                .map(|pane| cx.observe(pane, |_, _, cx| cx.notify())),
            direct_family,
            libraries: Resource::load(cx, |page| &mut page.docs.libraries, super::track_names::read_libraries),
            showcase: Resource::load(cx, |page| &mut page.docs.showcase, super::showcase::read_showcase),
            next_preview: cx.new(|_| super::up_next_preview::NextPreview::new()),
        }
    }
}

impl SettingsPage {
    /// Relit tous les documents (après « Vider le cache »).
    pub(super) fn reload_documents(&mut self, cx: &mut Context<Self>) {
        self.docs = Docs::load(cx);
        cx.notify();
    }
}
