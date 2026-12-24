use super::*;
use gpui::px;

const WINDOW: Frame = Frame::new(0.0, 0.0, 1440.0, 900.0);
const SCENE: Frame = Frame::new(0.0, 0.0, 1440.0, 810.0);
const CARD: Frame = Frame::new(420.0, 560.0, 176.0, 264.0);

fn place(role: Role) -> Frame {
    match role {
        Role::Cards => CARD,
        Role::Title => SCENE,
        Role::Film => WINDOW,
    }
}

fn voyage(from: Role, to: Role) -> Voyage {
    let (leaving, arriving) = (Layer::new(from, place(from), 1.0), Layer::new(to, place(to), 0.0));
    Voyage::new(leaving, arriving, None, px(12.0)).along("/a", "/b")
}

impl Voyage {
    fn step(&mut self, dt: f32) {
        self.glide(dt);
        self.fade(dt);
    }
}

fn run(voyage: &mut Voyage, seconds: f32) {
    for _ in 0..(seconds * 120.0).round() as usize {
        voyage.step(1.0 / 120.0);
    }
}

const LEGS: [(Role, Role); 6] = [
    (Role::Cards, Role::Title),
    (Role::Title, Role::Cards),
    (Role::Cards, Role::Film),
    (Role::Title, Role::Film),
    (Role::Film, Role::Cards),
    (Role::Film, Role::Title),
];

#[test]
fn every_leg_ends_on_its_page_alone() {
    for (from, to) in LEGS {
        let mut voyage = voyage(from, to);
        voyage.arrives();
        run(&mut voyage, 0.9);
        assert!(voyage.settled() && voyage.frame.rests(), "{from:?} → {to:?}");
    }
}

#[test]
fn the_frame_leaves_at_once_even_when_the_page_is_not_ready() {
    let mut voyage = voyage(Role::Cards, Role::Title);
    run(&mut voyage, 0.1);
    assert!(voyage.frame.now().w > 500.0, "elle grandit déjà");
    assert!(
        voyage.hero.gone() && voyage.leaving.fade.full(),
        "rien ne s'efface tant que rien n'arrive"
    );
    voyage.arrives();
    run(&mut voyage, 0.5);
    assert!(voyage.settled());
}

#[test]
fn something_whole_always_covers_what_moves() {
    for (from, to) in LEGS {
        let mut voyage = voyage(from, to);
        voyage.arrives();
        for _ in 0..90 {
            voyage.step(1.0 / 120.0);
            let whole = [voyage.hero, voyage.leaving.fade, voyage.arriving.fade];
            assert!(
                whole.iter().any(Fader::full),
                "{from:?} → {to:?} à {}",
                voyage.along.value
            );
        }
    }
}

#[test]
fn going_back_in_flight_turns_everything_around_without_a_jump() {
    let mut out = voyage(Role::Cards, Role::Title);
    out.arrives();
    run(&mut out, 0.12);
    let (frame, hero, cards) = (out.frame.now(), out.hero.value(), out.leaving.fade.value());
    assert!(out.turns("/b", "/a") && !out.turns("/a", "/b"));
    let mut back = out.turned();
    assert_eq!((back.leaving.role, back.arriving.role), (Role::Title, Role::Cards));
    assert_eq!(
        (back.frame.now(), back.hero.value(), back.arriving.fade.value()),
        (frame, hero, cards)
    );
    back.arrives();
    run(&mut back, 0.9);
    assert!(back.settled() && back.frame.rests());
}
