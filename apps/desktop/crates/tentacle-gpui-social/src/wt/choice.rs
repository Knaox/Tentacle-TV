//! UN TITRE CHOISI, SEUL DANS SON GROUPE : il attend dans la salle au lieu de partir. Toute l'app dit « lire » par
//! la même adresse (`/watch/<titre>` : une carte, une fiche, la recherche, l'Affinité) ; une GARDE de route suffit
//! donc. Seul ou pas, c'est le moteur qui le dit (`WtSessionView::choice_waits`). À deux, rien ne change : le titre
//! part pour tous.
//!
//! Ce que la garde laisse passer, même seul : ce que la salle lance elle-même (`Seat::launch`), et tout ce qui
//! s'enchaîne depuis le lecteur (l'épisode suivant). Hors ligne, il n'y a pas de salle : le titre gardé se lit.
use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, Context};
use tentacle_client::{
    LibraryAnswer, LibraryIntent, RemoteDataAnswer, RemoteDataIntent, WatchTogetherIntent, WtRoomState, WtSessionView,
    WtTransport,
};
use tentacle_gpui_kit::cards::ask;
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{connectivity, engine};

use super::{Seat, page, seat_view};

/// Ce que la garde retient d'une adresse à l'autre.
#[derive(Default)]
pub(super) struct Choice {
    /// Le titre que la salle lance : il passe.
    passing: Option<String>,
    /// On est au lecteur : ce qui s'y enchaîne passe.
    on_player: bool,
    /// L'adresse retenue à l'instant, pour la salle.
    chosen: Option<Route>,
}

pub(super) type Shared = Rc<RefCell<Choice>>;

/// Le titre d'une adresse de lecture. PUR.
fn title_of(route: &Route) -> Option<&str> {
    route.path.strip_prefix("/watch/").filter(|id| !id.is_empty())
}

impl Choice {
    /// Cette adresse part-elle, même seul ? PUR.
    fn lets(&self, item_id: &str) -> bool {
        self.on_player || self.passing.as_deref() == Some(item_id)
    }
}

/// Le titre que la salle montre : celui qui attend, sinon celui du groupe.
pub(super) fn shown(view: &WtSessionView) -> Option<String> {
    let of_room = || view.room.as_ref().and_then(|room| room.item_id.clone());
    view.waiting_item_id.clone().or_else(of_room)
}

/// Quelqu'un regarde-t-il le titre de la salle ?
pub(super) fn live(room: &WtRoomState) -> bool {
    room.item_id.is_some() && room.members.iter().any(|member| member.in_playback)
}

fn waits(cx: &App) -> bool {
    !connectivity::offline(cx) && seat_view(cx).is_some_and(|view| view.choice_waits)
}

/// Pose la garde.
pub(super) fn guard(choice: Shared, cx: &mut App) {
    route::add_guard(cx, move |route: &Route, cx: &App| {
        let item_id = title_of(route)?;
        if choice.borrow().lets(item_id) || !waits(cx) {
            return None;
        }
        choice.borrow_mut().chosen = Some(route.clone());
        Some(Route::from(page::PATH))
    });
}

impl Seat {
    /// L'adresse a changé : où l'on est, et le titre que la garde vient de retenir.
    pub(super) fn follow_choice(&mut self, cx: &mut Context<Self>) {
        let here = route::current(cx);
        if let Some(item_id) = title_of(&here) {
            let mut choice = self.choice.borrow_mut();
            // La garde peut ne pas être encore passée : une adresse qu'elle va retenir n'est pas le lecteur.
            choice.on_player = choice.lets(item_id) || !waits_of(self, cx);
            return;
        }
        let chosen = {
            let mut choice = self.choice.borrow_mut();
            (choice.on_player, choice.passing) = (false, None);
            choice.chosen.take()
        };
        let Some(chosen) = chosen.filter(|_| here.path == page::PATH) else {
            return;
        };
        self.put_on(chosen, cx);
        // Choisi DEPUIS la salle (la recherche, une affiche) : on y est déjà, le retour ne la redit pas.
        if route::previous(cx).is_some_and(|(before, _)| before.path == page::PATH) {
            route::back(cx);
        }
    }

    /// Ce titre se met au programme de la salle. L'adresse est gardée telle quelle : sa version, son instant.
    pub(super) fn put_on(&mut self, address: Route, cx: &mut Context<Self>) {
        let Some(item_id) = title_of(&address).map(str::to_owned) else {
            return;
        };
        if let Some(view) = self.view.as_mut() {
            // La salle le montre tout de suite ; le moteur le redira.
            view.waiting_item_id = Some(item_id.clone());
        }
        self.address = Some(address);
        self.name_episode(item_id.clone(), cx);
        self.ask(WatchTogetherIntent::SessionProgram { item_id: Some(item_id) }, cx);
    }

    /// Une série choisie sans son épisode : la salle montre celui qui se lira (l'entamé, sinon le premier non vu).
    fn name_episode(&mut self, item_id: String, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |seat, cx| {
            let intent = LibraryIntent::RemoteData(RemoteDataIntent::Item {
                item_id: item_id.clone(),
            });
            let Ok(LibraryAnswer::RemoteData(RemoteDataAnswer::Item(item))) = client.ask(intent).await else {
                return;
            };
            if item.r#type != "Series" {
                return;
            }
            let play = ask::series_play(&client, &item_id).await;
            let Some(episode) = play.and_then(|play| play.episode_id) else {
                return;
            };
            let _ = seat.update(cx, |seat, cx| {
                let still = |view: &WtSessionView| view.waiting_item_id.as_deref() == Some(item_id.as_str());
                if seat.view.as_ref().is_some_and(still) {
                    seat.put_on(Route::from(format!("/watch/{episode}")), cx);
                }
            });
        })
        .detach();
    }

    /// « Lancer pour tous » : le titre que montre la salle part, chez tous ceux qui y sont.
    pub(super) fn launch(&mut self, cx: &mut Context<Self>) {
        let Some((item_id, room, tentacle)) = self.view.as_ref().and_then(|view| {
            let tentacle = view.transport == Some(WtTransport::Tentacle);
            Some((shown(view)?, view.room.clone()?, tentacle))
        }) else {
            return;
        };
        let address = self
            .address
            .clone()
            .filter(|address| title_of(address) == Some(item_id.as_str()))
            .unwrap_or_else(|| Route::from(format!("/watch/{item_id}")));
        // Le titre que la salle a DÉJÀ, que plus personne ne regarde : le moteur remet d'abord son heure en place.
        let again = tentacle && room.item_id.as_deref() == Some(item_id.as_str()) && !live(&room);
        if !again {
            return self.open(address, cx);
        }
        if std::mem::replace(&mut self.busy, true) {
            return;
        }
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |seat, cx| {
            let _ = client.ask(WatchTogetherIntent::SessionLaunch { item_id }).await;
            let _ = seat.update(cx, |seat, cx| {
                seat.busy = false;
                cx.notify();
                // Parti ailleurs pendant ce temps : on ne le ramène pas.
                if page::shown(cx) {
                    seat.open(address, cx);
                }
            });
        })
        .detach();
    }

    /// Ouvre le lecteur sur cette adresse : la garde la laisse passer.
    pub(super) fn open(&mut self, address: Route, cx: &mut Context<Self>) {
        self.let_pass(title_of(&address));
        route::navigate(address, cx);
    }

    pub(super) fn let_pass(&self, item_id: Option<&str>) {
        self.choice.borrow_mut().passing = item_id.map(str::to_owned);
    }
}

/// Comme `waits`, depuis la séance elle-même (elle ne se relit pas pendant qu'elle se met à jour).
fn waits_of(seat: &Seat, cx: &App) -> bool {
    !connectivity::offline(cx) && seat.view.as_ref().is_some_and(|view| view.choice_waits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_hall_launches_and_what_follows_on_the_player_goes_through() {
        let mut choice = Choice::default();
        assert!(!choice.lets("film"));
        choice.passing = Some("film".to_owned());
        assert!(choice.lets("film") && !choice.lets("autre"));
        // L'épisode suivant, choisi depuis le lecteur.
        choice.on_player = true;
        assert!(choice.lets("autre"));
    }

    #[test]
    fn only_the_player_address_is_a_choice() {
        assert_eq!(title_of(&Route::parse("/watch/a?version=v")), Some("a"));
        for other in ["/watch/", "/media/a", "/watch-together", "/"] {
            assert_eq!(title_of(&Route::parse(other)), None, "{other}");
        }
    }
}
