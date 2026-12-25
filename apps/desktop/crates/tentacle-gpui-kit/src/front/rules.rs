//! LES RÈGLES, pures : ce qu'un pointeur dit de l'intention de sa main, et ce que vaut une app qui revient devant.
//! Les mêmes sur les trois systèmes : elles ne lisent que des places et des instants.
use std::collections::VecDeque;
use std::time::Duration;

/// La vitesse se lit sur les derniers mouvements, dans cette fenêtre de temps.
const RECENT: Duration = Duration::from_millis(70);
/// Au-delà (points par seconde), la main ne vise pas : elle traverse. Une main qui vise une affiche y arrive en
/// ralentissant ; celle qui file vers le Dock ou la barre des tâches garde sa vitesse jusqu'à son dernier mouvement.
const CROSSING: f32 = 900.0;
/// Vers un bord proche, il en faut moins : à cette allure, elle l'atteint dans `EDGE_IN`.
const LEAVING: f32 = 220.0;
const EDGE_IN: f32 = 0.3;
/// Posé contre un bord : il appelle ce qui s'y cache (le Dock, la barre des tâches, un coin actif).
const EDGE: f32 = 2.0;
/// Sans nouvelle de la main depuis ce temps, elle s'est arrêtée (une souris qui bouge parle au moins toutes les 16 ms).
const STOPPED: Duration = Duration::from_millis(160);
/// Un vrai mouvement, pas un tremblement ni le premier avis d'une fenêtre qui revient.
const REAL_MOVE: f32 = 3.0;

/// Une place du pointeur dans la fenêtre, en points.
pub type Spot = (f32, f32);

/// La COURSE du pointeur : ses dernières places.
#[derive(Clone, Debug, Default)]
pub struct Course {
    seen: VecDeque<(Duration, Spot)>,
}

impl Course {
    /// Le pointeur est ici, à cet instant (compté d'une origine quelconque).
    pub fn moved(&mut self, at: Spot, now: Duration) {
        while self
            .seen
            .front()
            .is_some_and(|(then, _)| now.saturating_sub(*then) > RECENT)
        {
            self.seen.pop_front();
        }
        self.seen.push_back((now, at));
    }

    pub fn forget(&mut self) {
        self.seen.clear();
    }

    /// Sa vitesse à son DERNIER mouvement, en points par seconde. Une seule place connue : il est posé.
    fn speed(&self) -> Spot {
        let (Some((from, a)), Some((to, b))) = (self.seen.front(), self.seen.back()) else {
            return (0.0, 0.0);
        };
        let seconds = to.saturating_sub(*from).as_secs_f32();
        // Deux avis du même instant ne disent pas une vitesse.
        if seconds < 0.004 {
            return (0.0, 0.0);
        }
        ((b.0 - a.0) / seconds, (b.1 - a.1) / seconds)
    }

    /// Ce qu'il reste à attendre pour savoir qu'il s'est arrêté.
    pub fn until_stopped(&self, now: Duration) -> Duration {
        self.seen.back().map_or(Duration::ZERO, |(then, _)| {
            STOPPED.saturating_sub(now.saturating_sub(*then))
        })
    }

    /// Arrêté net, s'est-il posé DANS la fenêtre ? `ours` : le système l'y voit toujours. Une souris de jeu va vite et
    /// s'arrête d'un coup : son dernier mouvement est encore rapide, et elle vise pourtant ce qu'elle a sous elle. Contre
    /// un bord, elle appelle toujours ce qui s'y cache.
    pub fn stopped_here(&self, view: Spot, ours: bool) -> bool {
        ours && self.seen.back().is_some_and(|(_, at)| !on_the_edge(*at, view))
    }

    /// Ne fait-il que passer dans une fenêtre de cette taille ? Vrai jusqu'à son prochain mouvement lent, ou jusqu'à ce
    /// qu'on le sache arrêté là (`stopped_here`) : un pointeur parti sans ralentir peut être sorti de ce qu'on voit.
    pub fn passes(&self, view: Spot) -> bool {
        let Some((_, at)) = self.seen.back().copied() else {
            return false;
        };
        if on_the_edge(at, view) {
            return true;
        }
        let speed = self.speed();
        let pace = speed.0.hypot(speed.1);
        if pace >= CROSSING {
            return true;
        }
        let reaches = |at: f32, speed: f32, size: f32| {
            let left = if speed > 0.0 { size - at } else { at };
            speed.abs() >= LEAVING && left / speed.abs() <= EDGE_IN
        };
        reaches(at.0, speed.0, view.0) || reaches(at.1, speed.1, view.1)
    }
}

fn on_the_edge(at: Spot, view: Spot) -> bool {
    let touches = |at: f32, size: f32| at <= EDGE || at >= size - EDGE;
    touches(at.0, view.0) || touches(at.1, view.1)
}

/// L'app devant, derrière, ou revenue devant sans que la main ait encore bougé.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Presence {
    #[default]
    Here,
    /// Une autre app est devant.
    Behind,
    /// Revenue : rien ne repart avant un vrai mouvement, compté depuis la première place vue.
    Back(Option<Spot>),
}

impl Presence {
    /// La fenêtre est devenue active, ou ne l'est plus.
    pub fn activated(self, active: bool) -> Self {
        match (self, active) {
            (_, false) => Self::Behind,
            (Self::Behind, true) => Self::Back(None),
            (known, true) => known,
        }
    }

    /// Le pointeur a bougé dans la fenêtre. Derrière, un mouvement ne dit rien : macOS les envoie aussi à une
    /// fenêtre que l'on voit à côté d'une autre app.
    pub fn moved(self, at: Spot) -> Self {
        match self {
            Self::Back(None) => Self::Back(Some(at)),
            Self::Back(Some(first)) if (at.0 - first.0).hypot(at.1 - first.1) > REAL_MOVE => Self::Here,
            known => known,
        }
    }

    pub fn here(self) -> bool {
        self == Self::Here
    }
}
