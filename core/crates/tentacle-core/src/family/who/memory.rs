//! LA QUESTION DE L'OUVERTURE, retenue par le moteur : « Qui regarde ? » ne se demande qu'UNE fois
//! par lancement et par session posée — jamais après un choix, jamais au retour de l'arrière-plan.
//! D'où vient la session, il le voit lui-même (`session_seen`, appelé par la session à chaque
//! changement) : aucun écran n'a plus à le lui dire.
//!
//! En mémoire seulement (`context.states`) : un lancement neuf repose la question.

use super::super::picker_opening::{OpeningQuestion, SessionOrigin, late_answer_asks, opening_question};
use crate::context::CoreContext;
use crate::host::Platform;
use crate::session::{SessionMode, SessionView};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Seen {
    #[default]
    Unknown,
    Out,
    In,
}

#[derive(Debug)]
pub struct WhoMemory {
    /// La question en attente pour la session posée.
    question: OpeningQuestion,
    /// Le serveur a fermé la séance d'un PROFIL : la question s'impose, quoi que l'appareil ait choisi.
    required: bool,
    seen: Seen,
    /// L'app ouverte d'après le miroir, à cette heure : le serveur peut encore imposer la question.
    late_since: Option<i64>,
}

impl Default for WhoMemory {
    fn default() -> Self {
        Self {
            // La première session du processus est celle relue du lancement précédent.
            question: OpeningQuestion::MirrorFirst,
            required: false,
            seen: Seen::Unknown,
            late_since: None,
        }
    }
}

impl WhoMemory {
    /// La session change d'état. Une session qui paraît après une déconnexion a été ouverte ICI, par
    /// une connexion — peu importe laquelle (mot de passe, connexion rapide, inscription).
    fn session_changed(&mut self, mode: Option<SessionMode>) {
        let Some(mode) = mode else {
            self.seen = Seen::Out;
            // Partie : la réponse tardive et l'exigence n'ont plus d'objet.
            self.late_since = None;
            self.required = false;
            return;
        };
        if self.seen == Seen::Out {
            self.question = opening_question(SessionOrigin::SignedIn, mode == SessionMode::Server);
        }
        self.seen = Seen::In;
    }

    /// La question a sa réponse : un profil choisi, l'app ouverte, ou le hors ligne préféré.
    pub(super) fn settle(&mut self) {
        self.question = opening_question(SessionOrigin::ProfilePicked, true);
        self.required = false;
        self.late_since = None;
    }

    pub(super) fn question(&self) -> OpeningQuestion {
        self.question
    }

    /// La session du lancement précédent n'a pas encore été relue : il n'y a rien à trancher.
    pub(super) fn too_early(&self) -> bool {
        self.seen == Seen::Unknown
    }

    pub(super) fn required(&self) -> bool {
        self.required
    }

    /// L'app s'ouvre sans la question, d'après le miroir : la réponse du serveur peut encore l'imposer.
    pub(super) fn opened_from_mirror(&mut self, now: i64) {
        self.settle();
        self.late_since = Some(now);
    }

    /// La réponse du serveur, l'app déjà ouverte : impose-t-elle la question ? Une fois.
    pub(super) fn late_answer(&mut self, asks: bool, now: i64) -> bool {
        let Some(since) = self.late_since.take() else {
            return false;
        };
        late_answer_asks(asks, now - since, false)
    }
}

/// La session vient de changer (`session::install`, avant que l'évènement ne parte).
pub(crate) fn session_seen(context: &CoreContext, view: Option<&SessionView>) {
    context.with_state(|memory: &mut WhoMemory| memory.session_changed(view.map(|view| view.mode)));
}

/// Le serveur a fermé la séance d'un profil. Sur le mobile, « Qui regarde ? » s'impose : jamais le
/// compte sans son code. Le bureau, lui, dit la fin et garde sa règle d'ouverture.
pub(crate) async fn profile_ended(context: &CoreContext) {
    let mobile = matches!(context.services.device().await, Ok(device) if device.platform == Platform::Mobile);
    if mobile {
        context.with_state(|memory: &mut WhoMemory| {
            memory.settle();
            memory.required = true;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SERVER: Option<SessionMode> = Some(SessionMode::Server);
    const DIRECT: Option<SessionMode> = Some(SessionMode::Direct);

    #[test]
    fn the_first_session_of_the_process_asks_its_mirror_and_a_choice_answers() {
        let mut memory = WhoMemory::default();
        memory.session_changed(SERVER);
        assert_eq!(memory.question(), OpeningQuestion::MirrorFirst);
        memory.settle();
        // La session d'un profil remplace celle du compte : ce n'est pas une ouverture.
        memory.session_changed(SERVER);
        assert_eq!(memory.question(), OpeningQuestion::None);
    }

    #[test]
    fn a_sign_in_here_asks_the_server_and_never_in_direct() {
        let mut memory = WhoMemory::default();
        memory.session_changed(None);
        memory.session_changed(SERVER);
        assert_eq!(memory.question(), OpeningQuestion::ServerOnly);
        memory.session_changed(None);
        memory.session_changed(DIRECT);
        assert_eq!(memory.question(), OpeningQuestion::None);
    }

    #[test]
    fn a_late_answer_asks_once_and_only_in_time() {
        let mut memory = WhoMemory::default();
        memory.opened_from_mirror(1_000);
        assert_eq!(memory.question(), OpeningQuestion::None);
        assert!(memory.late_answer(true, 1_900));
        assert!(!memory.late_answer(true, 1_900), "une fois");
        memory.opened_from_mirror(1_000);
        assert!(!memory.late_answer(true, 9_000), "trop tard");
        memory.opened_from_mirror(1_000);
        memory.settle();
        assert!(!memory.late_answer(true, 1_100), "un profil choisi entre-temps");
    }

    #[test]
    fn signing_out_forgets_what_was_required() {
        let mut memory = WhoMemory {
            required: true,
            ..WhoMemory::default()
        };
        memory.session_changed(SERVER);
        assert!(memory.required());
        memory.session_changed(None);
        assert!(!memory.required());
    }
}
