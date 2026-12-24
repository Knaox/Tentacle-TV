//! LA COLONNE — le cadre de l'app (« Mue ») : la marque, la bascule Vidéo / Octave, la recherche, la
//! navigation, les bibliothèques, les extensions ; au pied, les transferts, Watch Together, les
//! notifications, le compte. Flottante (216 de large, coins de 22, à 10 du bord), en verre natif quand
//! il est allumé ; repliable (64), l'état gardé. Elle porte TOUJOURS les couleurs du thème, quel que
//! soit le film à l'écran (`theme::Scope::Frame`, posé par la racine).
//!
//! Ses destinations viennent du MOTEUR (`NavBarIntent::NavBar`) : l'ordre et le masquage sont ceux de
//! l'appareil, ce qui est masqué reste rangé sous « Autres » (`lists.rs`). Une zone peut y mettre SA
//! liste (`kit::column` : Octave). Ce qu'elle OUVRE : `nav_menu.rs`.
mod end;
mod head;
mod last;
mod lists;
mod row;
mod state;

use gpui::{Context, IntoElement, Render, Subscription, WeakEntity, Window, div, prelude::*, px};
use tentacle_client::{LibraryAnswer, LibraryIntent, NavBarAnswer, NavBarIntent, NavBarView};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{bar, column, page, session};

use crate::nav_focus::NavFocus;
use crate::nav_menu::{NavMenu, open_menu};

pub(crate) use last::forget as forget_last;
pub(crate) use lists::entries_of;
pub(crate) use state::{fit, restore_lists};
pub use state::{install, thin, toggle_thin};

/// Les destinations de base que le bureau sait montrer (`core` de l'intention).
const CORE: [&str; 2] = ["home", "recommendations"];
/// En dessous de cette hauteur, le pied se resserre : ses trois boutons sur UNE rangée. À la taille
/// minimale de la fenêtre (600), la navigation garde ainsi une dizaine de lignes.
const SHORT: f32 = 760.0;

pub struct Column {
    bar: Resource<NavBarView>,
    /// Le menu ouvert (un seul à la fois).
    open: Option<NavMenu>,
    /// « Autres » est-il déplié ? (ce lancement)
    others: bool,
    me: WeakEntity<Self>,
    /// Le clavier du menu du compte (entrée du focus, ↑ ↓, retour au rond).
    focus: NavFocus,
    scroll: gpui::ScrollHandle,
    _watching: Vec<Subscription>,
}

async fn nav_bar(client: tentacle_client::Client) -> Result<NavBarView, Refused> {
    let core = CORE.iter().map(|key| (*key).to_owned()).collect();
    match client.ask(LibraryIntent::NavBar(NavBarIntent::NavBar { core })).await? {
        LibraryAnswer::NavBar(NavBarAnswer::NavBar(view) | NavBarAnswer::NavBarPin(view)) => Ok(view),
        _ => Err(Refused::internal()),
    }
}

impl Column {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut watching = vec![
            // La photo du compte, un profil ouvert ; une pastille, un panneau ouvert ; en ligne, hors
            // ligne ; la liste d'une zone ; la page affichée : la colonne, en cache, se redessine.
            session::observe_faces(cx, |_, cx| cx.notify()),
            bar::observe(cx, |_, cx| cx.notify()),
            crate::offline_nav::watch(cx),
            column::observe(cx, |_, cx| cx.notify()),
            tentacle_gpui_kit::route::observe(cx, |_, cx| cx.notify()),
        ];
        let bar = if engine::is_installed(cx) {
            // La session change (connexion, profil) : la liste se redemande — pas pour une commande ou un
            // message d'un tableau de bord, qui ne changent rien à la session.
            watching.push(engine::on_event(cx, |nav, event, cx| {
                use tentacle_client::{Event, SessionEvent};
                if matches!(event, Event::Session(session)
                    if !matches!(session, SessionEvent::Remote { .. } | SessionEvent::AdminMessage { .. }))
                {
                    nav.bar.reload(cx, |nav| &mut nav.bar, nav_bar);
                }
            }));
            // Celle du dernier lancement d'abord : les bibliothèques sont là dès la première image.
            let mut bar = Resource::load(cx, |nav: &mut Self| &mut nav.bar, nav_bar);
            if let Some(known) = last::read(cx) {
                bar.show(known);
            }
            bar
        } else {
            Resource::idle()
        };
        Self {
            bar,
            open: None,
            others: false,
            me: cx.weak_entity(),
            focus: NavFocus::new(cx),
            scroll: gpui::ScrollHandle::new(),
            _watching: watching,
        }
    }

    /// Le menu ouvert (le banc le lit : `state.navMenu`).
    pub fn open(&self) -> Option<NavMenu> {
        self.open
    }

    /// Ouvre ce menu, ou le referme s'il l'était.
    pub fn toggle(&mut self, menu: NavMenu, cx: &mut Context<Self>) {
        let opening = self.open != Some(menu);
        self.close_menu(cx);
        if opening {
            if menu == NavMenu::Account {
                // Ses réglages sont ce qu'on vient y chercher : leur page se prépare pendant qu'on lit le menu.
                tentacle_gpui_kit::route::prepare("/settings", cx);
                self.focus.opened();
            }
            self.open = Some(menu);
            cx.notify();
        }
    }

    /// Referme le menu ouvert ; faux s'il n'y en avait pas.
    pub fn close_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.open.take() else {
            return false;
        };
        // Ses lignes ne sont plus à l'écran : leurs repères de banc s'en vont.
        tentacle_gpui_kit::bench::forget(menu.items_prefix());
        cx.notify();
        true
    }

    /// Un geste sur la colonne : le moteur rend la liste telle qu'elle devient.
    pub(crate) fn ask_bar(
        &mut self,
        intent: impl FnOnce(Vec<String>) -> NavBarIntent + 'static,
        cx: &mut Context<Self>,
    ) {
        let client = engine::client(cx);
        // « En vol » jusqu'à la réponse : le calme du banc (et la mesure) attendent la liste nouvelle.
        let busy = tentacle_gpui_kit::activity::track();
        cx.spawn(async move |nav, cx| {
            let _busy = busy;
            let core = CORE.iter().map(|key| (*key).to_owned()).collect();
            if let Ok(LibraryAnswer::NavBar(
                NavBarAnswer::NavBar(view)
                | NavBarAnswer::NavBarPin(view)
                | NavBarAnswer::NavBarOrder(view)
                | NavBarAnswer::NavBarReset(view),
            )) = client.ask(LibraryIntent::NavBar(intent(core))).await
            {
                nav.update(cx, |nav, cx| {
                    nav.bar.set(view);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// La liste affichée est-elle celle que l'utilisateur range ?
    fn customizable(&self, cx: &gpui::App) -> bool {
        let path = tentacle_gpui_kit::route::current(cx).path;
        self.bar.get().is_some()
            && !tentacle_gpui_kit::connectivity::offline(cx)
            && column::sections(&path, cx).is_none()
    }

    /// Les pages que le retour peut nommer d'après la colonne : son libellé à cette adresse.
    pub(crate) fn label_of(&self, path: &str, cx: &gpui::App) -> Option<gpui::SharedString> {
        let lists = lists::own(self.bar.get(), false, cx);
        let known = lists
            .sections
            .iter()
            .flat_map(|section| &section.entries)
            .chain(&lists.others);
        let mut known = known.filter(|entry| entry.address == path);
        known.next().map(|entry| entry.label.clone())
    }
}

impl Render for Column {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // La colonne est en cache : ses images (la photo du compte) sont les siennes, en service tant que
        // son dernier rendu les a demandées — jamais comptées à la page (I-6).
        let images_owner = cx.entity_id().as_u64();
        tentacle_gpui_kit::images::enter_owner(images_owner, cx);
        if let Some(bar) = self.bar.get() {
            last::write(bar, cx);
        }
        let thin = thin();
        let short = window.viewport_size().height < px(SHORT);
        state::set_dense(thin && short);
        let middle = self.middle(thin, cx);
        let end = end::end(self, thin, short, cx);
        self.focus.rows.start();
        let menu = open_menu(self.open, &self.me, self.bar.get(), &self.focus.rows, window, cx);
        let keys = self.focus.settle(self.open == Some(NavMenu::Account), window, cx);
        let menu = menu.map(|menu| div().when_some(keys, |keyed, keys| keyed.on_key_down(keys)).child(menu));
        let width = if thin { page::COLUMN_THIN } else { page::COLUMN_WIDTH };
        // Le menu HORS de la colonne : un enfant flottant compte quand même dans sa mise en page.
        div()
            .size_full()
            .child(tentacle_gpui_kit::images::claim(images_owner))
            .children(menu)
            .child(
                head::slab()
                    .w(px(width))
                    .h_full()
                    // Clic droit : « Personnaliser », même repliée (son bouton n'y tient pas).
                    .on_mouse_down(
                        gpui::MouseButton::Right,
                        cx.listener(|nav, _, _, cx| {
                            if nav.customizable(cx) {
                                nav.toggle(NavMenu::Editor, cx);
                            }
                        }),
                    )
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .pt(px(14.0))
                            .pb(px(10.0))
                            .px(px(if thin { 9.0 } else { 10.0 }))
                            .child(head::head(&self.me, thin, window, cx))
                            .child(middle)
                            .child(end),
                    ),
            )
    }
}
