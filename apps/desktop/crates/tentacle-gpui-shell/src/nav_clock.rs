//! La MESURE de l'instantané (D-7, D-8) : d'un appui (souris, clavier) à la page d'arrivée qui se
//! voit. Chaque navigation relève ses instants — l'appui que la racine a vu, la navigation, la
//! naissance de la page, ses données tenues pour complètes, la page quittée qui commence à
//! s'effacer (l'arrivée se VOIT), puis qui est partie.
//!
//! Lue par le canal de banc (`navTimes`) et, au niveau `debug` du journal, une ligne par
//! navigation (`[nav]`) : rien d'autre que des durées — ni adresse de serveur, ni identifiant.
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// Un appui plus ancien que la navigation de plus que cela ne l'a pas causée (lien suivi au
/// retour d'une réponse, garde de route…).
const INPUT_WINDOW: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Debug, Default)]
pub struct NavClock {
    pub input: Option<Instant>,
    pub route: Option<Instant>,
    pub born: Option<Instant>,
    pub data: Option<Instant>,
    /// Les données n'ont pas été tenues pour complètes : le plafond l'a fait.
    pub data_by_cap: bool,
    /// Images de la page en attente quand ses données ont été tenues pour complètes.
    pub images_at_data: usize,
    pub reveal: Option<Instant>,
    pub gone: Option<Instant>,
    /// La page d'arrivée est complète : ses données, ses images à l'écran.
    pub whole: Option<Instant>,
    /// L'arrivée a remplacé la page sans sortie (même section, rien à tenir).
    pub in_place: bool,
}

thread_local! {
    static LAST_INPUT: Cell<Option<Instant>> = const { Cell::new(None) };
    static CLOCK: RefCell<NavClock> = RefCell::new(NavClock::default());
    /// Le processeur du fil de l'interface au début de chaque image, de la naissance de la page au départ
    /// de celle qu'on quitte : ce que COÛTE chacune (`frameCpuMs`).
    static FRAMES: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
}

/// Un appui vient d'arriver à la racine de la fenêtre.
pub fn input() {
    LAST_INPUT.set(Some(Instant::now()));
}

/// La sonde des appuis, posée dans la racine : un écouteur de FENÊTRE, sans condition de survol —
/// la barre du haut occulte ce qui est dessous, et une capture posée sur la racine ne voyait pas un
/// appui sur un onglet.
pub fn input_probe() -> impl gpui::IntoElement {
    use gpui::{DispatchPhase, KeyDownEvent, MouseDownEvent, Styled};
    gpui::canvas(
        |_, _, _| {},
        |_, _, window, _| {
            window.on_mouse_event(|event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                tentacle_gpui_kit::paint::ambient::touched(event.position);
                if crate::double_press::spent(event) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else {
                    input();
                }
            });
            window.on_key_event(|_: &KeyDownEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    input();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// La page d'arrivée naît (la navigation datée par le routeur).
pub fn born(route_at: Option<Instant>, in_place: bool) {
    let now = Instant::now();
    let from = route_at.unwrap_or(now);
    let input = LAST_INPUT.get().filter(|at| *at <= from && from - *at <= INPUT_WINDOW);
    FRAMES.set(vec![crate::skin_trace::thread_ms()]);
    CLOCK.set(NavClock {
        input,
        route: route_at,
        born: Some(now),
        in_place,
        reveal: in_place.then_some(now),
        gone: in_place.then_some(now),
        whole: in_place.then_some(now),
        ..NavClock::default()
    });
    if in_place {
        journal();
    }
}

/// Une image de la racine commence (la navigation suivie).
pub fn frame() {
    FRAMES.with_borrow_mut(|frames| {
        if !frames.is_empty() && frames.len() < 64 {
            frames.push(crate::skin_trace::thread_ms());
        }
    });
}

/// Ce qu'a coûté chaque image depuis la naissance de la page, en millisecondes de processeur.
fn frame_costs() -> Vec<f64> {
    let cost = |pair: &[f64]| ((pair[1] - pair[0]) * 10.0).round() / 10.0;
    FRAMES.with_borrow(|frames| frames.windows(2).map(cost).collect())
}

/// La page d'arrivée est complète.
pub fn whole() {
    CLOCK.with_borrow_mut(|clock| {
        clock.whole.get_or_insert_with(Instant::now);
    });
}

/// Les données de l'arrivée sont tenues pour complètes.
pub fn data(by_cap: bool, images_pending: usize) {
    CLOCK.with_borrow_mut(|clock| {
        if clock.data.is_none() {
            clock.data = Some(Instant::now());
            clock.data_by_cap = by_cap;
            clock.images_at_data = images_pending;
        }
    });
}

/// La page quittée a commencé de s'effacer : l'arrivée se voit.
pub fn reveal() {
    CLOCK.with_borrow_mut(|clock| {
        clock.reveal.get_or_insert_with(Instant::now);
    });
}

/// La page quittée est partie.
pub fn gone() {
    CLOCK.with_borrow_mut(|clock| {
        clock.gone.get_or_insert_with(Instant::now);
    });
    journal();
}

pub fn snapshot() -> NavClock {
    CLOCK.with_borrow(|clock| *clock)
}

fn ms(from: Option<Instant>, to: Option<Instant>) -> Option<f64> {
    let (from, to) = (from?, to?);
    Some((to.saturating_duration_since(from).as_secs_f64() * 10_000.0).round() / 10.0)
}

/// Les durées de la dernière navigation, en millisecondes depuis l'appui (sinon la navigation) ;
/// `marks` : ce que la page a dit d'elle (`page::mark_arrival` : contenu propre, image principale).
pub fn report(clock: &NavClock, marks: (Option<Instant>, Option<Instant>)) -> Value {
    let origin = clock.input.or(clock.route);
    json!({
        "content": ms(origin, marks.0),
        "mainImage": ms(origin, marks.1),
        "fromInput": clock.input.is_some(),
        "inPlace": clock.in_place,
        "route": ms(origin, clock.route),
        "born": ms(origin, clock.born),
        "data": ms(origin, clock.data),
        "dataByCap": clock.data_by_cap,
        "imagesAtData": clock.images_at_data,
        "reveal": ms(origin, clock.reveal),
        "gone": ms(origin, clock.gone),
        "whole": ms(origin, clock.whole),
        "frameCpuMs": frame_costs(),
    })
}

fn journal() {
    let clock = snapshot();
    let origin = clock.input.or(clock.route);
    let show = |at| ms(origin, at).map_or_else(|| "—".to_owned(), |value| format!("{value} ms"));
    log::debug!(
        target: "nav",
        "{} → page {} · données {}{} · se voit {} · fin {} · complète {}",
        if clock.input.is_some() { "appui" } else { "navigation" },
        show(clock.born),
        show(clock.data),
        if clock.data_by_cap { " (plafond)" } else { "" },
        show(clock.reveal),
        show(clock.gone),
        show(clock.whole),
    );
}
