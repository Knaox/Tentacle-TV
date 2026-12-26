//! Les DOCUMENTS du compte que les lignes des réglages lisent et règlent, demandés au moteur à
//! l'ouverture de la page : la Famille du serveur, le mode de lecture, « Vous regardez encore ? »,
//! les recommandations, mes appareils jumelés. Un refus (hors ligne, direct) laisse la ligne sans
//! contrôle.
//!
//! La page n'attend que ceux de SA rubrique ; les autres se lisent à côté, pour la recherche et la rubrique
//! suivante. Chacun se remontre tel qu'on l'a laissé (`Resource::remembered`) : passer d'une rubrique à
//! l'autre, ou revenir, n'attend plus rien.
use gpui::{App, AppContext, Context};
use serde_json::Value;
use tentacle_client::{
    AccountActionAnswer, AccountActionIntent, AccountsAnswer, AccountsIntent, Client, PairedDevice, PlaybackPrefsView,
    ServerFamily,
};
use tentacle_gpui_kit::activity;
use tentacle_gpui_kit::engine::{self, QueryKey, Refused, Resource};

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

/// Les rubriques qui MONTRENT ce document : leur page l'attend. PUR, testé.
fn shown_in(document: &str) -> &'static [&'static str] {
    match document {
        "family" => &["family"],
        "playback" | "stillWatching" | "libraries" => &["playback"],
        "showcase" => &["playback", "appearance"],
        "reco" => &["reco"],
        "devices" | "linked" => &["security"],
        "layout" | "homeRows" => &["personalization"],
        _ => &[],
    }
}

fn key(name: &'static str) -> QueryKey {
    let key = QueryKey::new("settings.document", &name);
    if name == "showcase" {
        return key.read_as("settings.showcase");
    }
    key
}

const FRESH: std::time::Duration = std::time::Duration::from_secs(30);
/// Les affiches de la bibliothèque sont tirées au hasard : relues à chaque visite, l'aperçu changeait de film sous les
/// yeux, cinq demandes et une image de plus à chaque fois.
const SAME_POSTERS: std::time::Duration = std::time::Duration::from_secs(1800);

/// Les documents de la première rubrique (« Lecture »), demandés d'avance ; lus il y a peu, rien ne part.
pub(super) fn prepare(cx: &mut App) {
    prepare_rows(cx);
    engine::prefetch(cx, key("libraries"), FRESH, super::track_names::read_libraries);
    engine::prefetch(cx, key("showcase"), SAME_POSTERS, super::showcase::read_showcase);
}

/// Les deux sans lesquels « Lecture » n'a pas de lignes à montrer.
pub(super) fn prepare_rows(cx: &mut App) {
    engine::prefetch(cx, key("playback"), FRESH, super::playback_rows::read_playback);
    engine::prefetch(
        cx,
        key("stillWatching"),
        FRESH,
        super::still_watching::read_still_watching,
    );
}

/// Un document, montré tel qu'on l'a laissé puis relu ; à côté si `section` ne le montre pas.
fn document<T: Clone + 'static, Fut>(
    cx: &mut Context<SettingsPage>,
    section: Option<&str>,
    name: &'static str,
    field: fn(&mut SettingsPage) -> &mut Resource<T>,
    ask: impl FnOnce(Client) -> Fut + 'static,
) -> Resource<T>
where
    Fut: Future<Output = Result<T, Refused>> + 'static,
{
    beside(section, name, || Resource::remembered(cx, key(name), field, ask))
}

/// Une demande que la rubrique ne montre pas ne compte pas dans son arrivée.
fn beside<R>(section: Option<&str>, name: &str, read: impl FnOnce() -> R) -> R {
    if section.is_some_and(|section| shown_in(name).contains(&section)) {
        read()
    } else {
        activity::aside(read)
    }
}

impl Docs {
    /// La rubrique attend encore un document qui décide de ses LIGNES. Dessinée sans lui, elle les verrait venir
    /// une à une, chacune poussant les suivantes. (Les affiches et les bibliothèques n'y changent rien.)
    pub fn waiting(&self, section: &str) -> bool {
        let pending = [
            ("family", self.family.is_loading()),
            ("playback", self.playback.is_loading()),
            ("stillWatching", self.still_watching.is_loading()),
            ("reco", self.reco.is_loading()),
            ("devices", self.devices.is_loading()),
            ("linked", self.linked.is_loading()),
            ("layout", self.layout.is_loading()),
            ("homeRows", self.home_rows.is_loading()),
        ];
        (pending.iter()).any(|(name, loading)| *loading && shown_in(name).contains(&section))
    }

    pub fn load(section: Option<&str>, cx: &mut Context<SettingsPage>) -> Self {
        let direct_family = tentacle_gpui_kit::session::view(cx)
            .filter(|view| view.mode == tentacle_client::SessionMode::Direct)
            .map(|_| super::family_direct::DirectFamilyPane::create(cx));
        Self {
            family: document(
                cx,
                section,
                "family",
                |page| &mut page.docs.family,
                super::family_card::read_family,
            ),
            playback: document(
                cx,
                section,
                "playback",
                |page| &mut page.docs.playback,
                super::playback_rows::read_playback,
            ),
            still_watching: document(
                cx,
                section,
                "stillWatching",
                |page| &mut page.docs.still_watching,
                super::still_watching::read_still_watching,
            ),
            reco: document(
                cx,
                section,
                "reco",
                |page| &mut page.docs.reco,
                super::reco_rows::read_reco,
            ),
            devices: document(cx, section, "devices", |page| &mut page.docs.devices, read_devices),
            layout: document(
                cx,
                section,
                "layout",
                |page| &mut page.docs.layout,
                super::hero_rows::read_layout,
            ),
            linked: document(
                cx,
                section,
                "linked",
                |page| &mut page.docs.linked,
                super::linked_rows::read_linked,
            ),
            home_rows: document(
                cx,
                section,
                "homeRows",
                |page| &mut page.docs.home_rows,
                super::home_rows_editor::read_home_rows,
            ),
            _direct_family_watch: direct_family
                .as_ref()
                .map(|pane| cx.observe(pane, |_, _, cx| cx.notify())),
            direct_family,
            libraries: document(
                cx,
                section,
                "libraries",
                |page| &mut page.docs.libraries,
                super::track_names::read_libraries,
            ),
            showcase: beside(section, "showcase", || {
                Resource::cached(
                    cx,
                    key("showcase"),
                    SAME_POSTERS,
                    |page| &mut page.docs.showcase,
                    super::showcase::read_showcase,
                )
            }),
            next_preview: cx.new(|_| super::up_next_preview::NextPreview::new()),
        }
    }
}

impl SettingsPage {
    /// Relit tous les documents (après « Vider le cache »).
    pub(super) fn reload_documents(&mut self, cx: &mut Context<Self>) {
        self.docs = Docs::load(self.section.clone().as_deref(), cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::shown_in;

    #[test]
    fn a_page_waits_for_the_documents_of_its_own_section_only() {
        assert!(shown_in("showcase").contains(&"playback") && shown_in("showcase").contains(&"appearance"));
        assert!(!shown_in("devices").contains(&"playback"));
        // Un document que le plan ne nomme pas n'arrête personne.
        assert!(shown_in("inconnu").is_empty());
    }
}
