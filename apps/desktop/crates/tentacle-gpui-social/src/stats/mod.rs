//! VOS STATISTIQUES (`/stats`) : le total géant, l'année en couleurs, la carte des heures, les genres, VF ou
//! VO, ce qu'on a le plus regardé, les badges, puis tout le reste — comptes, listes, répartitions, têtes
//! d'affiche, records, goût. La page vient du moteur (`community.stats`), chiffres et durées déjà écrits ;
//! ici, l'état de l'écran. Le dessin : `view.rs`.
mod hero;
mod look;
mod sections;
mod share;
mod share_link;
mod share_parts;
mod view;
mod words;
mod year;

use std::collections::HashMap;
use std::sync::Arc;

use gpui::{App, AppContext, Context, Entity, Subscription};
use tentacle_client::{Client, CommunityAnswer, CommunityIntent, Refused, StatsPage};
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::engine::{self, QueryKey, Resource};
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{i18n, page, session};

use year::YearChart;

/// Les périodes, dans l'ordre du choix segmenté.
const PERIODS: [&str; 3] = ["30d", "year", "all"];
/// La hauteur demandée pour une affiche : la plus grande du podium, sur un écran à deux points par point.
const POSTER_HEIGHT: f64 = 960.0;

/// La page du moteur et la réponse brute. Partagées : la page se redessine soixante fois par changement de
/// couleurs, elle ne recopie pas une année à chaque image.
type Answer = Arc<(StatsPage, serde_json::Value)>;

pub struct StatsScreen {
    period: &'static str,
    stats: Resource<Answer>,
    /// La frise de la réponse affichée, et le numéro de cette réponse.
    year: Option<Entity<YearChart>>,
    /// Les affiches du podium, en grand, et les vignettes de tous les titres classés, par identifiant.
    posters: HashMap<String, String>,
    thumbs: HashMap<String, String>,
    drawn: Option<String>,
    pane: Pane,
    /// « À propos de ces chiffres » déplié.
    about_open: bool,
    /// Le droit « Partage public » du compte (`usePublicSharingAllowed`) : « Partager » s'offre.
    share_access: Resource<bool>,
    /// La session ou les fonctions du serveur changent : le droit de partage se redemande (ouverte
    /// au démarrage, la page le demandait avant la configuration du serveur : le moteur dit alors non).
    _session: Subscription,
    /// L'adresse demande une autre période : la page la prend sans se refaire.
    _route: Subscription,
}

async fn share_access(client: Client) -> Result<bool, Refused> {
    match client.ask(CommunityIntent::ShareAccess).await? {
        CommunityAnswer::ShareAccess(allowed) => Ok(allowed),
        _ => Err(Refused::internal()),
    }
}

/// Préparées depuis moins que ceci, les statistiques ne se redemandent pas.
const PREPARED: std::time::Duration = std::time::Duration::from_secs(10);

/// La période que l'adresse demande.
fn period_of(route: &Route) -> &'static str {
    let wanted = route.query_value("period");
    let mut known = PERIODS.iter().copied();
    known.find(|known| wanted == Some(*known)).unwrap_or("all")
}

fn stats_key(period: &str) -> QueryKey {
    QueryKey::new("stats.page", &period.to_owned())
}

pub fn init(cx: &mut App) {
    route::register(cx, "/stats", |route, _, _, cx| {
        let period = period_of(route);
        cx.new(|cx| StatsScreen::new(period, cx)).into()
    });
    route::on_prepare(cx, "/stats", |route, _, cx| {
        let period = period_of(route);
        engine::prefetch(cx, stats_key(period), PREPARED, move |client| load(client, period));
    });
    // Une autre période change la page en place : ses chiffres d'avant restent, estompés, jusqu'aux nouveaux.
    route::keep_in_place(cx, "/stats");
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

async fn load(client: Client, period: &'static str) -> Result<Answer, Refused> {
    let intent = CommunityIntent::Stats {
        period: period.to_owned(),
        lang: i18n::current_lang().code().to_owned(),
        time_zone: device_time_zone(),
        refresh: false,
    };
    match client.ask(intent).await? {
        CommunityAnswer::Stats { page, stats, .. } => Ok(Arc::new((*page, stats))),
        _ => Err(Refused::internal()),
    }
}

impl StatsScreen {
    fn new(period: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            period,
            stats: Resource::remembered(
                cx,
                stats_key(period),
                |screen| &mut screen.stats,
                move |client| load(client, period),
            ),
            year: None,
            posters: HashMap::new(),
            thumbs: HashMap::new(),
            drawn: None,
            pane: Pane::new("stats-page", &page::scroll(cx), Self::content, cx),
            about_open: false,
            share_access: Resource::remembered(
                cx,
                QueryKey::new("share.access", &()),
                |screen| &mut screen.share_access,
                share_access,
            ),
            _route: route::observe(cx, |screen: &mut Self, cx| {
                let here = route::current(cx);
                if here.path == "/stats" && period_of(&here) != screen.period {
                    screen.choose(period_of(&here), cx);
                }
            }),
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
        // Déjà vue, la période se montre aussitôt ; sinon les chiffres d'avant restent.
        let (key, shown) = (stats_key(period), std::mem::replace(&mut self.stats, Resource::idle()));
        self.stats = engine::recall(&key).map_or(shown, Resource::ready).remembering(key);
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

    /// Relit la page de la période.
    fn reload(&mut self, cx: &mut Context<Self>) {
        let period = self.period;
        self.stats
            .reload(cx, |screen| &mut screen.stats, move |client| load(client, period));
        cx.notify();
    }

    /// La réponse a changé : sa frise, et les affiches des titres qu'elle classe.
    fn settle(&mut self, cx: &mut Context<Self>) {
        let Some(answer) = self.stats.get().cloned() else {
            return;
        };
        let (page, raw) = &*answer;
        let stamp = format!("{}·{}", raw["period"].as_str().unwrap_or_default(), raw["generatedAt"]);
        if self.drawn.as_ref() == Some(&stamp) {
            return;
        }
        self.drawn = Some(stamp);
        let every = page.movie_list.iter().chain(&page.top_series).map(|row| row.id.clone());
        let (every, tall): (Vec<String>, Vec<String>) = (every.collect(), sections::top::ids(page, raw));
        // La clé des couleurs d'une image ignore sa taille : la frise lit les vignettes de la liste.
        self.year = YearChart::build(raw, cx);
        if every.is_empty() {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |screen, cx| {
            let thumbs = crate::art::posters(client.clone(), every, crate::art::THUMB).await;
            let posters = crate::art::posters(client, tall, POSTER_HEIGHT).await;
            let _ = screen.update(cx, |screen, cx| {
                screen.thumbs.extend(thumbs);
                screen.posters.extend(posters);
                cx.notify();
            });
        })
        .detach();
    }
}
