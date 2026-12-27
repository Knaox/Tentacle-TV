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

pub mod arrange;
pub mod images;
pub mod kept;
pub mod live;
pub mod marks;
mod messages;
pub mod nav;
pub mod progress;
pub mod prune;
pub mod reading;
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

pub use messages::{KeptPages, ViewsAnswer, ViewsIntent, WatchedView};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::views::ViewValue;
use progress::progress_values;
use registry::ViewPage;
use request::{call_action, more_items};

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

/// Les pages de ces extensions qui ont leur place sur cette plateforme.
fn pages_on(plugins: Vec<registry::PluginViews>, platform: &str) -> Vec<ViewPage> {
    let pages = plugins.into_iter().flat_map(|plugin| plugin.pages);
    pages
        .filter(|page| registry::page_on(&page.platforms, platform))
        .collect()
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
            ViewsAnswer::ViewPages(pages_on(registry::refresh(context, &lang).await?, &platform))
        }
        ViewsIntent::ViewPagesKept { lang, platform } => {
            let Some(plugins) = registry::restore(context, &lang) else {
                return Ok(ViewsAnswer::ViewPagesKept(None));
            };
            let nav = nav::entries(context, &lang, &platform).await?;
            let pages = pages_on(plugins, &platform);
            ViewsAnswer::ViewPagesKept(Some(KeptPages { pages, nav }))
        }
        ViewsIntent::ViewKept {
            plugin_id,
            path,
            state,
            client,
        } => {
            ViewsAnswer::ViewKept(kept::view(context, &kept::key_of(&plugin_id, &path, &state, &client)).map(Box::new))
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
        } => {
            let ask = reading::ViewAsk::new(&plugin_id, &path, &state, &client);
            let read = reading::read(context, &ask, false).await?;
            ViewsAnswer::ViewOpen(Box::new((*read.view).clone()))
        }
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
            reading::outdated(context);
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
            let outcome = marks::toggle(context, &title, kind, on).await?;
            reading::outdated(context);
            ViewsAnswer::ViewMark(outcome)
        }
        ViewsIntent::ViewScore { title } => ViewsAnswer::ViewScore(marks::score_of(context, &title).await?),
        ViewsIntent::ViewRate { title, score } => {
            let score = marks::rate(context, &title, score).await?;
            reading::outdated(context);
            ViewsAnswer::ViewRate(score)
        }
    })
}
