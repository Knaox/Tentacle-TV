//! Les GESTES d'un échec (`onAction` de `useWebPlaybackProblem`) : réessayer là où la lecture s'est
//! arrêtée (la fiche relue d'abord si c'est elle qui manquait), qualité réduite, autre version, sans
//! sous-titres, se reconnecter ; tout le reste revient à la fiche. Et le fichier gardé disparu :
//! « Réessayer » rouvre le titre, qui se lit en streaming si le serveur est joignable.

use gpui::{Context, Window};
use tentacle_core::playback::problems::ProblemActionKey;
use tentacle_gpui_kit::route;

use super::super::PlayerStage;

impl PlayerStage {
    /// Où reprendre : la position de l'arrêt si la lecture avait démarré, sinon l'instant demandé, ou la
    /// reprise de la fiche.
    fn restart_at(&self, cx: &Context<Self>) -> f64 {
        let Some(playing) = &self.playing else { return 0.0 };
        if self.problem.started {
            return playing.player.read(cx).state().position_seconds.unwrap_or(0.0);
        }
        playing.session.read(cx).first_seconds().unwrap_or(0.0)
    }

    /// Le titre rouvert de zéro : la fiche relue, puis la lecture (`invalidateQueries(["item"])`).
    pub(in crate::stage) fn reopen_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut target) = self.playing.as_ref().map(|playing| playing.target.clone()) else {
            return;
        };
        // Déjà lu : on revient où l'on en était (la progression rangée), pas à l'instant de l'adresse.
        if self.problem.started {
            target.start = None;
        }
        self.close_because("problem-retry", cx);
        self.open(target, window, cx);
    }

    pub(in crate::stage) fn on_problem_action(
        &mut self,
        key: ProblemActionKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(playing) = &self.playing else { return };
        let session = playing.session.clone();
        let watch_known = matches!(session.read(cx).watch, Some(Ok(_)));
        let at = self.restart_at(cx);
        match key {
            ProblemActionKey::Retry if !watch_known => self.reopen_title(window, cx),
            ProblemActionKey::Retry => {
                self.clear_problem();
                session.update(cx, |session, cx| session.reopen(at, cx));
            }
            ProblemActionKey::LowerQuality => {
                let Some(preset) = self.lower_tier(cx) else { return };
                self.clear_problem();
                session.update(cx, |session, cx| {
                    session.auto = false;
                    session.tier = preset.bitrate.map(|bitrate| (bitrate, preset.height));
                    session.reopen(at, cx);
                });
            }
            ProblemActionKey::WithoutSubtitles => {
                self.clear_problem();
                session.update(cx, |session, cx| {
                    session.subtitle = None;
                    session.reopen(at, cx);
                });
            }
            ProblemActionKey::OtherVersion => {
                let Some(version) = self.other_version(cx) else { return };
                self.clear_problem();
                session.update(cx, |session, cx| {
                    session.version = Some(version);
                    session.reopen(at, cx);
                });
            }
            ProblemActionKey::SignIn => route::replace("/login", cx),
            _ => self.leave(cx),
        }
        cx.notify();
    }
}
