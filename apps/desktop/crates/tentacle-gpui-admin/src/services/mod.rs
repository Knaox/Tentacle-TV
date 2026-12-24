//! Admin › Jellyfin (`AdminServicesPage.tsx`) : « Revérifier », les quatre tuiles d'état (Jellyfin,
//! base, adresse publique, lecture directe), puis la connexion à Jellyfin (adresse, serveur,
//! version, clé d'administration). La page vient du moteur (`admin.servicesPage`).
//! Puis le formulaire de la connexion et la compatibilité de Jellyfin.
//! Puis le tableau des fonctionnalités (`features.rs`) et les réglages recommandés (`setup`).
pub(crate) mod compat;
mod compat_column;
mod compat_load;
mod connection;
mod connection_view;
mod features;
mod setup;

pub(crate) use compat_load::{load_compat, recheck_compat};

use gpui::{AnyView, App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Window, div};
use tentacle_client::{
    AdminAnswer, AdminCompatView, AdminIntent, AdminServiceTile, AdminServicesPage, Client, Refused,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputState};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{Icon, bench, t};

use crate::kit::{self, Header, Tone};
use crate::pan;
use crate::tile::state_tile;

pub struct ServicesPage {
    page: Resource<AdminServicesPage>,
    compat: Resource<AdminCompatView>,
    /// « Revérifier » de la section compatibilité.
    compat_checking: bool,
    checking: bool,
    /// « Voir les N fonctionnalités » déplié.
    all_features: bool,
    /// « Réglages recommandés pour Jellyfin » (`setup`).
    setup: Entity<setup::SetupSection>,
    url: Entity<InputState>,
    key: Entity<InputState>,
    /// La connexion du serveur que montrent les champs ; une autre, relue depuis, la remplace.
    filled: Option<(String, Option<bool>)>,
    busy: Option<&'static str>,
    /// Ce que le dernier test ou le dernier enregistrement a dit (texte, refus).
    said: Option<(String, bool)>,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    let setup = setup::card(cx);
    cx.new(|cx| ServicesPage::new(setup, window, cx)).into()
}

async fn load(client: Client, refresh: bool) -> Result<AdminServicesPage, Refused> {
    match client.ask(AdminIntent::ServicesPage { refresh }).await? {
        AdminAnswer::ServicesPage(page) => Ok(*page),
        _ => Err(Refused::internal()),
    }
}

/// Le titre de chaque état.
fn tile_title(id: &str) -> &'static str {
    match id {
        "jellyfin" => "jellyfinTitle",
        "database" => "databaseTitle",
        "publicurl" => "publicUrlTitle",
        _ => "directTitle",
    }
}

fn tile(service: &AdminServiceTile, loading: bool) -> Div {
    let tone = match service.tone.as_str() {
        "success" => Tone::Success,
        "warning" => Tone::Warning,
        "error" => Tone::Error,
        _ => Tone::Neutral,
    };
    let hint = service.detail.clone().or_else(|| {
        service
            .detail_key
            .as_ref()
            .map(|key| t!(&format!("adminServices:{key}")))
    });
    let tag = (!loading).then(|| kit::pill(tone, t!(&format!("adminServices:{}", service.label)), true));
    state_tile(t!(&format!("adminServices:{}", tile_title(&service.id))), tag, hint)
}

impl ServicesPage {
    fn new(setup: Entity<setup::SetupSection>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let url = cx.new(|cx| InputState::new(window, cx).placeholder("http://localhost:8096"));
        let key = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("adminServices:jellyfinKeyPaste"))
                .masked(true)
        });
        for state in [&url, &key] {
            cx.subscribe(
                state,
                |page: &mut Self, _, _: &tentacle_gpui_kit::components::InputEvent, cx| {
                    page.said = None;
                    cx.notify();
                },
            )
            .detach();
        }
        Self {
            page: Resource::remembered(
                cx,
                QueryKey::new("admin.services", &()),
                |page| &mut page.page,
                |client| load(client, false),
            ),
            compat: Resource::remembered(
                cx,
                QueryKey::new("admin.compat", &tentacle_gpui_kit::i18n::current_lang().code()),
                |page| &mut page.compat,
                |client| load_compat(client, false),
            ),
            checking: false,
            compat_checking: false,
            all_features: false,
            setup,
            url,
            key,
            filled: None,
            busy: None,
            said: None,
        }
    }

    fn recheck(&mut self, cx: &mut Context<Self>) {
        self.checking = true;
        self.page.reload(cx, |page| &mut page.page, |client| load(client, true));
        self.compat
            .reload(cx, |page| &mut page.compat, |client| load_compat(client, true));
        self.setup.update(cx, |setup, cx| setup.reload(cx));
        cx.notify();
    }
}

impl Render for ServicesPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.page.is_loading() {
            self.checking = false;
        }
        let state = self.page.state().clone();
        // « Installer / réparer » des passages : la capacité, dite par la page du moteur.
        if let Loadable::Ready(page) = &state {
            let on = page.segment_plugins;
            self.setup.update(cx, |setup, cx| setup.set_segment_plugins(on, cx));
        }
        if let Loadable::Ready(AdminServicesPage {
            jellyfin: Some(jellyfin),
            ..
        }) = &state
            && self
                .filled
                .as_ref()
                .is_none_or(|(url, key)| *url != jellyfin.url || *key != jellyfin.api_key_configured)
        {
            self.filled = Some((jellyfin.url.clone(), jellyfin.api_key_configured));
            let url = jellyfin.url.clone();
            self.url.update(cx, |state, cx| state.set_value(url, window, cx));
            // Une clé déjà enregistrée : le champ vide la GARDE, et le dit (`jellyfinKeyKeep`).
            let placeholder = if jellyfin.api_key_configured == Some(true) {
                t!("adminServices:jellyfinKeyKeep")
            } else {
                t!("adminServices:jellyfinKeyPaste")
            };
            self.key
                .update(cx, |state, cx| state.set_placeholder(placeholder, window, cx));
        }
        let loading = matches!(state, Loadable::Loading);
        let header = Header::new(t!("adminServices:title"))
            .description(t!("adminServices:description"))
            .action(
                Button::new(
                    "services-recheck",
                    if self.checking {
                        t!("adminServices:checking")
                    } else {
                        t!("adminServices:recheck")
                    },
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Soft)
                .icon(Icon::ArrowsClockwise)
                .disabled(self.checking)
                .on_click(cx.listener(|page, _, _, cx| page.recheck(cx))),
            );
        let tiles: Vec<AdminServiceTile> = match &state {
            Loadable::Ready(page) => page.tiles.clone(),
            _ => ["jellyfin", "database", "publicurl", "directstreaming"]
                .iter()
                .map(|id| AdminServiceTile {
                    id: (*id).into(),
                    tone: "neutral".into(),
                    label: "summaryUnknown".into(),
                    detail: None,
                    detail_key: None,
                })
                .collect(),
        };
        let row = pan::columns(2).children(tiles.iter().map(|service| tile(service, loading)));
        let connection = self.connection_section(&state, cx);
        div()
            .children(bench::probe("admin.services"))
            .child(header.render(window))
            .child(
                kit::body()
                    .child(row)
                    .child(connection)
                    .child(match self.compat.get() {
                        Some(view) => {
                            let table = features::render(
                                view,
                                self.all_features,
                                cx.listener(|page, _, _, cx| {
                                    page.all_features = !page.all_features;
                                    cx.notify();
                                }),
                            );
                            let recheck = compat::recheck_button(
                                "compat-recheck",
                                self.compat_checking,
                                cx.listener(|page, _, _, cx| {
                                    page.compat_checking = true;
                                    recheck_compat(cx, |page: &mut Self, view, cx| {
                                        page.compat_checking = false;
                                        if let Some(view) = view {
                                            page.compat.set(view);
                                        }
                                        cx.notify();
                                    });
                                    cx.notify();
                                }),
                            );
                            compat::render(view, Some(table), recheck)
                        }
                        None => compat::render_waiting(
                            self.compat.refusal().is_some(),
                            cx.listener(|page, _, _, cx| {
                                page.compat
                                    .reload(cx, |page| &mut page.compat, |client| load_compat(client, false));
                            }),
                        ),
                    })
                    .child(self.setup.clone()),
            )
    }
}
