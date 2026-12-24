//! L'hôte d'une page : ce qui l'enveloppe à la racine.
//!
//! - Il se rend en vue MISE EN CACHE (`AnyView::cached`) : tant que ni la
//!   page ni un de ses descendants ne s'est signalé, GPUI rejoue sa mise en
//!   page et sa peinture d'avant — une barre du haut qui s'anime ne re-rend
//!   pas la page, et la bannière qui avance ne re-rend pas la barre.
//! - Il branche le cache des images (`images::image_scope`) et s'y déclare
//!   propriétaire des images que sa page demande : une page en cache ne les
//!   redemande pas à chaque image dessinée, elles restent en service tant que
//!   son dernier rendu les a demandées ; l'hôte parti, elles ne servent plus.

use std::cell::Cell;

use gpui::{AnyView, App, Context, Entity, EntityId, StyleRefinement, Window, canvas, div, prelude::*};

use tentacle_gpui_kit::images;

pub struct PageHost {
    page: AnyView,
}

thread_local! {
    /// Banc : le nombre de rendus des hôtes de page (`state.pageRenders`) et la page courante (`poke`).
    static RENDERS: Cell<u64> = const { Cell::new(0) };
    static CURRENT: Cell<Option<EntityId>> = const { Cell::new(None) };
    /// Banc : les hôtes de page encore VIVANTS (`state.pagesAlive`) — une page quittée qui ne part
    /// pas garde ses images « en service » : la mémoire croît à chaque visite.
    static ALIVE: Cell<u64> = const { Cell::new(0) };
}

/// Banc : les hôtes de page vivants (la page affichée, plus celle qui s'efface).
pub fn alive() -> u64 {
    ALIVE.get()
}

/// Banc : combien de fois un hôte de page s'est rendu depuis le lancement.
pub fn renders() -> u64 {
    RENDERS.get()
}

/// Banc : réveille la page courante comme le fait une réponse du moteur (`cx.notify()`), sans
/// souris — un clic rafraîchit TOUTE la fenêtre et masquerait une vue en cache qui ne suit plus.
pub fn poke(cx: &mut App) {
    if let Some(page) = CURRENT.get() {
        cx.notify(page);
    }
}

impl PageHost {
    pub fn new(page: AnyView, cx: &mut App) -> Entity<Self> {
        CURRENT.set(Some(page.entity_id()));
        let host = cx.new(|_| Self { page });
        let owner = host.entity_id().as_u64();
        ALIVE.set(ALIVE.get() + 1);
        cx.observe_release(&host, move |_, cx| {
            ALIVE.set(ALIVE.get().saturating_sub(1));
            images::forget_owner(owner, cx);
        })
        .detach();
        host
    }

    /// Réveille la PAGE de cet hôte (`cx.notify()`) : elle relit l'adresse (page gardée en place) ou
    /// apprend qu'elle se montre (`page::ArrivalClaim::revealed`).
    pub fn wake(host: &Entity<Self>, cx: &mut App) {
        let page = host.read(cx).page.entity_id();
        // La racine réveille PENDANT son rendu : GPUI y marque la page, mais ne prévient pas qui l'observe — son contenu,
        // porté à part (`carry::pane`), se rejouait tel quel, sans l'image qu'un voyage venait de lui rendre.
        cx.defer(move |cx| cx.notify(page));
    }

    /// L'élément de l'hôte, qui remplit son parent. `cached` : faux pendant
    /// que la page s'efface (une vue en cache rejoue sa peinture telle
    /// quelle : l'opacité du fondu n'y entrerait pas).
    pub fn element(host: &Entity<Self>, cached: bool) -> gpui::AnyElement {
        use gpui::IntoElement as _;
        let view: AnyView = host.clone().into();
        if cached {
            view.cached(StyleRefinement::default().size_full()).into_any_element()
        } else {
            view.into_any_element()
        }
    }
}

impl Render for PageHost {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RENDERS.set(RENDERS.get() + 1);
        let owner = cx.entity_id().as_u64();
        // Les demandes de la mise en page (`img()` nus) sont à cet hôte…
        images::enter_owner(owner, cx);
        // … et celles de la mise en place (`ImageBox`) aussi : cette sonde
        // passe avant tout le contenu de la page.
        let claim = canvas(move |_, _, cx| images::enter_owner(owner, cx), |_, _, _, _| {})
            .absolute()
            .size_0();
        let content = div().size_full().child(claim);
        // `TENTACLE_PROTO_IMAGE_CACHE=off` : le comportement de GPUI seul
        // (chaque image décodée gardée pour toujours) — le témoin de la mesure.
        if std::env::var("TENTACLE_PROTO_IMAGE_CACHE").as_deref() == Ok("off") {
            return content.child(self.page.clone());
        }
        // Pas `gpui::image_cache` : il ne couvre pas la mise en place (les
        // listes y mettent leurs éléments en page) — voir `images/scope.rs`.
        content.child(images::image_scope(div().size_full().child(self.page.clone())))
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use gpui::TestAppContext;

    use super::*;

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    /// La racine : elle montre la page, et la réveille en se dessinant, comme à la fin d'un voyage.
    struct Root {
        page: Entity<Page>,
        host: Entity<PageHost>,
        wakes: Rc<Cell<bool>>,
    }

    impl Render for Root {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if self.wakes.take() {
                PageHost::wake(&self.host, cx);
            }
            div().child(self.page.clone())
        }
    }

    #[gpui::test]
    fn a_page_woken_while_drawing_tells_who_watches_it(cx: &mut TestAppContext) {
        let (wakes, told) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(0)));
        let (asked, count) = (wakes.clone(), told.clone());
        let (root, cx) = cx.add_window_view(move |_, cx| {
            let page = cx.new(|_| Page);
            cx.observe(&page, move |_, _, _| count.set(count.get() + 1)).detach();
            let host = PageHost::new(page.clone().into(), cx);
            Root {
                page,
                host,
                wakes: asked,
            }
        });
        cx.run_until_parked();
        let before = told.get();
        wakes.set(true);
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert!(!wakes.get(), "la racine s'est redessinée");
        assert_eq!(
            told.get(),
            before + 1,
            "son contenu, porté à part, se redessine lui aussi"
        );
    }
}
