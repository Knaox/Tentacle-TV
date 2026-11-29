//! L'écran d'un ÉCHEC dans la scène (`WatchDesktop.tsx`) : le fichier gardé disparu a le sien
//! (`MediaMissingScreen`) ; un échec diagnostiqué, `PlaybackProblemScreen` ; pendant les sondes,
//! l'attente reste (`PlayerLoadingScreen`). Pendant une panne de Jellyfin, aucune erreur n'est dite
//! (le portillon l'a tue, la vue la fait taire). Le clavier : Échap revient à la fiche, Entrée fait
//! le geste principal (`autoFocus`), le reste ne touche plus au lecteur.

use std::time::{Duration, Instant};

use gpui::{
    AnyElement, ClipboardItem, Context, Entity, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Window, div,
};
use tentacle_core::playback::js_number::js_number_string;
use tentacle_core::playback::problems::{ProblemIcon, ProblemModel, ProblemValue, detail_text, problem_copy_text};
use tentacle_gpui_kit::{Icon, bench, i18n};

use super::PlayerStage;
use crate::chrome::View;
use crate::chrome::media_missing::media_missing;
use crate::chrome::problem_screen::{ProblemGestures, ProblemScreen, ProblemText, problem_screen};
use crate::session::WatchSession;

/// Le temps de lire « Copié » avant que le bouton ne redise « Copier ».
const COPIED: Duration = Duration::from_secs(2);

/// Le vocabulaire d'icônes du modèle, dessiné par Phosphor (`PROBLEM_ICONS` du web).
fn icon_of(icon: ProblemIcon) -> Icon {
    match icon {
        ProblemIcon::WifiOff => Icon::WifiSlash,
        ProblemIcon::Server => Icon::HardDrives,
        ProblemIcon::Shield => Icon::Shield,
        ProblemIcon::Lock => Icon::Lock,
        ProblemIcon::User => Icon::User,
        ProblemIcon::File => Icon::File,
        ProblemIcon::Film => Icon::FilmStrip,
        ProblemIcon::Subtitles => Icon::Subtitles,
        ProblemIcon::Gauge => Icon::Pulse,
        ProblemIcon::Clock => Icon::Clock,
        ProblemIcon::Users => Icon::Users,
        ProblemIcon::Puzzle => Icon::Package,
        ProblemIcon::Alert => Icon::Warning,
        ProblemIcon::Bell => Icon::Bell,
        ProblemIcon::Cast => Icon::Screencast,
        ProblemIcon::Storage => Icon::HardDrive,
        ProblemIcon::Info => Icon::Info,
    }
}

/// La traduction que le moteur demande (`detailText`, `problemCopyText`).
fn translate(key: &str, values: &[(String, String)]) -> String {
    let values: Vec<(&str, String)> = values
        .iter()
        .map(|(name, value)| (name.as_str(), value.clone()))
        .collect();
    i18n::tr_with(key, &values)
}

fn model_values(model: &ProblemModel) -> Vec<(String, String)> {
    model
        .values
        .iter()
        .map(|(name, value)| {
            let text = match value {
                ProblemValue::Text(text) => text.clone(),
                ProblemValue::Number(number) => js_number_string(*number),
            };
            (name.clone(), text)
        })
        .collect()
}

/// Les sondes de banc des actions, la principale d'abord (trois au plus).
const ACTION_PROBES: [&str; 3] = [
    "player.problem-action-0",
    "player.problem-action-1",
    "player.problem-action-2",
];

impl PlayerStage {
    fn problem_shown(&self, cx: &Context<Self>) -> bool {
        self.problem.media_missing || self.problem.diagnosing || self.problem_model(cx).is_some()
    }

    /// Le clavier pendant un échec ; `true` : la touche est prise (le lecteur n'en voit rien).
    pub(super) fn on_problem_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.problem_shown(cx) {
            return false;
        }
        match event.keystroke.key.as_str() {
            "escape" => self.leave(cx),
            "enter" => {
                if let Some(primary) = self
                    .problem_model(cx)
                    .and_then(|model| model.actions.first().map(|a| a.key))
                {
                    self.on_problem_action(primary, window, cx);
                }
            }
            _ => {}
        }
        true
    }

    /// L'écran d'échec à poser sur la scène, s'il y en a un.
    pub(super) fn problem_layer(
        &mut self,
        view: &View,
        session: &Entity<WatchSession>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.problem.media_missing {
            let retry = div()
                .id("player-media-missing-retry")
                .on_click(cx.listener(|stage, _, window, cx| stage.reopen_title(window, cx)));
            let back = div()
                .id("player-media-missing-back")
                .on_click(cx.listener(|stage, _, _, cx| stage.leave(cx)));
            return Some(media_missing(retry, back).into_any_element());
        }
        if self.outage.silenced || self.outage.view.is_some_and(|view| view.suppress_errors) {
            return None;
        }
        if let Some(model) = self.problem_model(cx) {
            return Some(self.problem_screen_layer(model, view, session, cx));
        }
        self.problem
            .diagnosing
            .then(|| self.loading_layer(view, session, cx).into_any_element())
    }

    fn problem_screen_layer(
        &mut self,
        model: ProblemModel,
        view: &View,
        session: &Entity<WatchSession>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let values = model_values(&model);
        let text = ProblemText {
            icon: icon_of(model.icon),
            transient: model.transient,
            title: translate(&model.title_key, &[]).into(),
            reason: translate(&model.reason_key, &values).into(),
            hint: model.hint_key.as_ref().map(|key| translate(key, &values).into()),
            details: model
                .details
                .iter()
                .map(|detail| SharedString::from(detail_text(detail, &translate)))
                .collect(),
        };
        let watch = session.read(cx).watch.as_ref().and_then(|watch| watch.as_ref().ok());
        let copied = self.problem.copied.is_some_and(|at| at.elapsed() < COPIED);
        let open = self.problem.details_open;
        let screen = ProblemScreen {
            poster: watch
                .and_then(|watch| watch.poster_url.clone())
                .or_else(|| self.arrived.image.clone()),
            title: watch
                .map(|watch| SharedString::from(watch.title.clone()))
                .or_else(|| self.arrived.title.clone()),
            subtitle: watch
                .and_then(|watch| watch.episode_line.clone())
                .map(SharedString::from),
            text,
            details_open: open,
            copied,
            details_label: i18n::tr(if open { "errors:detailsHide" } else { "errors:details" }).into(),
            copy_label: i18n::tr(if copied {
                "errors:detailsCopied"
            } else {
                "errors:copyDetails"
            })
            .into(),
        };
        let actions = model
            .actions
            .iter()
            .enumerate()
            .map(|(index, action)| {
                let key = action.key;
                let button = div()
                    .id(("player-problem-action", index))
                    .on_click(cx.listener(move |stage, _, window, cx| stage.on_problem_action(key, window, cx)))
                    .children(ACTION_PROBES.get(index).and_then(|name| bench::probe(*name)));
                (button, SharedString::from(translate(&action.label_key, &[])))
            })
            .collect();
        let copy_model = model.clone();
        let gestures = ProblemGestures {
            back: div()
                .id("player-problem-back")
                .on_click(cx.listener(|stage, _, _, cx| stage.leave(cx))),
            back_label: i18n::tr("player:back").into(),
            actions,
            toggle: div()
                .id("player-problem-toggle")
                .on_click(cx.listener(|stage, _, _, cx| {
                    stage.problem.details_open = !stage.problem.details_open;
                    cx.notify();
                })),
            copy: div()
                .id("player-problem-copy")
                .on_click(cx.listener(move |stage, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(problem_copy_text(&copy_model, &translate)));
                    stage.problem.copied = Some(Instant::now());
                    cx.notify();
                    cx.spawn(async move |stage, cx| {
                        cx.background_executor().timer(COPIED).await;
                        let _ = stage.update(cx, |_, cx| cx.notify());
                    })
                    .detach();
                })),
        };
        problem_screen(screen, gestures, view.size).into_any_element()
    }
}
