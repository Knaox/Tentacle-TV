//! Les DEMANDES au moteur du contrat des vues (`extensions.views`) : une fonction, un type de
//! retour. Aucune adresse, aucune requête ici — le moteur borne tout à la racine de l'extension.
use std::collections::BTreeMap;
use std::future::Future;
use std::task::{Context, Poll, Waker};

use tentacle_client::{
    Client, ExtensionsAnswer, ExtensionsIntent, KeptPages, MarkKind, MarkOutcome, MoreKind, NavBadge, NavEntry,
    Refused, SlotEntry, TitleTarget, ViewActionResult, ViewClientContext, ViewDo, ViewDocument, ViewMore, ViewMorePage,
    ViewPage, ViewValue, ViewsAnswer, ViewsIntent, WatchedView,
};
use tentacle_gpui_kit::i18n;

/// Une intention du domaine des vues.
pub async fn views(client: &Client, intent: ViewsIntent) -> Result<ViewsAnswer, Refused> {
    match client.ask(ExtensionsIntent::Views(intent)).await? {
        ExtensionsAnswer::Views(answer) => Ok(answer),
        _ => Err(Refused::internal()),
    }
}

/// Ce que l'app dit d'elle à chaque requête de vue.
pub fn client_context() -> ViewClientContext {
    ViewClientContext {
        lang: i18n::current_lang().code().to_owned(),
        client: "desktop".to_owned(),
        tz: Some(device_time_zone()),
        screen: Some("wide".to_owned()),
        // Le bureau pose les marques du compte (noter, Ma liste, « j'aime ») : il le déclare.
        title_marks: Some(true),
        // Il range lui-même ses vues, en les dessinant (`view_days`, `view_values`, `view_wall`).
        arranged: None,
    }
}

/// Le fuseau IANA de l'appareil : le nom que pointe `/etc/localtime` (« Europe/Paris »), sinon
/// `Etc/GMT±h` d'après le décalage du kit (signe inversé, heures entières), sinon UTC.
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

/// Les pages que la navigation montre sur le bureau, dessinées par une vue.
pub async fn pages(client: Client) -> Result<Vec<ViewPage>, Refused> {
    let intent = ViewsIntent::ViewPages {
        lang: i18n::current_lang().code().to_owned(),
        platform: "desktop".to_owned(),
    };
    match views(&client, intent).await? {
        ViewsAnswer::ViewPages(pages) => Ok(pages),
        _ => Err(Refused::internal()),
    }
}

/// Au lancement : les pages et leurs entrées telles que l'appareil les a gardées, avant que le serveur réponde.
pub async fn kept_pages(client: &Client) -> Option<KeptPages> {
    let intent = ViewsIntent::ViewPagesKept {
        lang: i18n::current_lang().code().to_owned(),
        platform: "desktop".to_owned(),
    };
    match views(client, intent).await {
        Ok(ViewsAnswer::ViewPagesKept(kept)) => kept,
        _ => None,
    }
}

/// La dernière vue connue de l'appareil, d'un trait : le moteur la relit dans sa base sans attendre. Rien sinon.
pub fn kept(client: &Client, address: &ViewAddress) -> Option<ViewDocument> {
    let intent = ViewsIntent::ViewKept {
        plugin_id: address.plugin_id.clone(),
        path: address.path.clone(),
        state: address.state.clone(),
        client: client_context(),
    };
    let mut asked = Box::pin(views(client, intent));
    match asked.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(Ok(ViewsAnswer::ViewKept(view))) => view.map(|view| *view),
        _ => None,
    }
}

/// Les emplacements que les extensions de ce compte déclarent hors de leurs pages.
pub async fn slots(client: &Client) -> Result<Vec<SlotEntry>, Refused> {
    let lang = i18n::current_lang().code().to_owned();
    match views(client, ViewsIntent::ViewSlots { lang }).await? {
        ViewsAnswer::ViewSlots(slots) => Ok(slots),
        _ => Err(Refused::internal()),
    }
}

/// Les compteurs des lignes de navigation, du moment.
pub async fn badges(client: &Client) -> Result<Vec<NavBadge>, Refused> {
    let lang = i18n::current_lang().code().to_owned();
    match views(client, ViewsIntent::ViewBadges { lang }).await? {
        ViewsAnswer::ViewBadges(badges) => Ok(badges),
        _ => Err(Refused::internal()),
    }
}

/// Ce qui désigne une vue : son extension, sa route, son état.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewAddress {
    pub plugin_id: String,
    pub path: String,
    pub state: BTreeMap<String, String>,
}

/// Lit une vue et la surveille.
pub async fn watch(client: &Client, address: ViewAddress) -> Result<WatchedView, Refused> {
    let intent = ViewsIntent::ViewWatch {
        plugin_id: address.plugin_id,
        path: address.path,
        state: address.state,
        client: client_context(),
    };
    match views(client, intent).await? {
        ViewsAnswer::ViewWatch(watched) => Ok(watched),
        _ => Err(Refused::internal()),
    }
}

/// Lit une vue, une fois (préchargement).
pub async fn open(client: &Client, address: ViewAddress) -> Result<ViewDocument, Refused> {
    let intent = ViewsIntent::ViewOpen {
        plugin_id: address.plugin_id,
        path: address.path,
        state: address.state,
        client: client_context(),
    };
    match views(client, intent).await? {
        ViewsAnswer::ViewOpen(view) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

/// Change l'état d'une vue surveillée et la relit.
pub async fn restate(
    client: &Client,
    handle: u32,
    state: BTreeMap<String, String>,
    values: BTreeMap<String, ViewValue>,
) -> Result<ViewDocument, Refused> {
    match views(client, ViewsIntent::ViewRestate { handle, state, values }).await? {
        ViewsAnswer::ViewRestate(view) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

pub async fn refresh(client: &Client, handle: u32, fresh: bool) {
    let fresh = fresh.then_some(true);
    let _ = views(client, ViewsIntent::ViewRefresh { handle, fresh }).await;
}

pub async fn unwatch(client: &Client, handle: u32) {
    let _ = views(client, ViewsIntent::ViewUnwatch { handle }).await;
}

/// Fait partir un geste `call`.
pub async fn call(
    client: &Client,
    plugin_id: String,
    action: ViewDo,
    values: BTreeMap<String, ViewValue>,
    ids: Option<Vec<String>>,
) -> Result<ViewActionResult, Refused> {
    let intent = ViewsIntent::ViewCall {
        plugin_id,
        action: Box::new(action),
        values,
        ids,
        client: client_context(),
    };
    match views(client, intent).await? {
        ViewsAnswer::ViewCall(result) => Ok(*result),
        _ => Err(Refused::internal()),
    }
}

/// La page suivante d'une liste ou d'une grille.
pub async fn more(client: &Client, plugin_id: String, more: ViewMore, kind: MoreKind) -> Result<ViewMorePage, Refused> {
    let intent = ViewsIntent::ViewMore {
        plugin_id,
        more,
        kind,
        client: client_context(),
    };
    match views(client, intent).await? {
        ViewsAnswer::ViewMore(page) => Ok(*page),
        _ => Err(Refused::internal()),
    }
}

/// Où est un titre TMDB dans la bibliothèque du compte.
pub async fn title(client: &Client, title: String) -> Result<TitleTarget, Refused> {
    match views(client, ViewsIntent::ViewTitle { title }).await? {
        ViewsAnswer::ViewTitle(target) => Ok(target),
        _ => Err(Refused::internal()),
    }
}

/// Les images servies par l'extension, rendues affichables (dans l'ordre demandé).
pub async fn images(client: &Client, urls: Vec<String>) -> Result<Vec<String>, Refused> {
    match views(client, ViewsIntent::ViewImages { urls }).await? {
        ViewsAnswer::ViewImages(shown) => Ok(shown),
        _ => Err(Refused::internal()),
    }
}

/// Le texte d'un refus du moteur (codes de `pages/request.rs`), jamais le code lui-même.
pub fn refusal_text(code: &str) -> String {
    let key = match code {
        "view_forbidden" | "server_unauthorized" => "extensionViews:forbidden",
        "view_not_found" | "view_unknown_plugin" | "view_not_watched" => "extensionViews:notFound",
        "server_unavailable" | "offline" | "unreachable" => "extensionViews:serverUnavailable",
        "no_server" => "extensionViews:noServer",
        _ => "extensionViews:failed",
    };
    i18n::tr(key)
}

/// Bascule Ma liste ou « j'aime » d'un titre TMDB (le sens se lit au moment du geste).
pub async fn mark(client: &Client, title: String, kind: MarkKind) -> Result<MarkOutcome, Refused> {
    match views(client, ViewsIntent::ViewMark { title, kind, on: None }).await? {
        ViewsAnswer::ViewMark(outcome) => Ok(outcome),
        _ => Err(Refused::internal()),
    }
}

/// La note du compte sur un titre TMDB (1 à 10), s'il en a une.
pub async fn score(client: &Client, title: String) -> Result<Option<f64>, Refused> {
    match views(client, ViewsIntent::ViewScore { title }).await? {
        ViewsAnswer::ViewScore(score) => Ok(score.score),
        _ => Err(Refused::internal()),
    }
}

/// Pose la note du compte sur un titre TMDB, ou la retire (`None`).
pub async fn rate(client: &Client, title: String, score: Option<f64>) -> Result<Option<f64>, Refused> {
    match views(client, ViewsIntent::ViewRate { title, score }).await? {
        ViewsAnswer::ViewRate(score) => Ok(score.score),
        _ => Err(Refused::internal()),
    }
}

/// Les entrées de navigation des pages d'extension, sur le bureau.
pub async fn nav(client: &Client) -> Result<Vec<NavEntry>, Refused> {
    let intent = ViewsIntent::ViewNav {
        lang: i18n::current_lang().code().to_owned(),
        platform: "desktop".to_owned(),
    };
    match views(client, intent).await? {
        ViewsAnswer::ViewNav(entries) => Ok(entries),
        _ => Err(Refused::internal()),
    }
}

/// Épingle une page dans la barre ou l'en retire ; rend les entrées telles qu'elles deviennent.
pub async fn nav_pin(client: &Client, key: String, pin: bool) -> Result<Vec<NavEntry>, Refused> {
    let intent = ViewsIntent::ViewNavPin {
        lang: i18n::current_lang().code().to_owned(),
        platform: "desktop".to_owned(),
        key,
        pin,
    };
    match views(client, intent).await? {
        ViewsAnswer::ViewNavPin(entries) => Ok(entries),
        _ => Err(Refused::internal()),
    }
}
