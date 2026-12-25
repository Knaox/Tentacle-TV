//! UNE SURFACE REFERMÉE S'ÉTEINT (`vendor/gpui-pre`, retouche n° 8) : elle reste à l'écran, de plus en plus pâle, puis
//! n'y est plus ; rouverte en route, elle est là d'un coup. La crate retouchée ne joue pas ses essais seule.
use std::time::Duration;

use gpui::{
    AnyElement, Context, IntoElement, Render, SceneMove, Styled, TestAppContext, VisualTestContext, Window, div,
    prelude::*, px, red,
};

use super::{GlassRole, GlassSpec, surface};
use crate::motion::mover::mover;

struct Page {
    open: bool,
    role: GlassRole,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().children(self.open.then(|| {
            surface("panel", GlassSpec::new(self.role))
                .size(px(40.0))
                .border_1()
                .border_color(red())
        }))
    }
}

/// L'opacité du panneau à cette image ; `None` : il n'y est pas.
fn seen(cx: &mut VisualTestContext) -> Option<f32> {
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.painted_quads().first().map(|quad| quad.border_color.a)
    })
}

/// L'heure de l'extinction est tenue par l'essai, et n'avance qu'ici.
fn wait(ms: u64, cx: &mut VisualTestContext) {
    cx.update(|window, _| window.advance_parting_clock(Duration::from_millis(ms)));
}

fn page(role: GlassRole, cx: &mut TestAppContext) -> (gpui::Entity<Page>, &mut VisualTestContext) {
    crate::device::set_reduced_motion(false);
    let (page, cx) = cx.add_window_view(move |_, _| Page { open: true, role });
    wait(0, cx);
    (page, cx)
}

#[gpui::test]
fn a_closed_panel_fades_away_and_a_reopened_one_is_there_at_once(cx: &mut TestAppContext) {
    let (page, cx) = page(GlassRole::Surface, cx);
    let turn = |open: bool, cx: &mut VisualTestContext| {
        page.update(cx, |page, cx| {
            page.open = open;
            cx.notify();
        })
    };
    assert_eq!(seen(cx), Some(1.0));
    turn(false, cx);
    assert_eq!(seen(cx), Some(1.0), "elle part, elle ne disparaît pas");
    wait(60, cx);
    let later = seen(cx).expect("à mi-chemin");
    assert!((later - 0.5).abs() < 0.01, "{later}");
    turn(true, cx);
    assert_eq!(seen(cx), Some(1.0));
    turn(false, cx);
    assert!(seen(cx).is_some());
    wait(120, cx);
    assert_eq!(seen(cx), None);
}

#[gpui::test]
fn a_bar_leaves_with_its_page(cx: &mut TestAppContext) {
    let (page, cx) = page(GlassRole::Bar, cx);
    assert_eq!(seen(cx), Some(1.0));
    page.update(cx, |page, cx| {
        page.open = false;
        cx.notify();
    });
    assert_eq!(seen(cx), None);
}

/// Ce qu'un mobile porte : une surface, ou une carte ordinaire.
struct Carried {
    open: bool,
    key: u64,
    glass: bool,
}

impl Render for Carried {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let child: AnyElement = if self.glass {
            surface("palette", GlassSpec::surface())
                .size(px(40.0))
                .border_1()
                .border_color(red())
                .into_any_element()
        } else {
            div().size(px(40.0)).border_1().border_color(red()).into_any_element()
        };
        div().size_full().children(self.open.then(|| mover(self.key, child)))
    }
}

/// Ce qu'on en voit au départ, puis une fois retiré.
fn before_and_after(key: u64, glass: bool, opacity: f32, cx: &mut TestAppContext) -> (Option<f32>, Option<f32>) {
    crate::device::set_reduced_motion(false);
    let (page, cx) = cx.add_window_view(move |_, _| Carried { open: true, key, glass });
    wait(0, cx);
    cx.update(|window, _| {
        window.set_scene_move(
            key,
            Some(SceneMove {
                opacity,
                ..SceneMove::default()
            }),
        )
    });
    let before = seen(cx);
    page.update(cx, |page, cx| {
        page.open = false;
        cx.notify();
    });
    (before, seen(cx))
}

/// La palette s'éteint par son propre mobile, puis quitte la page : elle ne reparaît pas d'un éclair.
#[gpui::test]
fn what_a_mover_has_already_faded_never_flashes_back(cx: &mut TestAppContext) {
    assert_eq!(before_and_after(7, true, 0.0, cx), (None, None));
    assert_eq!(before_and_after(7, true, 1.0, cx), (Some(1.0), Some(1.0)));
}

/// Un mobile n'est pas une surface, quelle que soit sa clé (un hachage : tous ses bits servent).
#[gpui::test]
fn a_plain_mover_leaves_at_once(cx: &mut TestAppContext) {
    for key in [5, 1 << 63 | 5, u64::MAX] {
        assert_eq!(before_and_after(key, false, 1.0, cx), (Some(1.0), None));
    }
}
