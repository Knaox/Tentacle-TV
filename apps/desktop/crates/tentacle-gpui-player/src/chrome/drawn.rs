//! CE QUI SE VOIT d'un pas du lecteur. mpv dit sa position six à sept fois par seconde, et ce qu'il a chargé
//! d'avance : seule la barre les montre. Commandes effacées, rien ne doit se redessiner tant que le reste de
//! l'état ne bouge pas — un film entier se regarde sans une image de l'interface.

use crate::contract::PlayerState;

/// Le dernier état dessiné, sans son horloge.
#[derive(Default)]
pub struct Drawn(Option<PlayerState>);

impl Drawn {
    /// Ce pas change-t-il l'image ? `dressed` : les commandes sont à l'écran (même en train de partir).
    /// L'attente, elle, se redessine toujours : la première image n'est pas encore là.
    pub fn changed_by(&mut self, state: &PlayerState, dressed: bool) -> bool {
        let still = PlayerState {
            position_seconds: None,
            buffered: Vec::new(),
            ..state.clone()
        };
        let moved = self.0.as_ref() != Some(&still);
        self.0 = Some(still);
        moved || dressed || !state.started
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::TimeRange;

    fn playing(position: f64) -> PlayerState {
        PlayerState {
            started: true,
            paused: false,
            position_seconds: Some(position),
            buffered: vec![TimeRange {
                start: position,
                end: position + 60.0,
            }],
            ..PlayerState::default()
        }
    }

    #[test]
    fn a_film_that_only_advances_draws_nothing_once_undressed() {
        let mut drawn = Drawn::default();
        assert!(drawn.changed_by(&playing(10.0), false), "le premier pas");
        assert!(!drawn.changed_by(&playing(10.15), false));
        assert!(!drawn.changed_by(&playing(10.3), false));
        // Les commandes à l'écran : le temps et la barre avancent.
        assert!(drawn.changed_by(&playing(10.45), true));
    }

    #[test]
    fn everything_else_is_still_drawn() {
        let mut drawn = Drawn::default();
        drawn.changed_by(&playing(10.0), false);
        let paused = PlayerState {
            paused: true,
            ..playing(10.0)
        };
        assert!(drawn.changed_by(&paused, false));
        let waiting = PlayerState {
            buffering: true,
            ..playing(10.0)
        };
        assert!(drawn.changed_by(&waiting, false));
        let opening = PlayerState {
            started: false,
            ..playing(0.0)
        };
        assert!(drawn.changed_by(&opening, false));
        assert!(drawn.changed_by(&opening, false), "l'attente se redessine toujours");
    }
}
