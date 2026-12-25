//! LES IMAGES DE CE QUI S'ÉTEINT (`vendor/gpui-pre`, retouche n° 8) : l'affiche d'une feuille refermée, rendue aussitôt à
//! la carte graphique, garde sa case tant que la feuille se voit — sinon la case irait à une autre image, et la feuille
//! pâlirait sur l'affiche d'un autre titre.
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    Context, Corners, Entity, IntoElement, Render, RenderImage, Styled, TestAppContext, VisualTestContext, Window,
    canvas, div, prelude::*, px,
};

use super::{GlassSpec, surface};
use crate::images::render_image_from_bgra;

struct Page {
    /// La feuille est ouverte.
    sheet: bool,
    /// Son affiche y est.
    art: bool,
    poster: Arc<RenderImage>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let poster = self.art.then(|| {
            let poster = self.poster.clone();
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let _ = window.paint_image(bounds, bounds, Corners::default(), poster.clone(), 0, false);
                },
            )
            .size_full()
        });
        div().size_full().children(
            self.sheet
                .then(|| surface("sheet", GlassSpec::surface()).size(px(40.0)).children(poster)),
        )
    }
}

fn page(cx: &mut TestAppContext) -> (Entity<Page>, Arc<RenderImage>, &mut VisualTestContext) {
    crate::device::set_reduced_motion(false);
    let poster = render_image_from_bgra(4, 4, vec![255; 64]).expect("quatre pixels de côté");
    let shown = poster.clone();
    let (page, cx) = cx.add_window_view(move |_, _| Page {
        sheet: true,
        art: true,
        poster: shown,
    });
    // L'heure de l'extinction est tenue par l'essai : elle n'avance que quand il le dit.
    cx.update(|window, _| window.advance_parting_clock(Duration::ZERO));
    (page, poster, cx)
}

/// Une image de plus ; l'affiche est-elle encore sur la carte graphique ?
fn held(poster: &RenderImage, cx: &mut VisualTestContext) -> bool {
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.has_image_atlas_entry(poster)
    })
}

fn change(page: &Entity<Page>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Page)) {
    page.update(cx, |page, cx| {
        change(page);
        cx.notify();
    });
}

fn give_back(poster: &Arc<RenderImage>, cx: &mut VisualTestContext) {
    let poster = poster.clone();
    cx.update(|window, cx| cx.drop_image(poster, Some(window)));
}

#[gpui::test]
fn a_closed_sheet_keeps_its_poster_until_it_is_gone(cx: &mut TestAppContext) {
    let (page, poster, cx) = page(cx);
    assert!(held(&poster, cx));
    change(&page, cx, |page| page.sheet = false);
    give_back(&poster, cx);
    assert!(held(&poster, cx), "elle pâlit : son affiche est encore à l'écran");
    cx.update(|window, _| window.advance_parting_clock(Duration::from_millis(120)));
    assert!(!held(&poster, cx), "partie, elle rend sa case");
}

#[gpui::test]
fn a_sheet_that_stays_gives_back_what_it_no_longer_shows(cx: &mut TestAppContext) {
    let (page, poster, cx) = page(cx);
    assert!(held(&poster, cx));
    change(&page, cx, |page| page.art = false);
    give_back(&poster, cx);
    assert!(
        !held(&poster, cx),
        "rien ne la garde : une feuille toujours là ne retient rien"
    );
}

#[gpui::test]
fn painted_again_it_is_not_taken_away(cx: &mut TestAppContext) {
    let (page, poster, cx) = page(cx);
    assert!(held(&poster, cx));
    give_back(&poster, cx);
    change(&page, cx, |_| {});
    assert!(held(&poster, cx));
}
