//! La VUE D'ENSEMBLE de l'administration — l'index `/admin` (`AdminHome.tsx`).
//!
//! En tête, l'état en UNE ligne, puis À RÉGLER (jamais masquable) et RECOMMANDATIONS (masquables
//! par le compte) ; puis la carte du serveur, toujours là. Tout vient d'UNE intention du moteur
//! (`admin.overview`), qui lit les routes du serveur et rend le modèle.
mod activity;
mod copy;
mod details;
mod entry;
mod jellyfin_details;
mod panel;
mod recommended;
mod recommended_footer;
mod recommended_model;
mod server_card;
mod server_card_parts;
mod server_report;

pub(crate) use server_card::{recheck_button, refresh_then_overview, render as server_card, retry_button};
mod status;
mod watch;

use std::collections::HashSet;
use std::time::Duration;

use gpui::{AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px};
use tentacle_client::{
    AdminActivity, AdminAnswer, AdminCompatView, AdminIntent, AdminOverview, Client, LinkCheckVerdict, Refused,
};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{bench, t, theme};

use crate::kit::{self, Header};

/// La vue d'ensemble se relit à chaque visite, mais s'affiche tout de suite depuis le cache.
const FRESH: Duration = Duration::from_secs(10);

/// Ce qui rend Jellyfin inutilisable : tant que l'une de ces entrées est à régler, ce qui en dépend
/// (la compatibilité) se tait.
const JELLYFIN_DOWN: [&str; 3] = ["jellyfinNotConfigured", "jellyfinUnreachable", "jellyfinKeyRejected"];

pub struct OverviewPage {
    overview: Resource<AdminOverview>,
    /// Les tuiles d'activité et la santé (`admin.activity`).
    activity: Resource<AdminActivity>,
    /// La compatibilité de Jellyfin (`admin.compatView`, la même carte que la page Jellyfin).
    compat: Resource<AdminCompatView>,
    /// « Revérifier » de la compatibilité.
    compat_checking: bool,
    /// « Extensions recommandées ».
    recommended: Entity<recommended::RecommendedSection>,
    /// Les entrées dépliées.
    open: HashSet<String>,
    show_hidden: bool,
    /// « Revérifier » en cours.
    checking: bool,
}

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(OverviewPage::new).into()
}

async fn activity(client: Client) -> Result<AdminActivity, Refused> {
    match client.ask(AdminIntent::Activity).await? {
        AdminAnswer::Activity(activity) => Ok(*activity),
        _ => Err(Refused::internal()),
    }
}

async fn overview(client: Client) -> Result<AdminOverview, Refused> {
    match client.ask(AdminIntent::Overview).await? {
        AdminAnswer::Overview(overview) => Ok(*overview),
        _ => Err(Refused::internal()),
    }
}

impl OverviewPage {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            overview: Resource::cached(
                cx,
                QueryKey::new("admin.overview", &()),
                FRESH,
                |page| &mut page.overview,
                overview,
            ),
            activity: Resource::cached(
                cx,
                QueryKey::new("admin.activity", &()),
                FRESH,
                |page| &mut page.activity,
                activity,
            ),
            compat: Resource::load(
                cx,
                |page| &mut page.compat,
                |client| crate::services::load_compat(client, false),
            ),
            compat_checking: false,
            recommended: recommended::section(cx),
            open: HashSet::new(),
            show_hidden: false,
            checking: false,
        }
    }

    pub(crate) fn reload(&mut self, cx: &mut Context<Self>) {
        self.overview.reload(cx, |page| &mut page.overview, overview);
    }

    pub(crate) fn toggle(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.open.remove(id) {
            self.open.insert(id.to_owned());
        }
        cx.notify();
    }

    /// « Mettre à jour » d'une entrée : la carte du serveur, plus bas (`#server-update`).
    /// « Revérifier » : le serveur relit les versions publiées ; la carte suit sa réponse, et la
    /// réponse gardée en cache est oubliée.
    fn recheck(&mut self, cx: &mut Context<Self>) {
        if self.checking {
            return;
        }
        self.checking = true;
        tentacle_gpui_kit::engine::invalidate(cx, &QueryKey::new("admin.overview", &()));
        let client = tentacle_gpui_kit::engine::client(cx);
        cx.spawn(async move |page, cx| {
            let next = refresh_then_overview(client).await;
            let _ = page.update(cx, |page, cx| {
                page.checking = false;
                if let Ok(overview) = next {
                    page.overview.set(overview);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// La compatibilité de Jellyfin (variante de la vue d'ensemble : le lien vers le détail).
    fn compat_section(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        use crate::services::{compat, load_compat, recheck_compat};
        let Some(view) = self.compat.get() else {
            return compat::render_waiting(
                self.compat.refusal().is_some(),
                cx.listener(|page, _, _, cx| {
                    page.compat
                        .reload(cx, |page| &mut page.compat, |client| load_compat(client, false));
                }),
            );
        };
        let recheck = compat::recheck_button(
            "overview-compat-recheck",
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
        compat::render(view, None, recheck)
    }

    pub(crate) fn scroll_to_server_card(&mut self, cx: &mut Context<Self>) {
        tentacle_gpui_kit::page::set_scroll_top(px(10_000.0), cx);
    }

    pub(crate) fn overview_links(&self) -> Option<&Vec<LinkCheckVerdict>> {
        self.overview.get().and_then(|overview| overview.links.as_ref())
    }

    /// Ce que les phrases citent (`{{version}}`, `{{url}}`…).
    pub(crate) fn values(&self, items: &[String]) -> Vec<(&'static str, String)> {
        let unknown = || "?".to_owned();
        let overview = self.overview.get();
        let pick = |value: Option<String>| value.unwrap_or_else(unknown);
        vec![
            ("count", items.len().to_string()),
            ("version", pick(overview.and_then(|o| o.jellyfin_version.clone()))),
            (
                "required",
                pick(overview.and_then(|o| o.server_update.as_ref().and_then(|v| v.required.clone()))),
            ),
            ("current", pick(overview.and_then(|o| o.server_current.clone()))),
            ("url", pick(overview.and_then(|o| o.jellyfin_url.clone()))),
            ("names", items.join(", ")),
        ]
    }
}

impl Render for OverviewPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let mut header = Header::new(t!("admin:navOverview")).description(t!("admin:overviewDescription"));
        let mut body = kit::body();
        match self.overview.state().clone() {
            Loadable::Ready(overview) => {
                let jellyfin_down = overview
                    .attention
                    .blocking
                    .iter()
                    .any(|entry| JELLYFIN_DOWN.contains(&panel::id_of(&entry.id).as_str()));
                header = header.summary(status::render(&overview.attention, overview.services_failed));
                body = body
                    .children(panel::render(&overview.attention, self, cx))
                    // `grid xl:grid-cols-2` : la carte du serveur et l'état du serveur côte à côte.
                    .child(
                        div()
                            .flex()
                            .gap(px(16.0))
                            .child(div().flex_1().min_w_0().flex().flex_col().child(server_card::render(
                                &overview,
                                Some(recheck_button(
                                    self.checking,
                                    cx.listener(|page: &mut OverviewPage, _, _, cx| page.recheck(cx)),
                                )),
                                Some(server_card::retry_button(
                                    cx.listener(|page: &mut OverviewPage, _, _, cx| page.recheck(cx)),
                                )),
                            )))
                            .child(activity::health_card(self.activity.get())),
                    )
                    .child(activity::tiles(self.activity.get()))
                    .children((!jellyfin_down).then(|| self.compat_section(cx)))
                    .child(self.recommended.clone())
                    .child(activity::shortcuts(cx));
            }
            Loadable::Failed(refused) => {
                body = body.child(div().text_size(px(14.0)).text_color(p.status_error_fg).child(format!(
                    "{} ({})",
                    t!("admin:homeHealthUnavailable"),
                    refused.code
                )));
            }
            Loadable::Loading => {
                body = body.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(t!("adminOverview:statusChecking")),
                );
            }
        }
        div()
            .children(bench::probe("admin.overview"))
            .child(header.render())
            .child(body)
    }
}
