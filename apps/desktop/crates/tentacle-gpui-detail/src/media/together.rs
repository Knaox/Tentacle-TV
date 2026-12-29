//! « REGARDER ENSEMBLE » dans la capsule de la fiche — `useWtDetailAction.ts`, `DetailActionCapsule.tsx` :
//! hors groupe, créer le groupe avec CE titre au programme ; l'hôte d'un groupe y invite (« Inviter »,
//! bouton actif) ; un groupe du compte sur un AUTRE appareil : « Rejoindre ici ». Un membre qui n'est pas
//! l'hôte, une collection, un compte sans droit de créer : rien. La décision se lit dans la séance du
//! moteur (`WtSessionView`) ; le GESTE est à la zone de Watch Together (`ensemble`), par son action
//! nommée `watch_together::DetailAction { item_id }` — sans elle, le panneau Watch Together de la barre.
use gpui::{Context, Subscription};
use serde_json::json;
use tentacle_client::{
    Client, Event, FicheView, Refused, WatchTogetherAnswer, WatchTogetherIntent, WtSessionView, WtTitleAction,
};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::Button;
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::{Icon, i18n};

use super::actions::wide;
use super::{MediaPage, state};

pub struct TogetherState {
    asked: bool,
    pub view: Resource<Option<WtSessionView>>,
    _events: Option<Subscription>,
}

impl Default for TogetherState {
    fn default() -> Self {
        Self {
            asked: false,
            view: Resource::idle(),
            _events: None,
        }
    }
}

async fn session(client: Client) -> Result<Option<WtSessionView>, Refused> {
    Ok(match client.ask(WatchTogetherIntent::SessionView).await? {
        WatchTogetherAnswer::SessionView(view) | WatchTogetherAnswer::SessionOpen(view) => Some(*view),
        _ => None,
    })
}

impl MediaPage {
    /// La séance, lue une fois puis suivie (l'évènement `session` du moteur la redit).
    pub(crate) fn ensure_together(&mut self, cx: &mut Context<Self>) {
        if self.together.asked || state::offline(cx) || !state::capability(cx, "watchTogether.session") {
            return;
        }
        self.together.asked = true;
        self.together.view = Resource::load(cx, |page| &mut page.together.view, session);
        self.together._events = Some(engine::on_event(cx, |page: &mut MediaPage, event, cx| {
            if let Event::WatchTogether(tentacle_client::WatchTogetherEvent::Session { view, .. }) = event {
                page.together.view.set(Some((**view).clone()));
                cx.notify();
            }
        }));
    }
}

/// Le bouton, s'il a un sens (`useWtDetailAction` rend `null` sinon).
pub fn button(page: &MediaPage, view: &FicheView) -> Option<Button> {
    let session = page.together.view.get().cloned().flatten()?;
    // Le moteur dit le geste ; en direct, où un groupe n'a pas d'hôte, l'ordinateur n'invite pas depuis une fiche.
    let action = session.title_action.filter(|_| view.together)?;
    let label = i18n::tr(match action {
        WtTitleAction::Invite if !session.is_host => return None,
        WtTitleAction::Invite => "watchTogether:invite",
        WtTitleAction::JoinHere => "watchTogether:elsewhereJoinHere",
        WtTitleAction::Create => "watchTogether:watchTogetherAction",
    });
    let item_id = view.id.clone();
    Some(
        wide("detail.together", Icon::UsersThree, label).on_click(move |_, window, cx| {
            cx.stop_propagation();
            match cx.build_action("watch_together::DetailAction", Some(json!({ "item_id": item_id }))) {
                // Envoyée APRÈS le clic : sinon la propagation repart (piège relevé par `accueil`).
                Ok(action) => cx.defer(move |cx| cx.dispatch_action(action.as_ref())),
                Err(_) => {
                    bar::run(BarAction::WatchTogether, None, window, cx);
                }
            }
        }),
    )
}
