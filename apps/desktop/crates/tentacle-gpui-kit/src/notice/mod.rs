//! LES AVIS : tout ce qui surgit sans qu'on l'ait demandé — une panne, une mise à jour, un message, une
//! confirmation. UNE famille, un seul hôte : chaque source DIT ses avis (`source`), l'hôte décide de la place, de
//! l'ordre et des doublons. Une source garde ses règles à elle : quand son avis paraît, sa durée, ce que font ses
//! boutons.
//!
//! ```ignore
//! notice::source(cx, |stage, window, cx| vec![Notice::new("ma-panne", Weight::Info, Icon::HardDrives)
//!     .title(t!("…")).line(t!("…")).countdown(reste, qui_court).close(|_, cx| …)]);
//! notice::changed(cx);        // la source a quelque chose de neuf à dire
//! ```
//! LES RÈGLES (`pile.rs`, pures) : trois à la fois au plus, le plus grave d'abord, puis le plus récent ; deux avis de
//! même clé, ou qui disent la même chose, n'en font qu'un.
//!
//! LA PLACE (`host.rs`) : hors du film, en haut à DROITE de la page, dans la bande que chaque page laisse libre
//! au-dessus de son titre ; dans une page seule dans la fenêtre, en haut au milieu. Pendant un film, le même coin, sur
//! une rangée basse : l'en-tête du lecteur y est vide, un visage y est rare. Les visages du groupe ou la discussion
//! tiennent ce coin (`film_corner_taken`) : il passe dessous, ou à côté. Un avis ne prend JAMAIS le focus.
mod card;
mod clock;
mod host;
mod live;
mod parts;
mod pile;
mod ring;
mod strip;

use std::rc::Rc;

use gpui::{AnyElement, App, SharedString, Window};

use crate::Icon;

pub use clock::{Clock, TICK};
pub use host::{changed, film_corner_taken, source};
pub use parts::quiet_link;
pub use strip::strip;

/// La gravité, de la plus légère à la plus lourde : l'ordre de la pile et la couleur du signe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weight {
    /// Une confirmation (« Enregistré ») : une ligne, sans signe.
    Brief,
    /// C'est fait, et c'était attendu.
    Done,
    Info,
    /// Un geste qui a échoué.
    Failed,
    /// À savoir avant de continuer.
    Warning,
    /// Quelque chose ne marche plus.
    Blocking,
}

/// Où l'on regarde : une page, ou un film.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Page,
    Film,
}

pub(crate) type Click = Rc<dyn Fn(&mut Window, &mut App)>;
type Hover = Rc<dyn Fn(bool, &mut App)>;
type Body = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Un avis, décrit. Il se dit à chaque rendu : rien n'y est gardé.
#[derive(Clone)]
pub struct Notice {
    pub(crate) key: SharedString,
    pub(crate) weight: Weight,
    pub(crate) glyph: Icon,
    pub(crate) busy: bool,
    pub(crate) title: SharedString,
    pub(crate) lines: Vec<SharedString>,
    pub(crate) primary: Option<(SharedString, Click)>,
    pub(crate) secondary: Option<(SharedString, Click)>,
    pub(crate) link: Option<(SharedString, Click)>,
    pub(crate) close: Option<Click>,
    pub(crate) hover: Option<Hover>,
    pub(crate) countdown: Option<Countdown>,
    pub(crate) poster: Option<Body>,
}

/// Le temps qui reste : une part (1 → 0), et s'il court (faux : suspendu, on le survole).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Countdown {
    pub remaining: f32,
    pub running: bool,
}

impl Notice {
    /// `key` : le même avis garde sa clé d'un rendu à l'autre.
    pub fn new(key: impl Into<SharedString>, weight: Weight, glyph: Icon) -> Self {
        Self {
            key: key.into(),
            weight,
            glyph,
            busy: false,
            title: SharedString::default(),
            lines: Vec::new(),
            primary: None,
            secondary: None,
            link: None,
            close: None,
            hover: None,
            countdown: None,
            poster: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn line(mut self, line: impl Into<SharedString>) -> Self {
        self.lines.push(line.into());
        self
    }

    /// Ça travaille : un anneau tourne à la place du signe.
    pub fn busy(mut self) -> Self {
        self.busy = true;
        self
    }

    pub fn primary(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.primary = Some((label.into(), Rc::new(on_click)));
        self
    }

    pub fn secondary(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.secondary = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// Un geste discret, sous les autres (« Ne plus afficher »).
    pub fn link(mut self, label: impl Into<SharedString>, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.link = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// La croix.
    pub fn close(mut self, on_close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Rc::new(on_close));
        self
    }

    /// On le survole, ou plus : à la source de suspendre son temps.
    pub fn hover(mut self, on_hover: impl Fn(bool, &mut App) + 'static) -> Self {
        self.hover = Some(Rc::new(on_hover));
        self
    }

    /// Il part seul : ce qui reste de son temps (1 → 0). Se VOIT (l'anneau autour du signe), ne se lit pas.
    pub fn countdown(mut self, remaining: f32, running: bool) -> Self {
        self.countdown = Some(Countdown {
            remaining: remaining.clamp(0.0, 1.0),
            running,
        });
        self
    }

    /// Une AFFICHE à la place du dessin commun (la mise à jour) : l'hôte garde la plaque, la place et la croix.
    pub fn poster(mut self, body: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.poster = Some(Rc::new(body));
        self
    }

    /// Dit la même chose qu'un autre ?
    fn same_words(&self, other: &Self) -> bool {
        self.poster.is_none() && other.poster.is_none() && self.title == other.title && self.lines == other.lines
    }
}

pub(crate) fn install(cx: &mut App) {
    host::install(cx);
}
