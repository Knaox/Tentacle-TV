//! LA VUE PORTÉE (`vendor/gpui-pre`, retouche n° 2) : rejouée plus loin, elle montre exactement ce qu'elle montrerait
//! reconstruite. Deux pages jumelles, l'une de vues portées, l'autre de vues ordinaires, reçoivent les mêmes gestes ;
//! leurs scènes se comparent rectangle par rectangle. La crate retouchée ne joue pas ses essais seule : ils sont ici.
mod twin;

use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};

use twin::{Twin, seen, twin};

#[derive(Clone, Copy, Debug)]
enum Gesture {
    Page(f32),
    Track(usize, f32),
    Card(usize, usize, u32),
    Row(usize),
    Refresh,
    Nothing,
}

fn act(twin: &Twin, gesture: Gesture, cx: &mut VisualTestContext) {
    let page = twin.page.clone();
    cx.update(|window, cx| {
        let row = |rank: usize, cx: &gpui::App| page.read(cx).rows[rank].clone();
        match gesture {
            Gesture::Page(dy) => page.update(cx, |page, cx| {
                let at = page.scroll.offset().y + px(dy);
                page.scroll.set_offset(point(px(0.0), at.min(px(0.0))));
                cx.notify();
            }),
            Gesture::Track(rank, dx) => row(rank, cx).update(cx, |row, cx| {
                let at = row.track.offset().x + px(dx);
                row.track.set_offset(point(at.min(px(0.0)), px(0.0)));
                cx.notify();
            }),
            Gesture::Card(rank, index, tint) => {
                let card = row(rank, cx).read(cx).cards[index].clone();
                card.update(cx, |card, cx| {
                    card.tint = tint;
                    cx.notify();
                });
            }
            Gesture::Row(rank) => row(rank, cx).update(cx, |_, cx| cx.notify()),
            Gesture::Refresh => window.refresh(),
            Gesture::Nothing => page.update(cx, |_, cx| cx.notify()),
        }
    });
    cx.run_until_parked();
}

/// Un hasard qui se rejoue.
fn dice(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn gesture(seed: &mut u64) -> Gesture {
    let (kind, rank, index) = (dice(seed) % 12, dice(seed) as usize % 14, dice(seed) as usize % 12);
    let step = (dice(seed) % 700) as f32 / 4.0 - 80.0;
    match kind {
        0..=5 => Gesture::Page(-step),
        6 | 7 => Gesture::Track(rank, -step),
        8 => Gesture::Card(rank, index, dice(seed) as u32 & 0x00ff_ffff),
        9 => Gesture::Row(rank),
        10 => Gesture::Refresh,
        _ => Gesture::Nothing,
    }
}

#[gpui::test]
fn carried_or_rebuilt_a_page_shows_the_same_thing(cx: &mut TestAppContext) {
    for room in [None, Some(130.0)] {
        let (plain, mut on_plain) = twin(false, room, cx);
        let (carried, mut on_carried) = twin(true, room, cx);
        assert_eq!(seen(&mut on_plain), seen(&mut on_carried), "à la naissance");
        let mut seed = 0x9E37_79B9_7F4A_7C15;
        for turn in 0..220 {
            let gesture = gesture(&mut seed);
            act(&plain, gesture, &mut on_plain);
            act(&carried, gesture, &mut on_carried);
            assert_eq!(seen(&mut on_plain), seen(&mut on_carried), "geste {turn} : {gesture:?}");
        }
        assert!(
            carried.renders.get() * 3 < plain.renders.get(),
            "{} constructions portées, {} ordinaires",
            carried.renders.get(),
            plain.renders.get()
        );
    }
}

/// Une vue rejouée se repeint à l'image suivante (`Gesture::Nothing`) si un autre élément est venu sous le pointeur.
#[gpui::test]
fn what_scrolls_under_a_still_pointer_lights_up(cx: &mut TestAppContext) {
    let (plain, mut on_plain) = twin(false, None, cx);
    let (carried, mut on_carried) = twin(true, None, cx);
    for cx in [&mut on_plain, &mut on_carried] {
        cx.simulate_mouse_move(point(px(210.0), px(150.0)), None, Modifiers::default());
    }
    let mut seed = 0x1234_5678_9ABC_DEF1;
    let mut lit = 0;
    for turn in 0..160 {
        let gesture = gesture(&mut seed);
        for gesture in [gesture, Gesture::Nothing] {
            act(&plain, gesture, &mut on_plain);
            act(&carried, gesture, &mut on_carried);
        }
        let shown = seen(&mut on_carried);
        assert_eq!(seen(&mut on_plain), shown, "geste {turn} : {gesture:?}");
        lit += usize::from(shown.iter().any(|quad| quad.contains("l: 1.0")));
    }
    assert!((40..160).contains(&lit), "une carte s'allume et s'éteint ({lit})");
}

#[gpui::test]
fn a_moved_card_answers_where_it_is(cx: &mut TestAppContext) {
    let (twin, mut cx) = twin(true, None, cx);
    let click = |x: f32, y: f32, cx: &mut VisualTestContext| {
        let at = point(px(x), px(y));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    };
    // Entre deux rangées : rien.
    click(20.0, 5.0, &mut cx);
    assert_eq!(twin.clicks.get(), 0);
    // Défilée de 65 : la rangée d'après est sous le pointeur, à la même place.
    act(&twin, Gesture::Page(-65.0), &mut cx);
    click(20.0, 5.0, &mut cx);
    click(20.0, 28.0, &mut cx);
    assert_eq!(twin.clicks.get(), 1);
}

#[gpui::test]
fn once_at_rest_a_moved_view_is_rebuilt_once(cx: &mut TestAppContext) {
    let (twin, mut cx) = twin(true, None, cx);
    let born = twin.renders.get();
    act(&twin, Gesture::Page(-12.0), &mut cx);
    act(&twin, Gesture::Page(-12.0), &mut cx);
    assert_eq!(twin.renders.get(), born, "portées, pas reconstruites");
    cx.executor().advance_clock(std::time::Duration::from_millis(400));
    cx.run_until_parked();
    let settled = twin.renders.get();
    assert!(settled > born, "au repos, une fois");
    cx.executor().advance_clock(std::time::Duration::from_millis(400));
    cx.run_until_parked();
    assert_eq!(twin.renders.get(), settled);
}

#[gpui::test]
fn a_view_carried_inside_another_keeps_what_it_painted(cx: &mut TestAppContext) {
    let (twin, mut cx) = twin(true, None, cx);
    // Les rangées défilent d'un bloc, leurs cartes avec elles ; puis une rangée se refait seule.
    for _ in 0..3 {
        act(&twin, Gesture::Page(-12.0), &mut cx);
    }
    let before = twin.renders.get();
    act(&twin, Gesture::Row(1), &mut cx);
    assert_eq!(twin.renders.get(), before, "ses cartes se rejouent");
    act(&twin, Gesture::Card(1, 2, 0x00aa_bbcc), &mut cx);
    assert_eq!(twin.renders.get(), before + 1, "la carte changée, et elle seule");
}
