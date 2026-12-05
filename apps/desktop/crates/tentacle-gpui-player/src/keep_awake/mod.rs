//! L'ORDINATEUR NE S'ENDORT PAS PENDANT UNE LECTURE (M-4, vague 4M).
//!
//! Chaque source de lecture DIT ce qu'elle fait (`report`) : un lecteur vidéo — celui de la scène,
//! son PiP, la bande-annonce ouverte, la page d'essai : tout `video::Player` le dit de lui-même à
//! chaque état publié —, et la musique d'Octave. La règle est au moteur
//! (`tentacle_core::playback::keep_awake` : l'écran pour une image qui joue, le système pour la
//! musique, une grâce de cinq minutes à la pause) ; ici, le registre des sources, le minuteur de fin
//! de grâce, et l'application au système (`system`).
//!
//! Rien n'est tenu sans lecture : fermée, arrêtée ou en échec, une source sort du registre ; à la
//! sortie de l'app, le système reprend ce que le processus tenait.

mod system;

use std::time::{Duration, Instant};

use gpui::{App, Context, EntityId, Global, Task};
use tentacle_core::playback::keep_awake::{self as rule, Activity, Hold};

use crate::contract::{PlayerPhase, PlayerState};

/// Qui joue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Un lecteur vidéo (`video::Player`), par son entité.
    Video(EntityId),
    /// La musique d'Octave.
    Music,
}

impl Source {
    fn has_picture(self) -> bool {
        matches!(self, Self::Video(_))
    }
}

/// Ce que fait une source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Stopped,
    Playing,
    Paused,
}

impl Status {
    /// L'état d'un lecteur vidéo : il joue dès l'ouverture (l'image va venir), il est en pause à la
    /// pause comme à la fin (son dernier écran encore là), arrêté sans fichier ou en échec.
    pub fn of_player(state: &PlayerState) -> Self {
        match state.phase {
            PlayerPhase::Idle | PlayerPhase::Failed => Self::Stopped,
            PlayerPhase::Ended => Self::Paused,
            PlayerPhase::Loading | PlayerPhase::Ready if state.paused => Self::Paused,
            PlayerPhase::Loading | PlayerPhase::Ready => Self::Playing,
        }
    }
}

/// Les sources qui ne sont pas arrêtées, avec l'instant de leur dernier changement.
#[derive(Default)]
struct Sources(Vec<(Source, Status, Instant)>);

impl Sources {
    /// Range l'état d'une source ; faux s'il n'a pas changé.
    fn set(&mut self, source: Source, status: Status, now: Instant) -> bool {
        let at = self.0.iter().position(|(known, ..)| *known == source);
        match (at, status) {
            (None, Status::Stopped) => false,
            (None, _) => {
                self.0.push((source, status, now));
                true
            }
            (Some(at), Status::Stopped) => {
                self.0.swap_remove(at);
                true
            }
            (Some(at), _) if self.0[at].1 == status => false,
            (Some(at), _) => {
                self.0[at] = (source, status, now);
                true
            }
        }
    }

    /// Les faits que lit la règle du moteur.
    fn facts(&self, now: Instant) -> Vec<rule::Source> {
        self.0
            .iter()
            .map(|(source, status, since)| rule::Source {
                picture: source.has_picture(),
                activity: match status {
                    Status::Stopped => Activity::Stopped,
                    Status::Playing => Activity::Playing,
                    Status::Paused => Activity::Paused {
                        for_ms: u64::try_from(now.saturating_duration_since(*since).as_millis()).unwrap_or(u64::MAX),
                    },
                },
            })
            .collect()
    }
}

struct Registry {
    sources: Sources,
    held: Hold,
    keeper: system::Keeper,
    /// Le minuteur de la fin d'une grâce (remplacé, il s'annule).
    recheck: Option<Task<()>>,
}

impl Global for Registry {}

/// Une source dit ce qu'elle fait. Sans effet si rien n'a changé : se dit à chaque état publié.
pub fn report(cx: &mut App, source: Source, status: Status) {
    let now = Instant::now();
    if !cx.has_global::<Registry>() {
        if status == Status::Stopped {
            return;
        }
        cx.set_global(Registry {
            sources: Sources::default(),
            held: Hold::Nothing,
            keeper: system::Keeper::default(),
            recheck: None,
        });
    }
    if cx.global_mut::<Registry>().sources.set(source, status, now) {
        settle(cx, now);
    }
}

/// Un lecteur vidéo dit ce qu'il fait, à chaque état publié (sans effet si rien n'a changé).
pub(crate) fn report_player(cx: &mut Context<crate::video::Player>, state: &PlayerState) {
    let source = Source::Video(cx.entity_id());
    report(cx, source, Status::of_player(state));
}

/// Un lecteur lâché sans `stop` (sa vue fermée) ne tient plus l'écran éveillé.
pub(crate) fn release_with_player(cx: &mut Context<crate::video::Player>) {
    let source = Source::Video(cx.entity_id());
    cx.on_release(move |_, cx| report(cx, source, Status::Stopped)).detach();
}

/// La musique d'Octave joue (ou se charge pour jouer) — faux à la pause, à l'arrêt, à la fin.
pub fn report_music(cx: &mut App, playing: bool) {
    let status = if playing { Status::Playing } else { Status::Stopped };
    report(cx, Source::Music, status);
}

/// Demande à la règle, applique ce qui a changé, arme le minuteur de la prochaine échéance.
fn settle(cx: &mut App, now: Instant) {
    let registry = cx.global_mut::<Registry>();
    let facts = registry.sources.facts(now);
    let hold = rule::decide(&facts);
    if hold != registry.held {
        registry.held = hold;
        registry.keeper.apply(hold);
        eprintln!("[veille] {}", describe(hold));
    }
    let recheck = rule::recheck_in_ms(&facts).map(|ms| {
        cx.spawn(async move |cx| {
            // Un rien après l'échéance : la règle doit avoir changé d'avis quand on la redemande.
            cx.background_executor().timer(Duration::from_millis(ms + 50)).await;
            let _ = cx.update(|cx| settle(cx, Instant::now()));
        })
    });
    cx.global_mut::<Registry>().recheck = recheck;
}

fn describe(hold: Hold) -> &'static str {
    match hold {
        Hold::Nothing => "rien n'est tenu",
        Hold::System => "le système reste éveillé (musique)",
        Hold::Display => "l'écran reste allumé (vidéo)",
    }
}

/// Bancs : ce que l'app tient du système en ce moment.
pub fn held(cx: &App) -> Hold {
    cx.try_global::<Registry>()
        .map_or(Hold::Nothing, |registry| registry.held)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(phase: PlayerPhase, paused: bool) -> PlayerState {
        PlayerState {
            phase,
            paused,
            ..Default::default()
        }
    }

    #[test]
    fn a_player_plays_from_its_opening_and_is_paused_at_its_end() {
        assert_eq!(Status::of_player(&PlayerState::default()), Status::Stopped);
        assert_eq!(Status::of_player(&player(PlayerPhase::Loading, false)), Status::Playing);
        // Ouverte en pause (une salle Watch Together qui attend) : une pause, avec sa grâce.
        assert_eq!(Status::of_player(&player(PlayerPhase::Loading, true)), Status::Paused);
        assert_eq!(Status::of_player(&player(PlayerPhase::Ready, false)), Status::Playing);
        assert_eq!(Status::of_player(&player(PlayerPhase::Ready, true)), Status::Paused);
        assert_eq!(Status::of_player(&player(PlayerPhase::Ended, false)), Status::Paused);
        assert_eq!(Status::of_player(&player(PlayerPhase::Failed, false)), Status::Stopped);
        // En attente de données : la lecture continue, l'écran reste tenu.
        let buffering = PlayerState {
            buffering: true,
            ..player(PlayerPhase::Ready, false)
        };
        assert_eq!(Status::of_player(&buffering), Status::Playing);
    }

    #[test]
    fn the_registry_keeps_what_plays_and_dates_each_pause() {
        let start = Instant::now();
        let later = |seconds: u64| start + Duration::from_secs(seconds);
        let mut sources = Sources::default();
        // Rien d'ouvert : un « arrêté » de plus ne change rien.
        assert!(!sources.set(Source::Music, Status::Stopped, start));
        assert!(sources.set(Source::Music, Status::Playing, start));
        assert!(!sources.set(Source::Music, Status::Playing, later(10)));
        assert_eq!(rule::decide(&sources.facts(later(10))), Hold::System);
        // La pause est datée de son premier dire, pas des suivants.
        assert!(sources.set(Source::Music, Status::Paused, later(20)));
        assert!(!sources.set(Source::Music, Status::Paused, later(50)));
        assert_eq!(
            sources.facts(later(80))[0].activity,
            Activity::Paused { for_ms: 60_000 }
        );
        // Reprise puis arrêt : la source sort du registre.
        assert!(sources.set(Source::Music, Status::Playing, later(90)));
        assert!(sources.set(Source::Music, Status::Stopped, later(95)));
        assert!(sources.facts(later(95)).is_empty());
        assert_eq!(rule::decide(&sources.facts(later(95))), Hold::Nothing);
    }

    #[test]
    fn a_source_with_a_picture_holds_the_display_and_music_does_not() {
        assert!(!Source::Music.has_picture());
        let start = Instant::now();
        let mut sources = Sources::default();
        sources.set(Source::Music, Status::Playing, start);
        let facts = sources.facts(start);
        assert!(!facts[0].picture);
        assert_eq!(rule::decide(&facts), Hold::System);
    }
}
