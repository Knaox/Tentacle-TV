//! VOS STATISTIQUES (`/stats`, `Stats.tsx`) : l'en-tête (surtitre, titre, lueur de marque), la vue
//! d'ensemble (le grand chiffre, la période, la source, les quatre compteurs), puis les genres, les
//! séries et les films. La page vient du moteur (`community.stats` : chiffres et durées déjà mis en
//! forme). Serveur seulement. Pas encore : activité, rythme, appareils, origines, personnes,
//! records, goût, partage (`rapport.md`).
mod never;
mod sections;
mod share;
mod share_link;
mod share_parts;

use gpui::{
    App, AppContext, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, ScrollHandle,
    StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use tentacle_client::{Client, CommunityAnswer, CommunityIntent, Refused, StatsPage};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Segmented, skeleton};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{Icon, bench, i18n, page, session, t, theme};

/// Les périodes, dans l'ordre du choix segmenté.
const PERIODS: [&str; 3] = ["30d", "year", "all"];

pub struct StatsScreen {
    period: &'static str,
    stats: Resource<(StatsPage, serde_json::Value)>,
    scroll: ScrollHandle,
    /// « À propos de ces chiffres » déplié.
    about_open: bool,
    /// Le droit « Partage public » du compte (`usePublicSharingAllowed`) : « Partager » s'offre.
    share_access: Resource<bool>,
    /// La session ou les fonctions du serveur changent : le droit de partage se redemande (ouverte
    /// au démarrage, la page le demandait avant la configuration du serveur : le moteur dit alors non).
    _session: Subscription,
}

async fn share_access(client: Client) -> Result<bool, Refused> {
    match client.ask(CommunityIntent::ShareAccess).await? {
        CommunityAnswer::ShareAccess(allowed) => Ok(allowed),
        _ => Err(Refused::internal()),
    }
}

pub fn init(cx: &mut App) {
    route::register(cx, "/stats", |route, _, _, cx| {
        let period = PERIODS
            .iter()
            .copied()
            .find(|known| route.query_value("period") == Some(*known))
            .unwrap_or("all");
        cx.new(|cx| StatsScreen::new(period, cx)).into()
    });
    // Les statistiques vivent sur le serveur Tentacle (`community.stats` du registre du moteur) :
    // sans elles (en direct), l'accueil. Tant que les fonctions ne sont pas connues, rien ne bouge.
    route::add_guard(cx, |route: &Route, cx: &App| {
        let absent = session::features(cx).is_some_and(|view| {
            !view
                .features
                .iter()
                .any(|feature| feature.key == "community.stats" && feature.available)
        });
        (route.path == "/stats" && absent).then(|| Route::from("/"))
    });
}

/// Le fuseau IANA de l'appareil (`Intl…timeZone` côté web) : le nom que pointe `/etc/localtime`
/// (« Europe/Paris »), sinon `Etc/GMT±h` d'après le décalage du kit (signe inversé, heures
/// entières), sinon UTC.
fn device_time_zone() -> String {
    if let Ok(target) = std::fs::read_link("/etc/localtime") {
        let target = target.to_string_lossy().into_owned();
        if let Some((_, name)) = target.split_once("zoneinfo/")
            && !name.is_empty()
        {
            return name.to_owned();
        }
    }
    let minutes = tentacle_gpui_kit::device::tz_offset_minutes();
    if minutes == 0 || minutes % 60 != 0 {
        return "UTC".to_owned();
    }
    let hours = -minutes / 60;
    format!("Etc/GMT{}{hours}", if hours > 0 { "+" } else { "" })
}

async fn load(client: Client, period: &'static str) -> Result<(StatsPage, serde_json::Value), Refused> {
    let intent = CommunityIntent::Stats {
        period: period.to_owned(),
        lang: i18n::current_lang().code().to_owned(),
        time_zone: device_time_zone(),
        refresh: false,
    };
    match client.ask(intent).await? {
        CommunityAnswer::Stats { page, stats, .. } => Ok((*page, stats)),
        _ => Err(Refused::internal()),
    }
}

impl StatsScreen {
    fn new(period: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            period,
            stats: Resource::load(cx, |screen| &mut screen.stats, move |client| load(client, period)),
            scroll: page::scroll(cx),
            about_open: false,
            share_access: Resource::load(cx, |screen| &mut screen.share_access, share_access),
            _session: session::observe(cx, |screen, cx| {
                screen
                    .share_access
                    .reload(cx, |screen| &mut screen.share_access, share_access);
            }),
        }
    }

    /// Une autre période : l'ancienne reste affichée (estompée) le temps de la réponse.
    fn choose(&mut self, period: &'static str, cx: &mut Context<Self>) {
        self.period = period;
        self.stats
            .reload(cx, |screen| &mut screen.stats, move |client| load(client, period));
        let target = if period == "all" {
            "/stats".to_owned()
        } else {
            format!("/stats?period={period}")
        };
        route::replace(target.as_str(), cx);
        cx.notify();
    }

    /// « Partager » (`ShareStatsButton`) : rien avant la première séance, ni sans le droit de partage public.
    fn share_button(&self, cx: &mut Context<Self>) -> Option<Button> {
        let history = self
            .stats
            .get()
            .is_some_and(|(_, raw)| raw.get("hasHistory").and_then(serde_json::Value::as_bool) == Some(true));
        if !history || self.share_access.get() != Some(&true) {
            return None;
        }
        Some(
            Button::new("stats-share", t!("statsShare:button"))
                .variant(ButtonVariant::Accent)
                .size(ButtonSize::Small)
                .icon(Icon::ShareNetwork)
                .on_click(cx.listener(|screen, _, _, cx| share::open(screen.period, cx))),
        )
    }

    /// La période (`ctl-segmented` du kit) : 30 jours, cette année, depuis le début.
    fn periods(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut segmented = Segmented::new("stats-period").selected(self.period);
        for period in PERIODS {
            segmented = segmented.option(period, t!(&format!("stats:period_{period}")));
        }
        let weak = cx.entity().downgrade();
        segmented.on_select(move |key, _, cx| {
            if let Some(period) = PERIODS.into_iter().find(|period| *period == key) {
                let _ = weak.update(cx, |screen, cx| screen.choose(period, cx));
            }
        })
    }
}

impl Render for StatsScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let header = div()
            .relative()
            .px(px(56.0))
            .pt(px(40.0))
            .pb(px(28.0))
            // La lueur de marque en haut à gauche (`GLOW`, deux dégradés radiaux : un seul linéaire ici).
            .bg(gpui::linear_gradient(
                180.0,
                gpui::linear_color_stop(theme::hex_alpha(0x7C3AED, 0.10), 0.0),
                gpui::linear_color_stop(theme::hex_alpha(0x7C3AED, 0.0), 1.0),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_size(px(11.0))
                    .line_height(px(16.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text_tertiary)
                    .child(
                        div()
                            .w(px(3.0))
                            .h(px(14.0))
                            .rounded(theme::RADIUS_PILL)
                            .bg(gpui::linear_gradient(
                                180.0,
                                gpui::linear_color_stop(p.brand_light, 0.0),
                                gpui::linear_color_stop(p.brand_accent, 1.0),
                            )),
                    )
                    // `tracking-[0.22em]`.
                    .child(tentacle_gpui_kit::components::spaced(
                        t!("stats:kicker").to_uppercase(),
                        0.22,
                    )),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .justify_between()
                    .gap(px(16.0))
                    .child(
                        div()
                            .font_family(theme::FONT_DISPLAY)
                            // `md:text-display-2` : 48 / 740, interligne 1,02 (48,96).
                            .text_size(px(48.0))
                            .line_height(px(48.96))
                            .font_weight(theme::WEIGHT_740)
                            .text_color(p.text_primary)
                            .child(t!("stats:title")),
                    )
                    .children(self.share_button(cx)),
            );
        let pending = self.stats.is_loading();
        let body = match self.stats.state().clone() {
            Loadable::Loading if self.stats.get().is_none() => div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(skeleton("stats-wait-1", px(1100.0), px(220.0), theme::RADIUS_2XL))
                .child(skeleton("stats-wait-2", px(1100.0), px(180.0), theme::RADIUS_2XL)),
            Loadable::Failed(_) => div()
                .text_size(px(14.0))
                .text_color(p.status_error_fg)
                .child(t!("watchTogether:errorGeneric")),
            _ => match self.stats.get().cloned() {
                // Jamais rien vu : l'état vide porte son propre titre (pas d'en-tête).
                Some((_, raw)) if raw.get("hasHistory").and_then(serde_json::Value::as_bool) == Some(false) => {
                    never::never_watched()
                }
                Some((stats, raw)) => {
                    let show_all = Button::new("stats-show-all", t!("stats:periodEmptyCta"))
                        .variant(ButtonVariant::Solid)
                        .cta()
                        .on_click(cx.listener(|screen, _, _, cx| screen.choose("all", cx)))
                        .into_any_element();
                    sections::body(
                        &stats,
                        &raw,
                        self.period,
                        pending,
                        self.periods(cx).into_any_element(),
                        show_all,
                        sections::about(
                            &raw,
                            self.about_open,
                            cx.listener(|screen, _, _, cx| {
                                screen.about_open = !screen.about_open;
                                cx.notify();
                            }),
                        ),
                    )
                }
                None => div(),
            },
        };
        let never = self
            .stats
            .get()
            .is_some_and(|(_, raw)| raw.get("hasHistory").and_then(serde_json::Value::as_bool) == Some(false));
        div()
            .id("stats-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(bench::probe("stats.page"))
            .child(
                div()
                    .pt(theme::TOPNAV_HEIGHT)
                    .pb(px(80.0))
                    .children((!never).then_some(header))
                    .child(div().px(px(56.0)).child(body)),
            )
    }
}
