//! LES PAGES D'EXTENSION, dessinées par l'app — le moteur du contrat des vues
//! (`extensions/views/`). Il lit ce que le serveur dit des extensions
//! (`/api/plugins/active` → `views`), ouvre une vue, la surveille tant
//! qu'elle est à l'écran, fait partir un geste vers SA route, lit la page
//! suivante d'une collection — toujours sous `/api/plugins/<id>/`.
//!
//! L'interface (Dioxus, React Native) ne fait que dessiner ce qu'il rend et
//! lui envoyer des intentions : ni adresse, ni requête, ni règle chez elle.
//! Sans serveur Tentacle (mode direct), il n'y a pas d'extension :
//! `viewPages` rend une liste vide, le reste est refusé (`no_server`).
//! Aucune ligne propre à une extension.

pub mod images;
pub mod live;
pub mod marks;
pub mod nav;
pub mod progress;
pub mod prune;
pub mod registry;
pub mod request;
pub mod slots;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_lost;
#[cfg(test)]
mod tests_marks;
#[cfg(test)]
mod tests_title;
pub mod title;
pub mod watch;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::views::{MoreKind, ViewActionResult, ViewDo, ViewDocument, ViewMore, ViewMorePage, ViewValue};
use progress::{ProgressQuery, progress_values};
use registry::ViewPage;
use request::{ViewClientContext, call_action, more_items, open_view};

/// Ce qu'un client demande aux pages d'extension.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "ExtViewsIntent")]
pub enum ViewsIntent {
    /// Les pages que la navigation montre, dessinées par une vue (relit `/api/plugins/active`) ;
    /// `platform` : celles que l'extension déclare pour cette plateforme (`web`, `desktop`, `mobile`, `tv`).
    ViewPages {
        lang: String,
        platform: String,
    },
    /// Les entrées de navigation des pages d'extension (place dans la barre, épingles de l'appareil).
    ViewNav {
        lang: String,
        platform: String,
    },
    /// Épingle une page d'extension dans la barre ou l'en retire (`key` : `<extension>:<chemin>`).
    ViewNavPin {
        lang: String,
        platform: String,
        key: String,
        pin: bool,
    },
    /// Les emplacements qu'une extension déclare hors de ses pages (accueil, fiche, recherche).
    ViewSlots {
        lang: String,
    },
    /// Les compteurs des lignes de navigation d'extension, du moment.
    ViewBadges {
        lang: String,
    },
    /// Lit une vue, une fois.
    ViewOpen {
        plugin_id: String,
        path: String,
        #[serde(default)]
        state: BTreeMap<String, String>,
        client: ViewClientContext,
    },
    /// Lit une vue et la SURVEILLE (relectures, génération) jusqu'à `viewUnwatch`.
    ViewWatch {
        plugin_id: String,
        path: String,
        #[serde(default)]
        state: BTreeMap<String, String>,
        client: ViewClientContext,
    },
    /// Change l'état d'une vue surveillée (onglet, filtre, période) et la relit ; `values` :
    /// des valeurs de champ (filtres), mises en texte par le moteur, posées par-dessus `state`.
    ViewRestate {
        handle: u32,
        state: BTreeMap<String, String>,
        #[serde(default)]
        values: BTreeMap<String, ViewValue>,
    },
    /// Relit une vue surveillée maintenant ; `fresh` : la relecture SUIT un geste abouti de
    /// l'utilisateur (« Actualiser », un `call`, un geste de titre) — la clé réservée `fresh=1`.
    ViewRefresh {
        handle: u32,
        #[serde(default)]
        #[ts(optional)]
        fresh: Option<bool>,
    },
    ViewUnwatch {
        handle: u32,
    },
    /// Fait partir un geste `call` ; `values` : ce que l'utilisateur a saisi, `ids` : la sélection.
    ViewCall {
        plugin_id: String,
        action: Box<ViewDo>,
        #[serde(default)]
        values: BTreeMap<String, ViewValue>,
        #[serde(default)]
        #[ts(optional)]
        ids: Option<Vec<String>>,
        client: ViewClientContext,
    },
    /// La page suivante d'une liste ou d'une grille.
    ViewMore {
        plugin_id: String,
        more: ViewMore,
        kind: MoreKind,
        client: ViewClientContext,
    },
    /// Les progressions qui avancent seules, à l'heure dite.
    ViewProgress(ProgressQuery),
    /// Où est un titre TMDB d'une vue dans la bibliothèque du compte (gestes d'app `title`).
    ViewTitle {
        title: String,
    },
    /// Les images d'une vue servies par l'extension, rendues affichables (adresse absolue, jeton
    /// du compte) pour un hôte qui ne joint ni cookie ni en-tête à une image.
    ViewImages {
        urls: Vec<String>,
    },
    /// Bascule Ma liste ou « j'aime » d'un titre TMDB d'une vue (gestes d'app `title`) ; `on` :
    /// le sens voulu quand l'app le connaît, sinon il est lu au moment du geste.
    ViewMark {
        title: String,
        kind: marks::MarkKind,
        #[serde(default)]
        #[ts(optional)]
        on: Option<bool>,
    },
    /// La note du compte sur un titre TMDB d'une vue.
    ViewScore {
        title: String,
    },
    /// Pose la note du compte (1 à 10) sur un titre TMDB d'une vue, ou la retire (`score` absent).
    ViewRate {
        title: String,
        #[serde(default)]
        #[ts(optional)]
        score: Option<f64>,
    },
}

/// Ce que les pages répondent — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "ExtViewsAnswer")]
pub enum ViewsAnswer {
    ViewPages(Vec<ViewPage>),
    ViewNav(Vec<nav::NavEntry>),
    ViewNavPin(Vec<nav::NavEntry>),
    ViewSlots(Vec<slots::SlotEntry>),
    ViewBadges(Vec<slots::NavBadge>),
    ViewOpen(Box<ViewDocument>),
    ViewWatch(WatchedView),
    ViewRestate(Box<ViewDocument>),
    ViewRefresh(bool),
    ViewUnwatch(bool),
    ViewCall(Box<ViewActionResult>),
    ViewMore(Box<ViewMorePage>),
    ViewProgress(progress::ProgressValues),
    ViewTitle(title::TitleTarget),
    ViewImages(Vec<String>),
    ViewMark(marks::MarkOutcome),
    ViewScore(marks::TitleScore),
    ViewRate(marks::TitleScore),
}

/// Une vue surveillée : son numéro (pour `viewRestate`, `viewUnwatch`, les évènements) et la vue lue.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtWatchedView")]
pub struct WatchedView {
    pub handle: u32,
    pub view: Box<ViewDocument>,
}

/// Une valeur de champ mise en texte pour l'état d'une vue (le contrat : multi-choix et plage joints
/// par des virgules, interrupteur « 1 » ou vide, rien → vide).
pub fn state_text(value: &ViewValue) -> String {
    match value {
        ViewValue::Null | ViewValue::Bool(false) => String::new(),
        ViewValue::Bool(true) => "1".to_owned(),
        ViewValue::Number(number) => number.to_string(),
        ViewValue::Text(text) => text.clone(),
        ViewValue::List(items) => items.join(","),
        ViewValue::Numbers(numbers) => numbers.iter().map(ToString::to_string).collect::<Vec<_>>().join(","),
    }
}

pub async fn handle(context: &CoreContext, intent: ViewsIntent) -> Result<ViewsAnswer, Refusal> {
    Ok(match intent {
        ViewsIntent::ViewPages { lang, platform } => {
            if context
                .session
                .current()
                .is_some_and(|session| session.server.is_none())
            {
                return Ok(ViewsAnswer::ViewPages(Vec::new()));
            }
            let plugins = registry::refresh(context, &lang).await?;
            let pages = plugins.into_iter().flat_map(|plugin| plugin.pages);
            ViewsAnswer::ViewPages(
                pages
                    .filter(|page| registry::page_on(&page.platforms, &platform))
                    .collect(),
            )
        }
        ViewsIntent::ViewNav { lang, platform } => ViewsAnswer::ViewNav(nav::entries(context, &lang, &platform).await?),
        ViewsIntent::ViewNavPin {
            lang,
            platform,
            key,
            pin,
        } => ViewsAnswer::ViewNavPin(nav::pin(context, &lang, &platform, &key, pin).await?),
        ViewsIntent::ViewSlots { lang } => ViewsAnswer::ViewSlots(slots::entries(context, &lang).await?),
        ViewsIntent::ViewBadges { lang } => ViewsAnswer::ViewBadges(slots::badges(context, &lang).await?),
        ViewsIntent::ViewOpen {
            plugin_id,
            path,
            state,
            client,
        } => ViewsAnswer::ViewOpen(Box::new(open_view(context, &plugin_id, &path, &state, &client).await?)),
        ViewsIntent::ViewWatch {
            plugin_id,
            path,
            state,
            client,
        } => {
            let (handle, view) = watch::watch(context, &plugin_id, &path, &state, &client).await?;
            ViewsAnswer::ViewWatch(WatchedView {
                handle,
                view: Box::new(view),
            })
        }
        ViewsIntent::ViewRestate {
            handle,
            mut state,
            values,
        } => {
            state.extend(values.iter().map(|(key, value)| (key.clone(), state_text(value))));
            ViewsAnswer::ViewRestate(Box::new(watch::restate(context, handle, state).await?))
        }
        ViewsIntent::ViewRefresh { handle, fresh } => {
            watch::reload(context, handle, fresh == Some(true)).await;
            ViewsAnswer::ViewRefresh(true)
        }
        ViewsIntent::ViewUnwatch { handle } => {
            watch::unwatch(context, handle);
            ViewsAnswer::ViewUnwatch(true)
        }
        ViewsIntent::ViewCall {
            plugin_id,
            action,
            values,
            ids,
            client,
        } => {
            let result = call_action(context, &plugin_id, &action, &values, ids.as_deref(), &client).await?;
            ViewsAnswer::ViewCall(Box::new(result))
        }
        ViewsIntent::ViewMore {
            plugin_id,
            more,
            kind,
            client,
        } => ViewsAnswer::ViewMore(Box::new(more_items(context, &plugin_id, &more, kind, &client).await?)),
        ViewsIntent::ViewProgress(query) => ViewsAnswer::ViewProgress(progress_values(&query)),
        ViewsIntent::ViewTitle { title } => ViewsAnswer::ViewTitle(title::resolve_title(context, &title).await?),
        ViewsIntent::ViewImages { urls } => ViewsAnswer::ViewImages(images::displayable_images(context, &urls)?),
        ViewsIntent::ViewMark { title, kind, on } => {
            ViewsAnswer::ViewMark(marks::toggle(context, &title, kind, on).await?)
        }
        ViewsIntent::ViewScore { title } => ViewsAnswer::ViewScore(marks::score_of(context, &title).await?),
        ViewsIntent::ViewRate { title, score } => ViewsAnswer::ViewRate(marks::rate(context, &title, score).await?),
    })
}
