//! Admin › Jellyfin (`AdminServicesPage.tsx`) : « Revérifier », les quatre tuiles d'état (Jellyfin,
//! base, adresse publique, lecture directe), puis la connexion à Jellyfin (adresse, serveur,
//! version, clé d'administration). La page vient du moteur (`admin.servicesPage`).
//! Puis le formulaire de la connexion et la compatibilité de Jellyfin.
//! Puis le tableau des fonctionnalités (`features.rs`) et les réglages recommandés (`setup`).
pub(crate) mod compat;
mod compat_load;
mod connection;
mod features;
mod setup;

pub(crate) use compat_load::{load_compat, recheck_compat};

use gpui::{
    AnyView, App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use tentacle_client::{
    AdminAnswer, AdminCompatView, AdminIntent, AdminServiceTile, AdminServicesPage, Client, Refused,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, InputState, skeleton};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{Icon, bench, t, theme};

use crate::kit::{self, Header, Tone};
use crate::tile::{TileTone, stat_tile};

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
    /// L'adresse a reçu celle du serveur.
    filled: bool,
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

/// Le titre et l'icône de chaque tuile.
fn tile_frame(id: &str) -> (&'static str, Icon) {
    match id {
        "jellyfin" => ("jellyfinTitle", Icon::HardDrives),
        "database" => ("databaseTitle", Icon::Database),
        "publicurl" => ("publicUrlTitle", Icon::Globe),
        _ => ("directTitle", Icon::Lightning),
    }
}

fn tile(service: &AdminServiceTile, loading: bool) -> Div {
    let (title, glyph) = tile_frame(&service.id);
    let tone = match service.tone.as_str() {
        "success" => TileTone::Success,
        "warning" => TileTone::Warning,
        "error" => TileTone::Error,
        _ => TileTone::Default,
    };
    let hint = service.detail.clone().or_else(|| {
        service
            .detail_key
            .as_ref()
            .map(|key| t!(&format!("adminServices:{key}")))
    });
    let id: &'static str = match service.id.as_str() {
        "jellyfin" => "svc-jellyfin",
        "database" => "svc-database",
        "publicurl" => "svc-publicurl",
        _ => "svc-direct",
    };
    stat_tile(
        id,
        t!(&format!("adminServices:{title}")),
        Some(t!(&format!("adminServices:{}", service.label))),
        hint,
        glyph,
        tone,
        loading,
    )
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
            page: Resource::load(cx, |page| &mut page.page, |client| load(client, false)),
            compat: Resource::load(cx, |page| &mut page.compat, |client| load_compat(client, false)),
            checking: false,
            compat_checking: false,
            all_features: false,
            setup,
            url,
            key,
            filled: false,
            busy: None,
            said: None,
        }
    }

    fn recheck(&mut self, cx: &mut Context<Self>) {
        self.checking = true;
        self.filled = false;
        self.page.reload(cx, |page| &mut page.page, |client| load(client, true));
        self.compat
            .reload(cx, |page| &mut page.compat, |client| load_compat(client, true));
        self.setup.update(cx, |setup, cx| setup.reload(cx));
        cx.notify();
    }
}

impl Render for ServicesPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        if !self.page.is_loading() {
            self.checking = false;
        }
        let state = self.page.state().clone();
        // « Installer / réparer » des passages : la capacité, dite par la page du moteur.
        if let Loadable::Ready(page) = &state {
            let on = page.segment_plugins;
            self.setup.update(cx, |setup, cx| setup.set_segment_plugins(on, cx));
        }
        if let (
            false,
            Loadable::Ready(AdminServicesPage {
                jellyfin: Some(jellyfin),
                ..
            }),
        ) = (self.filled, &state)
        {
            self.filled = true;
            let url = jellyfin.url.clone();
            self.url.update(cx, |state, cx| state.set_value(url, window, cx));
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
        let row = tiles.iter().fold(div().flex().gap(px(12.0)), |row, service| {
            row.child(tile(service, loading))
        });
        let section = kit::section(
            Some(t!("adminServices:jellyfinConnectionTitle")),
            Some(t!("adminServices:jellyfinDescription")),
            false,
        );
        let connection = match &state {
            Loadable::Loading => div()
                .p(px(20.0))
                .flex()
                .gap(px(16.0))
                .child(skeleton("svc-wait-1", px(400.0), px(64.0), theme::RADIUS_MD))
                .child(skeleton("svc-wait-2", px(400.0), px(64.0), theme::RADIUS_MD)),
            Loadable::Ready(AdminServicesPage {
                jellyfin: Some(jellyfin),
                ..
            }) => {
                let tone = match jellyfin.summary.tone.as_str() {
                    "success" => Tone::Success,
                    "warning" => Tone::Warning,
                    "error" => Tone::Error,
                    _ => Tone::Neutral,
                };
                let named = [jellyfin.server_name.clone(), jellyfin.version.clone()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · ");
                div()
                    .p(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(kit::pill(
                                tone,
                                t!(&format!("adminServices:{}", jellyfin.summary.label)),
                                true,
                            ))
                            .child(div().text_size(px(13.0)).text_color(p.text_tertiary).child(named)),
                    )
                    .child(self.form(jellyfin.api_key_configured == Some(true), cx))
            }
            _ => div()
                .p(px(20.0))
                .child(kit::notice(Tone::Error, None, t!("adminServices:loadError"))),
        };
        div()
            .children(bench::probe("admin.services"))
            .child(header.render())
            .child(
                kit::body()
                    .child(row)
                    .child(section.child(connection))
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
