//! Les GESTES de l'utilisateur sur une mise à jour : le bouton (poser et relancer, ouvrir
//! la boutique, dire comment), « Plus tard », le contrôle manuel, le réglage.

use super::manifest::Level;
use super::memory::{LATER_SECONDS, QUIET_KEY};
use super::rule::{ButtonAction, InstallChannel, Phase, Prompt, Verdict, resume_route};
use super::session::{Session, command, now_seconds, persist, publish, view};
use super::store_listing::APP_STORE_ID;
use super::store_origin::{mac_app_store_url, store_page};
use super::view::AppUpdateView;
use super::{AppUpdateAction, AppUpdateCommand};
use crate::context::CoreContext;

/// Le bouton, d'après le verdict : poser et relancer, ouvrir la boutique, dire comment.
fn press(session: &mut Session, verdict: &Verdict, route: &str) -> Option<AppUpdateCommand> {
    let route = resume_route(route).unwrap_or_default().to_owned();
    let store = match session.started.as_ref().map(|started| &started.install) {
        Some(InstallChannel::Store { store }) => store.as_str(),
        _ => "",
    };
    let open = |url: Option<&String>| {
        let url = url.filter(|url| !url.is_empty())?;
        Some(AppUpdateCommand::Open { url: url.clone() })
    };
    match (verdict.action, session.device.phase) {
        _ if !verdict.available => None,
        (ButtonAction::Install, Phase::Ready) => Some(AppUpdateCommand::Apply { route }),
        (ButtonAction::Install, Phase::Applying) => None,
        (ButtonAction::Install, phase) => {
            session.requested = Some(route);
            (phase == Phase::Failed).then_some(AppUpdateCommand::Retry)
        }
        (ButtonAction::OpenStore, _) => {
            let listed = session.manifest()?.stores.get(store).map(|entry| entry.url.as_str());
            store_page(store, listed).map(|url| AppUpdateCommand::Open { url })
        }
        (ButtonAction::Explain, _) => {
            let manifest = session.manifest()?;
            let page = [&manifest.download_url, &manifest.notes_url];
            open(page.into_iter().find(|url| !url.is_empty()))
        }
        (ButtonAction::None, _) => None,
    }
}

pub async fn act(context: &CoreContext, action: AppUpdateAction) -> AppUpdateView {
    let now = now_seconds(context);
    if let AppUpdateAction::SetBeta { on } = action {
        super::beta::set_beta(context, on).await;
    }
    if let AppUpdateAction::SetQuiet { on } = action {
        let store = &context.services.store;
        let written = if on {
            store.set(QUIET_KEY, "1").await
        } else {
            store.remove(QUIET_KEY).await
        };
        if written.is_ok() {
            context.with_state(|session: &mut Session| session.quiet = on);
        }
    }
    let (order, save) = context.with_state(|session: &mut Session| {
        let verdict = session.verdict(now);
        match &action {
            AppUpdateAction::Install { route } => (press(session, &verdict, route), false),
            AppUpdateAction::Later if verdict.can_postpone => {
                if verdict.level == Level::Normal {
                    session.memory.seen_normal.clone_from(&verdict.key);
                } else {
                    session.memory.snoozed_key.clone_from(&verdict.key);
                    session.memory.snoozed_until = now + LATER_SECONDS;
                }
                (None, true)
            }
            AppUpdateAction::Shown if verdict.prompt == Prompt::Propose && session.shown_normal != verdict.key => {
                session.shown_normal.clone_from(&verdict.key);
                (None, true)
            }
            AppUpdateAction::Check if session.started.as_ref().is_some_and(|s| s.enabled) => {
                session.checking = true;
                (Some(AppUpdateCommand::Check), false)
            }
            AppUpdateAction::OpenNotes => {
                let url = session
                    .manifest()
                    .map(|m| m.notes_url.clone())
                    .filter(|url| !url.is_empty());
                (url.map(|url| AppUpdateCommand::Open { url }), false)
            }
            // Le retour à la version stable : la fiche de l'App Store, à son adresse figée.
            AppUpdateAction::OpenStable if verdict.stable_exit => {
                let url = mac_app_store_url(APP_STORE_ID);
                (Some(AppUpdateCommand::Open { url }), false)
            }
            AppUpdateAction::DismissRollback => {
                session.rolled_back.clear();
                (None, false)
            }
            _ => (None, false),
        }
    });
    if save {
        persist(context).await;
    }
    if let Some(order) = order {
        command(context, order);
    }
    publish(context);
    view(context)
}
