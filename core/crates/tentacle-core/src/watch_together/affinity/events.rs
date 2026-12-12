//! Ce qu'un message `wt:affinity` change à l'écran (`affinityEvents.ts`) : l'état
//! est appliqué, puis les effets. La séance est un mode PARTAGÉ — lancée par un
//! autre, elle s'ouvre chez moi sur la pile (sauf devant un film : un avis) ; un
//! match chez qui ne swipe pas : un avis ; écarté ou défait : la pile reprend, et
//! on dit pourquoi ; refermée : la modale se ferme chez tous, avec la raison, et
//! un lancement m'emmène si je swipais. Modale ouverte, un fait se dit DANS la
//! modale (`notice`) ; fermée, par un avis.

use super::model::AffinityMessage;
use super::store::{AffinityStore, ModalView, Said, Toast};

/// Ce que l'écran donne à la règle : qui je suis, ce que je regarde, le nom d'un membre.
pub struct EventContext<'a> {
    pub self_id: &'a str,
    pub watching: bool,
    pub now: i64,
    pub name_of: &'a dyn Fn(Option<&str>) -> String,
}

/// Ce qui change à l'écran, hors du magasin.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    /// L'état a été pris (un plus vieux est écarté).
    pub applied: bool,
    pub toasts: Vec<Toast>,
    /// La pile vient de s'ouvrir chez moi : ce qui la couvrirait se ferme (la salle).
    pub deck_opened: bool,
    /// Un fait vient d'être dit dans la modale (son numéro, pour l'effacer).
    pub notice: Option<u64>,
}

fn toast(outcome: &mut Outcome, tone: &str, said: Said) {
    outcome.toasts.push(Toast {
        tone: tone.to_owned(),
        said,
    });
}

fn said(key: &str, name: &str) -> Said {
    Said {
        key: key.to_owned(),
        name: Some(name.to_owned()),
        ..Said::default()
    }
}

pub fn handle_message(store: &mut AffinityStore, message: AffinityMessage, context: &EventContext) -> Outcome {
    let mut outcome = Outcome::default();
    let before_state = store.state.is_some();
    let was_open = store.open;
    if !store.apply_push(message.state.clone()) {
        return outcome;
    }
    outcome.applied = true;
    let origin = message.origin_user_id.as_deref();
    let from_other = origin.is_some_and(|origin| origin != context.self_id);
    let name = (context.name_of)(origin);
    let cause = message.cause.as_str();

    // Refermée : la modale se ferme chez tous, lanceur compris.
    let Some(state) = &message.state else {
        store.close();
        match (cause, &message.matched) {
            ("launch", Some(matched)) if from_other => {
                if was_open {
                    store.arm_launch_follow(context.now);
                }
                let mut text = said("affinityLaunchedBy", &name);
                text.title = Some(matched.title.clone());
                toast(&mut outcome, "info", text);
            }
            ("quit", _) if from_other && before_state => toast(&mut outcome, "info", said("affinityQuitBy", &name)),
            ("end", _) if before_state => toast(&mut outcome, "info", Said::key("affinityEnded")),
            _ => {}
        }
        return outcome;
    };

    match cause {
        "start" | "switch" => {
            if !from_other {
                // Lancée par moi, d'un autre appareil : elle s'ouvre ici aussi.
                if !was_open && !context.watching {
                    store.open(Some(ModalView::Deck));
                }
                return outcome;
            }
            let mut text = said(
                if cause == "switch" {
                    "affinitySwitchedBy"
                } else {
                    "affinityStartedBy"
                },
                &name,
            );
            text.kind = Some(state.kind);
            if context.watching {
                toast(&mut outcome, "info", text);
                return outcome;
            }
            // Lancée chez l'un, ouverte chez tous : sur la pile, par-dessus la salle.
            outcome.deck_opened = true;
            if was_open {
                store.show_view(ModalView::Deck);
            } else {
                store.open(Some(ModalView::Deck));
            }
            outcome.notice = Some(store.show_notice(origin.map(str::to_owned), text));
        }
        "quit" => {
            // À trois ou plus, les autres swipent encore.
            if from_other && was_open {
                outcome.notice = Some(store.show_notice(origin.map(str::to_owned), said("affinityQuitBy", &name)));
            }
            announce_to_outsiders(&message, context, &mut outcome);
        }
        "match" => announce_to_outsiders(&message, context, &mut outcome),
        "dismiss" => {
            if let Some(matched) = message.matched.as_ref().filter(|_| from_other && was_open) {
                let mut text = said("affinityDismissedBy", &name);
                text.title = Some(matched.title.clone());
                outcome.notice = Some(store.show_notice(origin.map(str::to_owned), text));
            }
        }
        "unmatch" => {
            if let Some(matched) = message.matched.as_ref().filter(|_| was_open) {
                let mut text = Said::key("affinityUnmatched");
                text.title = Some(matched.title.clone());
                outcome.notice = Some(store.show_notice(origin.map(str::to_owned), text));
            }
        }
        _ => {}
    }
    outcome
}

/// Un match chez qui ne swipe pas : un avis — les participants l'ont à l'écran.
fn announce_to_outsiders(message: &AffinityMessage, context: &EventContext, outcome: &mut Outcome) {
    let Some(state) = &message.state else { return };
    let Some(first) = message.match_keys.first() else {
        return;
    };
    if state.has_participant(context.self_id) {
        return;
    }
    if let Some(matched) = state.proposals.iter().find(|matched| &matched.key == first) {
        let mut text = Said::key("affinityMatchTitle");
        text.title = Some(matched.title.clone());
        toast(outcome, "success", text);
    }
}

/// Après une relecture de l'état (montage, reconnexion, séance périmée) : participant d'une séance
/// ouverte, elle se rouvre chez moi ; ma pile ouverte sur une séance disparue, elle se ferme et le dit.
pub fn reconcile(store: &mut AffinityStore, context: &EventContext) -> Vec<Toast> {
    let Some(state) = &store.state else {
        if store.open && store.view == ModalView::Deck {
            store.close();
            return vec![Toast {
                tone: "info".to_owned(),
                said: Said::key("affinityClosed"),
            }];
        }
        return Vec::new();
    };
    // Masquée par moi (la page d'une carte) : la séance continue, la modale attend qu'on la rouvre.
    if store.open || context.watching || store.hidden == Some(state.session_id) {
        return Vec::new();
    }
    if state.has_participant(context.self_id) {
        store.open(Some(ModalView::Deck));
    }
    Vec::new()
}
