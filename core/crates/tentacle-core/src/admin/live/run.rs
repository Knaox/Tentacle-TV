//! Les fils : relire l'instantané tant qu'on le suit, faire avancer les commandes tant qu'il y en a une.

use super::held::{Held, say};
use super::{AdminEvent, LiveOutcome};
use crate::admin::session_rules::feedback::CommandKind;
use crate::admin::sessions_page::{SessionAction, SessionActionResult, read_sessions_page, session_action};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::text::said::Said;

const EVERY_MS: u64 = 3_000;
const SETTLE_EVERY_MS: u64 = 500;

fn tell(context: &CoreContext) {
    let view = Box::new(context.read_state(Held::view));
    context.events.emit(&Event::Admin(AdminEvent::Live { view }));
}

/// Les commandes avancent ; ce qui a changé se dit.
fn settle(context: &CoreContext) -> bool {
    let now = context.now_ms() as f64;
    let (changed, stopped) = context.with_state(|held: &mut Held| held.settle(now));
    for said in stopped {
        context.events.emit(&Event::Admin(AdminEvent::LiveSaid { said }));
    }
    changed
}

/// Relit l'instantané. `false` : on ne suit plus.
async fn read(context: &CoreContext, follow: u64) -> bool {
    let current = |held: &Held| (held.followed && held.follow == follow).then(|| held.locale.clone());
    let Some(locale) = context.read_state(current) else {
        return false;
    };
    let page = read_sessions_page(context, &locale).await;
    let still = context.with_state(|held: &mut Held| {
        if !held.followed || held.follow != follow {
            return false;
        }
        match page {
            Ok(page) => held.read(page),
            Err(_) => held.refused = true,
        }
        true
    });
    if still {
        settle(context);
        tell(context);
    }
    still
}

pub(super) fn follow(context: &CoreContext, locale: String) {
    let follow = context.with_state(|held: &mut Held| {
        held.follow += 1;
        held.followed = true;
        held.refused = false;
        held.locale = locale;
        held.follow
    });
    let context = context.clone();
    context.clone().tasks.spawn(async move {
        while read(&context, follow).await {
            context.timers.wait(EVERY_MS).await;
        }
    });
}

/// Rien ne se garde : la page suivante, un autre compte peut-être, repart de zéro. Une commande partie finit son chemin.
pub(super) fn leave(context: &CoreContext) {
    context.with_state(|held: &mut Held| {
        held.followed = false;
        held.page = None;
    });
}

fn tick(context: &CoreContext) {
    if context.with_state(|held: &mut Held| std::mem::replace(&mut held.ticking, true)) {
        return;
    }
    let context = context.clone();
    context.clone().tasks.spawn(async move {
        loop {
            context.timers.wait(SETTLE_EVERY_MS).await;
            if settle(&context) {
                tell(&context);
            }
            let over = context.with_state(|held: &mut Held| {
                held.ticking = held.pending();
                !held.ticking
            });
            if over {
                return;
            }
        }
    });
}

fn aim_of(action: &SessionAction) -> (&str, CommandKind) {
    match action {
        SessionAction::Playstate { session_id, command } => (
            session_id,
            match command.as_str() {
                "Pause" => CommandKind::Pause,
                "Unpause" => CommandKind::Unpause,
                _ => CommandKind::Stop,
            },
        ),
        SessionAction::GroupStop { group_id } => (group_id, CommandKind::Stop),
        SessionAction::Message { session_id, .. } => (session_id, CommandKind::Message),
        SessionAction::GroupMessage { group_id, .. } => (group_id, CommandKind::Message),
    }
}

/// Un geste de salle : combien de lecteurs l'ont reçu.
fn told(key: &str, result: &SessionActionResult) -> Said {
    let delivered = f64::from(result.delivered);
    say(key)
        .with("count", delivered)
        .with("delivered", delivered)
        .with("total", f64::from(result.total))
}

/// Ce qui en est dit, et s'il a porté.
fn outcome(
    action: &SessionAction,
    answer: Result<SessionActionResult, Refusal>,
    name: Option<String>,
) -> (LiveOutcome, bool) {
    let made = |said: Option<Said>, good: bool| (LiveOutcome { sent: true, said, good }, good);
    match (action, answer) {
        // La feuille d'un message garde le texte et le dit elle-même.
        (SessionAction::Message { .. } | SessionAction::GroupMessage { .. }, Err(_)) => {
            let unsent = LiveOutcome {
                sent: false,
                said: None,
                good: false,
            };
            (unsent, false)
        }
        (_, Err(_)) => {
            let failed = LiveOutcome {
                sent: false,
                said: Some(say("actionFailed")),
                good: false,
            };
            (failed, false)
        }
        // L'appui ne dit rien : c'est l'instantané suivant qui dit « fait ».
        (SessionAction::Playstate { .. }, Ok(_)) => made(None, true),
        (SessionAction::Message { .. }, Ok(_)) => {
            made(Some(say("sentTo").with("name", name.unwrap_or_default())), true)
        }
        (SessionAction::GroupStop { .. }, Ok(result)) if result.dissolved => {
            made(Some(told("groupClosed", &result)), true)
        }
        (SessionAction::GroupStop { .. }, Ok(result)) => {
            made(Some(told("stoppedGroup", &result)), result.delivered > 0)
        }
        (SessionAction::GroupMessage { .. }, Ok(result)) if result.via_chat => {
            made(Some(told("sentGroupChat", &result)), true)
        }
        (SessionAction::GroupMessage { .. }, Ok(result)) => {
            made(Some(told("sentGroup", &result)), result.delivered > 0)
        }
    }
}

pub(super) async fn act(context: &CoreContext, action: &SessionAction) -> LiveOutcome {
    let (id, command) = aim_of(action);
    let now = || context.now_ms() as f64;
    context.with_state(|held: &mut Held| held.begin(id, command, now()));
    tell(context);
    tick(context);
    let answer = session_action(context, action).await;
    let name = context.read_state(|held: &Held| held.name(id).map(str::to_owned));
    let (outcome, accepted) = outcome(action, answer, name);
    context.with_state(|held: &mut Held| held.end(id, accepted, now()));
    tell(context);
    // L'effet se voit dans l'instantané : on n'attend pas le prochain tour pour le chercher.
    if command != CommandKind::Message {
        let follow = context.read_state(|held: &Held| held.follow);
        let context = context.clone();
        context.clone().tasks.spawn(async move {
            read(&context, follow).await;
        });
    }
    outcome
}
