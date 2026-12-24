//! LA PASTILLE « Quitter » de « voir en tant que » (`ImpersonationBanner.tsx`) : tant qu'un
//! administrateur parcourt l'app avec le jeton d'un compte, « Vous naviguez en tant que X » en bas de
//! la fenêtre, et la sortie en un clic — la session de l'administrateur, mise de côté à l'entrée,
//! revient (`AdminIntent::ImpersonationStop`), puis l'accueil. Sans elle, le bureau n'avait que la
//! déconnexion pour sortir du mode (retour de Damien, 11/12), alors que la confirmation de l'entrée
//! promet cette pastille.
//!
//! L'état se relit à chaque changement de COMPTE (`AdminIntent::ImpersonationState`) ; jamais sur la
//! scène du lecteur. Un avis parmi les autres (`kit::notice`), sans croix : le mode dure tant qu'on n'en sort pas.
use gpui::{App, AppContext, Context, Entity, Subscription};
use tentacle_client::{AdminAnswer, AdminIntent, ImpersonationState};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::notice::{self, Notice, Stage, Weight};
use tentacle_gpui_kit::{Icon, engine, route, session, t};

struct Pill {
    state: Option<ImpersonationState>,
    leaving: bool,
    /// Le compte pour lequel l'état a été demandé : il ne se relit que quand le compte change.
    asked_for: Option<String>,
    _session: Subscription,
}

impl Pill {
    fn follow(&mut self, cx: &mut Context<Self>) {
        let user = session::view(cx).map(|view| view.user_id);
        if user == self.asked_for {
            return;
        }
        self.asked_for = user.clone();
        self.leaving = false;
        if user.is_none() {
            self.state = None;
            cx.notify();
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |this, cx| {
            let answer = client.ask(AdminIntent::ImpersonationState).await;
            this.update(cx, |pill, cx| {
                // La réponse d'un compte déjà quitté ne vaut plus.
                if pill.asked_for != user {
                    return;
                }
                pill.state = match answer {
                    Ok(AdminAnswer::ImpersonationState(state)) => state,
                    _ => None,
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        if self.leaving {
            return;
        }
        self.leaving = true;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |this, cx| {
            let answer = client.ask(AdminIntent::ImpersonationStop).await;
            this.update(cx, |pill, cx| {
                pill.leaving = false;
                cx.notify();
                match answer {
                    // La session de l'administrateur est reposée : ses écrans repartent de l'accueil.
                    Ok(AdminAnswer::ImpersonationStop(_)) => {
                        pill.state = None;
                        route::replace("/", cx);
                    }
                    _ => toast::failed(cx, t!("common:error")),
                }
            })
            .ok();
        })
        .detach();
    }
}

/// Ce que l'avis dit : rien hors du mode, rien sur le lecteur.
fn said(pill: &Entity<Pill>, stage: Stage, cx: &App) -> Option<Notice> {
    let state = pill.read(cx).state.as_ref().filter(|_| stage == Stage::Page)?;
    let notice = Notice::new("impersonation", Weight::Info, Icon::Eye);
    if pill.read(cx).leaving {
        return Some(notice.title(t!("common:impersonationLeaving")).busy());
    }
    let pill = pill.downgrade();
    let notice = notice
        .title(t!("common:impersonationActive", name = state.target_name))
        .primary(t!("common:impersonationLeave"), move |_, cx| {
            pill.update(cx, |pill, cx| pill.leave(cx)).ok();
        });
    Some(notice)
}

/// La source de l'avis, qui suit le compte.
pub(crate) fn install(cx: &mut App) {
    let pill: Entity<Pill> = cx.new(|cx| {
        let mut pill = Pill {
            state: None,
            leaving: false,
            asked_for: None,
            _session: session::observe(cx, Pill::follow),
        };
        pill.follow(cx);
        pill
    });
    cx.observe(&pill, |_, cx| notice::changed(cx)).detach();
    notice::source(cx, move |stage, _, cx| said(&pill, stage, cx).into_iter().collect());
}
