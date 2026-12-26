//! L'ÉCHEC D'UNE LECTURE dans la scène. Le moteur le diagnostique par sa cause et en dit les mots et les gestes
//! (`playback::session::problem`) ; ici, ce que la scène en retient (les détails dépliés, « Copié »), ce qu'elle fait
//! quand il paraît, et les gestes qui sont à l'app : se connecter, revenir à la fiche, rouvrir la page d'un titre qui
//! n'a jamais pu se lire. Le fichier GARDÉ qui a disparu a son écran à lui.

use gpui::{Context, Window};
use tentacle_client::{PlayerGesture, ProblemActionKey, ProblemModel};
use tentacle_gpui_kit::route;

use super::PlayerStage;

#[derive(Default)]
pub(super) struct ProblemState {
    /// La première image est passée : un titre rouvert reprend où l'on en était, pas à l'instant de l'adresse.
    started: bool,
    /// Ce que la séance disait au pas d'avant : la scène réagit UNE fois.
    told: bool,
    missing: bool,
    /// Les détails techniques sont dépliés ; « Copié » depuis cet instant.
    pub(super) details_open: bool,
    pub(super) copied: Option<std::time::Instant>,
}

impl PlayerStage {
    /// Après chaque pas de la séance et du lecteur : un échec NOUVEAU ramène la lecture dans la page (il ne se lit pas
    /// dans la fenêtre PiP) et libère la salle, qui ne l'attend plus.
    pub(super) fn follow_problem(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        self.problem.started |= playing.player.read(cx).state().started;
        let state = &playing.session.read(cx).state;
        let fresh = state.problem.as_ref().filter(|_| !self.problem.told);
        if let Some(model) = fresh {
            crate::video::mpv::trace::line(
                "problem",
                || serde_json::json!({ "title": model.title_key, "reason": model.reason_key }),
            );
        }
        let fails = fresh.is_some();
        let gone = state.missing_file && !self.problem.missing;
        self.problem.told = state.problem.is_some();
        self.problem.missing = state.missing_file;
        if fails || gone {
            self.leave_pip_for_problem(cx);
        }
        if fails {
            self.wt_fatal(cx);
        }
    }

    pub(super) fn problem_model(&self, cx: &Context<Self>) -> Option<ProblemModel> {
        self.playing.as_ref()?.session.read(cx).state.problem.clone()
    }

    /// Un palier plus léger existe-t-il pour ce flux ?
    pub(super) fn can_lower(&self, cx: &Context<Self>) -> bool {
        (self.playing.as_ref()).is_some_and(|playing| playing.session.read(cx).state.quality.can_lower)
    }

    /// Le titre rouvert de zéro, sa page d'attente avec.
    pub(super) fn reopen_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut target) = self.playing.as_ref().map(|playing| playing.target.clone()) else {
            return;
        };
        if self.problem.started {
            target.start = None;
        }
        self.close_because("problem-retry", cx);
        self.open(target, window, cx);
    }

    pub(super) fn on_problem_action(&mut self, key: ProblemActionKey, window: &mut Window, cx: &mut Context<Self>) {
        use ProblemActionKey as K;
        let Some(playing) = &self.playing else { return };
        let known = matches!(playing.session.read(cx).watch, Some(Ok(_)));
        match key {
            K::Retry if !known => self.reopen_title(window, cx),
            K::Retry | K::LowerQuality | K::WithoutSubtitles | K::OtherVersion => {
                self.session_gesture(PlayerGesture::Problem { key }, cx);
            }
            K::SignIn => route::replace("/login", cx),
            _ => self.leave(cx),
        }
        cx.notify();
    }
}
