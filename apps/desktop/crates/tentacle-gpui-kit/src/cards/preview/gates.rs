//! Les PORTES GLOBALES de l'aperçu — `previewQuiet.ts` et `previewScrolling.ts` de la référence,
//! communes à toutes les cartes de la fenêtre.
//!
//! - Le SILENCE : une mini-carte fermée sous un pointeur immobile (Échap, clic ailleurs, fenêtre
//!   quittée ou redimensionnée, fin ou échec sous un pointeur resté) ferme la porte — la carte
//!   voisine qu'elle recouvrait ne lance pas SON aperçu sans un VRAI mouvement (plus de
//!   `QUIET_SLOP` points) ou une touche autre qu'Échap. Un coup de molette la ferme aussi ; tenu
//!   immobile `WHEEL_STILL` après le dernier, le pointeur a choisi la carte dessous : elle se rouvre.
//! - Le DÉFILEMENT : pendant la molette et `SCROLL_SETTLE` après, aucune intention ne démarre et
//!   celle qui courait s'annule (délai, demande, vidéo préchargée) ; seule une mini-carte déjà
//!   ouverte reste.
//!
//! - La PRÉSENCE (`crate::front`) : Tentacle n'est plus devant, tout s'arrête net ; la main ne fait que
//!   traverser, rien ne commence.
//!
//! Ce n'est qu'un ÉTAT : les cartes l'observent (`cx.observe`) et en tirent ce que voit le moteur
//! (`engaged`, `pointer.rs`).
use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Context, Entity, EntityId, Global, Pixels, Point, Subscription, Task};

/// Un « vrai » mouvement : plus loin que ceci de la place où la porte s'est fermée.
const QUIET_SLOP: f32 = 3.0;
/// Le pointeur tenu immobile ce temps après le dernier coup de molette : la porte se rouvre.
const WHEEL_STILL: Duration = Duration::from_millis(1_200);
/// Une fermeture si proche d'un coup de molette vient de lui (la mini-carte quittée en défilant).
const WHEEL_CAUSED: Duration = Duration::from_millis(300);
/// Le défilement est fini ce temps après son dernier évènement.
const SCROLL_SETTLE: Duration = Duration::from_millis(180);

/// La main tremble sans bouger ; arrêtée depuis ce temps, elle a choisi.
const HAND_SLOP: f32 = 4.0;
const AT_REST: Duration = Duration::from_millis(140);

fn distance(a: Point<Pixels>, b: Point<Pixels>) -> f32 {
    f32::from(b.x - a.x).hypot(f32::from(b.y - a.y))
}

pub struct PreviewGates {
    quiet: bool,
    /// Où était le pointeur quand la porte s'est fermée (`None` : le premier mouvement compte).
    anchor: Option<Point<Pixels>>,
    /// La dernière place connue du pointeur (vue d'une carte ou de sa mini-carte).
    last: Option<Point<Pixels>>,
    wheel_at: Option<Instant>,
    reopen: Option<Task<()>>,
    scrolling: bool,
    scroll_last: Option<Instant>,
    settle: Option<Task<()>>,
    /// Les cartes dont le moteur est sollicité : une mini-carte qui s'efface parce qu'une AUTRE
    /// prend la place ne ferme pas la porte.
    wanting: HashSet<EntityId>,
    /// Quand la dernière a cessé de l'être.
    released: Option<Instant>,
    /// La main a bougé depuis le dernier défilement ; et depuis quand elle se tient au même endroit.
    hand_moved: bool,
    rest: Option<(Point<Pixels>, Instant)>,
    /// Tentacle est devant et la main y est ; elle ne fait que passer (`crate::front`).
    present: bool,
    passing: bool,
    _front: Option<Subscription>,
    _keys: Option<Subscription>,
}

struct GatesGlobal(Entity<PreviewGates>);
impl Global for GatesGlobal {}

/// Les portes de l'application (créées au premier usage).
pub fn gates(cx: &mut App) -> Entity<PreviewGates> {
    if let Some(global) = cx.try_global::<GatesGlobal>() {
        return global.0.clone();
    }
    let entity = cx.new(|_| PreviewGates {
        quiet: false,
        anchor: None,
        last: None,
        wheel_at: None,
        reopen: None,
        scrolling: false,
        scroll_last: None,
        settle: None,
        wanting: HashSet::new(),
        released: None,
        hand_moved: true,
        rest: None,
        present: true,
        passing: false,
        _front: None,
        _keys: None,
    });
    // Une touche autre qu'Échap est un geste (au clavier, la carte suivante peut montrer son aperçu).
    let weak = entity.downgrade();
    let keys = App::intercept_keystrokes(cx, move |event, _, cx| {
        if event.keystroke.key != "escape" {
            let _ = weak.update(cx, |gates, cx| gates.open(cx));
        }
    });
    let front = crate::front::front(cx);
    entity.update(cx, |gates, cx| {
        gates._keys = Some(keys);
        (gates.present, gates.passing) = (front.read(cx).present(), front.read(cx).passing());
        gates._front = Some(cx.observe(&front, |gates, front, cx| {
            let now = (front.read(cx).present(), front.read(cx).passing());
            if now != (gates.present, gates.passing) {
                (gates.present, gates.passing) = now;
                cx.notify();
            }
        }));
    });
    cx.set_global(GatesGlobal(entity.clone()));
    entity
}

impl PreviewGates {
    pub fn is_quiet(&self) -> bool {
        self.quiet
    }

    pub fn is_scrolling(&self) -> bool {
        self.scrolling
    }

    /// Rien ne COMMENCE : la page défile, ou la main ne fait que passer.
    pub fn is_moving(&self) -> bool {
        self.scrolling || self.passing
    }

    /// La main a bougé depuis le dernier défilement : ce qu'elle a sous elle, elle l'a visé.
    pub fn hand_moved(&self) -> bool {
        self.hand_moved
    }

    /// Ce qu'il reste à attendre pour que la main soit vraiment arrêtée.
    pub fn until_rest(&self) -> Duration {
        self.rest
            .map_or(Duration::ZERO, |(_, since)| AT_REST.saturating_sub(since.elapsed()))
    }

    /// Tout mouvement de la souris dans la fenêtre (`crate::front::pointer_watch`).
    pub fn hand(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.rest.is_some_and(|(from, _)| distance(from, at) <= HAND_SLOP) {
            return;
        }
        self.rest = Some((at, Instant::now()));
        if !self.hand_moved && !self.scrolling {
            self.hand_moved = true;
            cx.notify();
        }
    }

    /// Tentacle est devant, et la main y a bougé depuis son retour : sinon tout s'arrête.
    pub fn is_present(&self) -> bool {
        self.present
    }

    /// La dernière place connue du pointeur.
    pub fn pointer(&self) -> Option<Point<Pixels>> {
        self.last
    }

    /// Une AUTRE carte que `card` sollicite-t-elle le moteur ?
    pub fn other_wanting(&self, card: EntityId) -> bool {
        self.wanting.iter().any(|other| *other != card)
    }

    /// Une carte sollicite-t-elle le moteur, ou l'a-t-elle fait depuis `start` ? Un défilement la relâche
    /// un instant sous le pointeur : qui attend le calme ne doit pas tomber dans ce trou.
    pub fn wanted_since(&self, start: Instant) -> bool {
        !self.wanting.is_empty() || self.released.is_some_and(|at| at >= start)
    }

    pub fn set_wanting(&mut self, card: EntityId, wants: bool) {
        if wants {
            self.wanting.insert(card);
        } else if self.wanting.remove(&card) {
            self.released = Some(Instant::now());
        }
    }

    fn open(&mut self, cx: &mut Context<Self>) {
        self.reopen = None;
        if self.quiet {
            self.quiet = false;
            cx.notify();
        }
    }

    /// Ferme la porte, à la dernière place connue du pointeur (inconnue : le premier mouvement compte).
    pub fn quiet(&mut self, cx: &mut Context<Self>) {
        // La mini-carte que le défilement vient de refermer ne change rien : la molette décide.
        if self.wheel_at.is_none_or(|wheel| wheel.elapsed() > WHEEL_CAUSED) {
            self.reopen = None;
        }
        self.anchor = self.last;
        if !self.quiet {
            self.quiet = true;
            cx.notify();
        }
    }

    /// Le pointeur a bougé (sur une carte ou sa mini-carte).
    pub fn pointer_moved(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.last = Some(at);
        let far = self.anchor.is_none_or(|anchor| distance(anchor, at) > QUIET_SLOP);
        if self.quiet && far {
            self.open(cx);
        }
    }

    /// Un coup de molette : la porte se ferme (et se rouvre au pointeur tenu immobile), la page défile.
    pub fn wheel(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        // Une seule fois par évènement (la carte sous le pointeur et celle que recouvre sa mini-carte).
        if self
            .wheel_at
            .is_some_and(|wheel| wheel.elapsed() < Duration::from_millis(2))
        {
            return;
        }
        let now = Instant::now();
        self.wheel_at = Some(now);
        self.last = Some(at);
        self.hand_moved = false;
        self.rest = Some((at, now));
        self.reopen = None;
        self.quiet(cx);
        self.reopen = Some(cx.spawn(async move |gates, cx| {
            cx.background_executor().timer(WHEEL_STILL).await;
            let _ = gates.update(cx, |gates, cx| {
                gates.reopen = None;
                gates.open(cx);
            });
        }));
        self.scroll_last = Some(now);
        if !self.scrolling {
            self.scrolling = true;
            cx.notify();
        }
        if self.settle.is_none() {
            self.settle = Some(cx.spawn(async move |gates, cx| {
                loop {
                    let left = gates
                        .update(cx, |gates, _| {
                            gates
                                .scroll_last
                                .map_or(Duration::ZERO, |last| SCROLL_SETTLE.saturating_sub(last.elapsed()))
                        })
                        .unwrap_or(Duration::ZERO);
                    if left.is_zero() {
                        break;
                    }
                    cx.background_executor().timer(left).await;
                }
                let _ = gates.update(cx, |gates, cx| {
                    gates.settle = None;
                    gates.scrolling = false;
                    cx.notify();
                });
            }));
        }
    }
}

/// Ce que voit le MOTEUR de l'aperçu d'une carte — `engineEngaged` de la référence : rien sans
/// survol voulu ; une mini-carte déjà ouverte reste ; pendant un défilement, rien ne démarre ;
/// sinon un aperçu déjà demandé continue, et un nouveau n'attend que la fin du silence.
pub fn engaged(wanted: bool, open: bool, already: bool, quiet: bool, scrolling: bool) -> bool {
    if !wanted {
        return false;
    }
    if open {
        return true;
    }
    if scrolling {
        return false;
    }
    already || !quiet
}

#[cfg(test)]
mod tests {
    use super::engaged;

    #[test]
    fn the_engine_sees_what_the_reference_engine_sees() {
        // Pas voulu (pointeur sur le plateau, hors de l'image, porte de la carte fermée) : rien.
        assert!(!engaged(false, true, true, false, false));
        // Ouverte : elle reste, même pendant un défilement ou un silence.
        assert!(engaged(true, true, false, true, true));
        // Un défilement annule ce qui n'est pas encore ouvert.
        assert!(!engaged(true, false, true, false, true));
        // Le silence n'interrompt pas un aperçu déjà demandé, il empêche d'en commencer un.
        assert!(engaged(true, false, true, true, false));
        assert!(!engaged(true, false, false, true, false));
        assert!(engaged(true, false, false, false, false));
    }
}
