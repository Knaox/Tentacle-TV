//! L'OUVERTURE d'une séance : un titre gardé se lit sur l'appareil, avant toute requête ; sinon le titre, où il
//! commence (la salle, l'instant demandé, la reprise), puis son flux.

use std::rc::Rc;

use super::ahead::{self, Groundwork};
use super::kept::{kept_item, kept_source, served_item};
use super::lines::with_track_lines;
use super::link;
use super::quality::source_quality;
use super::seat::Seat;
use super::setup::{PlayerNeighbours, PlayerTarget};
use super::state::Session;
use super::view::{PlayerExit, PlayerOpening, PlayerSessionNews};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::detail::watch_state::SeriesPlayTarget;
use crate::library::remote::data_door::{self, RemoteDataAnswer, RemoteDataIntent};
use crate::playback::intents::watch::watch_item;
use crate::playback::plan::prime_bitrate;
use crate::playback::watch::{WatchItem, WatchKind, watch_kind};
use crate::watch_together::playback_link::playback_facts;

/// Le titre à lire, pistes d'ouverture comprises.
pub(super) async fn load_item(context: &CoreContext, item_id: &str) -> Result<WatchItem, &'static str> {
    watch_item(context, item_id).await.map_err(|Refusal(code)| code)
}

/// Les pistes posées d'emblée : celles du titre ; un sous-titre d'index négatif : aucun, voulu.
pub(super) fn opening_tracks(watch: &WatchItem) -> (Option<f64>, Option<f64>) {
    let subtitle = watch.default_subtitle_index.filter(|index| *index >= 0.0);
    (watch.default_audio_index, subtitle)
}

/// L'instant demandé, s'il est DANS le film ; au-delà, la reprise ordinaire. PUR.
pub(super) fn asked_start(asked: Option<f64>, runtime: Option<f64>) -> Option<f64> {
    asked.filter(|start| start.is_finite() && *start >= 0.0 && runtime.is_none_or(|runtime| *start < runtime))
}

/// L'ouverture demandée par la salle de « Regarder ensemble » pour ce titre : à sa position, en pause si elle attend.
/// Hors d'une séance sur ce titre : rien, la reprise du membre vaut.
fn group_start(context: &CoreContext, item_id: &str) -> Option<(f64, bool)> {
    let facts = playback_facts(context, item_id, None);
    let seconds = facts.join_start_seconds.filter(|seconds| seconds.is_finite())?;
    Some((seconds.max(0.0), facts.join_paused))
}

/// Une série ou un conteneur n'a pas de flux : son épisode à lire, sinon sa fiche. `None` : il se lit.
async fn detour(context: &CoreContext, watch: &WatchItem) -> Option<PlayerExit> {
    let page = PlayerExit::Page {
        item_id: watch.item_id.clone(),
    };
    match watch_kind(&watch.item) {
        WatchKind::Playable => None,
        WatchKind::Container => Some(page),
        WatchKind::Series => {
            let intent = RemoteDataIntent::SeriesWatch {
                series_id: watch.item_id.clone(),
            };
            Some(match data_door::handle(context, intent).await {
                Ok(RemoteDataAnswer::SeriesWatch(view)) => match view.state.target {
                    SeriesPlayTarget::Episode { episode_id } => PlayerExit::Episode { item_id: episode_id },
                    _ => page,
                },
                _ => page,
            })
        }
    }
}

/// Les voisins de la soirée prennent la place de ceux de la série.
fn with_neighbours(watch: Rc<WatchItem>, neighbours: Option<&PlayerNeighbours>) -> Rc<WatchItem> {
    let Some(neighbours) = neighbours.filter(|both| both.previous.is_some() || both.next.is_some()) else {
        return watch;
    };
    let mut watch = WatchItem::clone(&watch);
    watch.next_episode.clone_from(&neighbours.next);
    watch.previous_episode.clone_from(&neighbours.previous);
    Rc::new(watch)
}

impl Session {
    /// Au titre chargé : l'instant demandé est retenu s'il est dans le film, oublié sinon.
    pub fn keep_start(&mut self, runtime: Option<f64>) -> Option<f64> {
        self.start = asked_start(self.start, runtime);
        self.start
    }
}

impl Seat {
    pub(super) async fn run(&self, target: PlayerTarget) {
        let context = &self.context;
        if let Some(source) = kept_source(context, &target).await {
            // La séance que le moteur sert (hors ligne : du disque) : Épisodes, Suivant, vignettes.
            let served = served_item(context, &target.item_id).await;
            let watch = Rc::new(kept_item(&target.item_id, &source, served));
            let engine = self.decide_engine(&watch).await;
            return self.start_kept(source, watch, engine);
        }
        // Ce qu'on a demandé en visant « Lire » : là, ou encore en route.
        let ahead = match ahead::claim(context, &target) {
            Some(work) => work.wait().await,
            None => None,
        };
        let loaded = match &ahead {
            Some(work) => Ok(work.watch.clone()),
            None => {
                // Au téléphone, « Lire » essaie toujours : la veille peut nous croire hors ligne jusqu'à sa prochaine
                // sonde, alors que le serveur est revenu (l'ancien lecteur demandait sans rien consulter).
                if self.with(|session| session.on_a_phone()) == Some(true) {
                    self.look_again().await;
                }
                // Rien de connu sur ce lien : la mesure s'amorce, sans que rien ne l'attende.
                if link::known(context).await.is_none() {
                    prime_bitrate(context);
                }
                load_item(context, &target.item_id).await.map(Rc::new)
            }
        };
        match loaded {
            Ok(watch) => self.item_loaded(watch, ahead).await,
            Err(code) => self.item_refused(code),
        }
    }

    fn item_refused(&self, code: &'static str) {
        self.with(|session| {
            session.item = Some(Err(code));
            session.opening = PlayerOpening::Failed;
        });
        self.say(PlayerSessionNews::ItemRefused { code: code.to_owned() });
        self.watch_failures();
        self.tell();
    }

    async fn item_loaded(&self, watch: Rc<WatchItem>, ahead: Option<Rc<Groundwork>>) {
        if ahead.is_none()
            && let Some(to) = detour(&self.context, &watch).await
        {
            return self.say(PlayerSessionNews::Leave { to });
        }
        let engine = match &ahead {
            Some(work) => Some(work.engine.clone()),
            None => self.decide_engine(&watch).await,
        };
        // En séance sur ce titre : la position de la SALLE, en pause si elle attend ; sinon l'instant demandé ; sinon
        // la reprise. Une salle qui a fini ce titre (son heure court sans lecteur) ne l'ouvre pas au-delà de sa fin.
        let group = group_start(&self.context, &watch.item_id);
        let (audio, subtitle) = opening_tracks(&watch);
        let runtime = watch.runtime_seconds;
        let opened = self.with(|session| {
            let watch = with_neighbours(watch, session.neighbours.as_ref());
            let watch = with_track_lines(watch, &session.setup);
            let asked = session.keep_start(runtime);
            session.audio = audio;
            session.subtitle = subtitle;
            session.join_paused = group.is_some_and(|(_, paused)| paused);
            session.in_group = session.in_group || group.is_some();
            session.source = source_quality(&watch.item);
            session.item = Some(Ok(watch.clone()));
            if let Some(engine) = engine {
                session.engine = engine;
            }
            let start = asked_start(group.map(|(seconds, _)| seconds), runtime)
                .or(asked)
                .or(watch.resume_seconds);
            (watch, start.unwrap_or(0.0))
        });
        let Some((watch, start)) = opened else { return };
        self.say(PlayerSessionNews::Item {
            item: Box::new(WatchItem::clone(&watch)),
        });
        self.show_the_room();
        self.measure_aside();
        self.reopen_with(start, ahead);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instant_beyond_the_end_is_forgotten() {
        assert_eq!(asked_start(Some(90.0), Some(100.0)), Some(90.0));
        assert_eq!(asked_start(Some(100.0), Some(100.0)), None);
        assert_eq!(asked_start(Some(90.0), None), Some(90.0));
        for wrong in [-1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(asked_start(Some(wrong), None), None, "{wrong}");
        }
    }
}
