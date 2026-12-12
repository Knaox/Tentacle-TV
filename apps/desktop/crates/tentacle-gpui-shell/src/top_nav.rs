//! La barre du haut (`TopNav.tsx`) : navigation (marque, onglets, « Plus »), recherche, actions
//! (Octave, téléchargements, Watch Together, notifications), compte.
//!
//! Ses destinations viennent du MOTEUR (`NavBarIntent::NavBar` — `useNavDestinations.ts` : l'accueil,
//! « Pour vous », Ma liste, Mes favoris, les bibliothèques épinglées, dans l'ordre de l'appareil).
//! Elle ouvre elle-même le menu du compte et le panneau « Plus » (`account_menu`, `more_panel`),
//! ancrés aux places de leurs boutons (`nav_places`) ; la recherche, les notifications, Watch
//! Together et Octave sont des gestes qu'une ZONE fournit (`kit::bar`).
use gpui::{App, Context, Div, IntoElement, Pixels, Render, Subscription, WeakEntity, Window, div, prelude::*, px};
use tentacle_client::{LibraryAnswer, LibraryIntent, NavBarAnswer, NavBarIntent, NavBarView};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{bar, glass, route, session, theme};

use crate::account_face::avatar_button;
use crate::marker::Marker;
use crate::nav_focus::NavFocus;
pub use crate::nav_menu::NavMenu;
use crate::nav_menu::{actions_content, open_menu};
use crate::nav_overflow::Overflow;
use crate::nav_places::place;
use crate::parts::{brand, more_tab, nav_group, search_content, separator};

/// Les destinations de base que le bureau sait montrer (`core` de l'intention).
const CORE: [&str; 2] = ["home", "recommendations"];

pub struct TopNav {
    bar: Resource<NavBarView>,
    marker: Marker,
    /// Défilement de la page (poussé par la racine : la barre est en cache).
    scroll_top: Pixels,
    /// Le menu ouvert (un seul à la fois).
    open: Option<NavMenu>,
    me: WeakEntity<Self>,
    _events: Option<Subscription>,
    /// L'image de la séance change (photo du compte, profil ouvert) : la barre (en cache) se redessine.
    _session: Subscription,
    /// Une pastille ou un panneau ouvert dit par une zone (la cloche) : la barre se redessine.
    _marks: Subscription,
    /// En ligne, hors ligne : onglets, puce et actions changent ; la puce rentrée ferme son menu.
    _connectivity: Subscription,
    /// Le clavier du menu du compte (entrée du focus, ↑ ↓, retour au rond).
    focus: NavFocus,
    /// Combien d'onglets tiennent (`nav_overflow`, « priorité + »).
    overflow: Overflow,
}

async fn nav_bar(client: tentacle_client::Client) -> Result<NavBarView, Refused> {
    let core = CORE.iter().map(|key| (*key).to_owned()).collect();
    match client.ask(LibraryIntent::NavBar(NavBarIntent::NavBar { core })).await? {
        LibraryAnswer::NavBar(NavBarAnswer::NavBar(view) | NavBarAnswer::NavBarPin(view)) => Ok(view),
        _ => Err(Refused::internal()),
    }
}

impl TopNav {
    pub fn new(cx: &mut Context<Self>) -> Self {
        if !engine::is_installed(cx) {
            return Self {
                bar: Resource::idle(),
                marker: Marker::default(),
                scroll_top: px(0.0),
                open: None,
                me: cx.weak_entity(),
                _events: None,
                _session: session::observe(cx, |_, cx| cx.notify()),
                _marks: bar::observe(cx, |_, cx| cx.notify()),
                _connectivity: crate::offline_nav::watch(cx),
                focus: NavFocus::new(cx),
                overflow: Overflow::default(),
            };
        }
        Self {
            bar: Resource::load(cx, |nav| &mut nav.bar, nav_bar),
            marker: Marker::default(),
            scroll_top: px(0.0),
            open: None,
            me: cx.weak_entity(),
            // La session change (connexion, profil) : la barre se redemande — pas pour une commande ou
            // un message d'un tableau de bord, qui ne changent rien à la session.
            _events: Some(engine::on_event(cx, |nav, event, cx| {
                use tentacle_client::{Event, SessionEvent};
                if matches!(event, Event::Session(session)
                    if !matches!(session, SessionEvent::Remote { .. } | SessionEvent::AdminMessage { .. }))
                {
                    nav.bar.reload(cx, |nav| &mut nav.bar, nav_bar);
                }
            })),
            _session: session::observe(cx, |_, cx| cx.notify()),
            _marks: bar::observe(cx, |_, cx| cx.notify()),
            _connectivity: crate::offline_nav::watch(cx),
            focus: NavFocus::new(cx),
            overflow: Overflow::default(),
        }
    }

    /// Le défilement de la page a changé : l'assise des groupes suit.
    pub fn set_scroll_top(&mut self, top: Pixels, cx: &mut Context<Self>) {
        // Au-delà du seuil (140), l'assise ne bouge plus : inutile de re-rendre.
        let clamp = |v: Pixels| v.min(px(140.0));
        if clamp(top) != clamp(self.scroll_top) {
            cx.notify();
        }
        self.scroll_top = top;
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

    /// Un geste sur la barre : le moteur rend la barre telle qu'elle devient.
    pub(crate) fn ask_bar(
        &mut self,
        intent: impl FnOnce(Vec<String>) -> NavBarIntent + 'static,
        cx: &mut Context<Self>,
    ) {
        let client = engine::client(cx);
        // « En vol » jusqu'à la réponse : le calme du banc (et la mesure) attendent la barre nouvelle.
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
}

impl TopNav {
    /// Le contenu de la capsule de navigation : la marque, le séparateur, les onglets, « Plus ».
    fn main_content(&mut self, window: &mut Window, cx: &App) -> Div {
        let current = route::current(cx).path;
        // Hors ligne : les onglets du hors ligne, sans « Plus » (`OfflineNavLinks`).
        let offline = tentacle_gpui_kit::connectivity::offline(cx);
        let mut entries = if offline {
            crate::offline_nav::tab_entries(cx)
        } else {
            crate::nav_tabs::tab_entries(self.bar.get())
        };
        // Les pages que les ZONES ajoutent à la barre (celles des extensions), à la suite.
        entries.extend(crate::more_pages::bar_tabs(offline, cx));
        // Une session de PROFIL hors ligne : aucun onglet, et pas de séparateur qui ne sépare rien.
        let has_tabs = !offline || !entries.is_empty();
        // Ce qui ne tient pas passe dans « Plus », qui prend le nom de l'onglet actif abrité.
        let (entries, sheltered) = crate::nav_tabs::split(entries, offline, &current, &self.overflow);
        let sheltered = sheltered.map(|(key, label)| (crate::nav_tabs::sheltered_icon(&key, self.bar.get()), label));
        let active = entries
            .iter()
            .find(|(_, _, address)| *address == current)
            .map(|(key, _, _)| key.clone());
        self.marker.set_active(active.clone());
        let sliding = self.marker.sliding();

        let mut tabs = div().relative().flex().items_center().gap(px(2.0)).min_w_0();
        for (key, label, target) in entries {
            let is_active = active.as_ref() == Some(&key);
            let probe = self.marker.probe(key.clone());
            let mut tab_el = crate::offline_nav::tab_with_icon(key.clone(), label, is_active)
                .when(is_active && !sliding && !glass::enabled(), |d| {
                    d.bg(theme::palette().fill_medium)
                })
                // Verre allumé : la sélection de la référence (`--lg-pane-selected`, rose → violet).
                .when(is_active && !sliding && glass::enabled(), |d| {
                    d.bg(glass::ink::selected_fill())
                        .shadow(vec![glass::ink::selected_shadow()])
                })
                .child(probe)
                .child(self.overflow.tab_probe(key.clone()))
                .child(place(format!("nav-{key}")));
            tab_el = crate::more_pages::warming(tab_el, &key, &target);
            tab_el = tab_el.on_click(move |_, _, cx| route::navigate(target.as_str(), cx));
            tabs = tabs.child(tab_el);
        }
        let me = self.me.clone();
        tabs = tabs.child(self.overflow.row_probe(self.me.clone(), 6.0));
        tabs = tabs.when(!offline, |tabs| {
            tabs.child(
                more_tab(self.open == Some(NavMenu::More), sheltered)
                    .child(self.overflow.more_probe())
                    .child(place("nav-more"))
                    .on_click(move |_, _, cx| {
                        me.update(cx, |nav, cx| nav.toggle(NavMenu::More, cx)).ok();
                    }),
            )
        });

        div()
            .gap(px(2.0))
            .pl(px(6.0))
            .pr(px(4.0))
            .child(self.marker.origin_probe())
            .children(self.marker.sliding_box(window))
            .child(
                brand()
                    .child(place("nav-brand"))
                    .on_click(|_, _, cx| route::navigate("/", cx)),
            )
            .when(has_tabs, |row| row.child(separator()).child(tabs))
    }
}

impl Render for TopNav {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // La barre est en cache : ses images (la photo du compte) sont les siennes, en service tant
        // que son dernier rendu les a demandées — jamais comptées à la page (I-6).
        let images_owner = cx.entity_id().as_u64();
        tentacle_gpui_kit::images::enter_owner(images_owner, cx);
        // Assise : `useScrollScrim({ threshold: 140, opacityAt: p => min(0.78, p × 0.95) })`.
        let progress = (f32::from(self.scroll_top) / 140.0).clamp(0.0, 1.0);
        let scrim = (progress * 0.95).min(0.78);
        // Chaque capsule est une surface de verre du kit (verre natif allumé : le vrai verre).
        let capsule = |id: &'static str, content: Div| nav_group(id, scrim, content);
        let navigation = self.main_content(window, cx);
        let main = capsule("nav-main", navigation).min_w_0();
        let search = capsule("nav-search", search_content())
            .w(px(280.0))
            .flex_none()
            .child(place("nav-search"))
            .on_click(|_, window, cx| crate::nav_menu::search(window, cx));
        let actions = capsule("nav-actions", actions_content(&self.me, cx)).flex_none();
        let offline = tentacle_gpui_kit::connectivity::offline(cx);
        // Le rond du compte : son initiale, et le menu du compte au clic.
        let name = session::view(cx).map(|view| view.user_name).unwrap_or_default();
        let me = self.me.clone();
        let avatar = avatar_button(&name, crate::account_face::Look::of(cx))
            .track_focus(&self.focus.avatar)
            .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
            .on_click(move |_, _, cx| {
                me.update(cx, |nav, cx| nav.toggle(NavMenu::Account, cx)).ok();
            });
        self.focus.rows.start();
        let menu = open_menu(self.open, &self.me, self.bar.get(), &self.focus.rows, cx);
        let keys = self.focus.settle(self.open == Some(NavMenu::Account), window, cx);
        let menu = menu.map(|menu| div().when_some(keys, |keyed, keys| keyed.on_key_down(keys)).child(menu));
        // La zone de 68 est posée par la racine (`nav_layer`) ; ici `px-6` puis `mt-[11px] h-[46px] gap-2`.
        // Le menu HORS de la rangée : elle lui comptait son écart, le dernier onglet passait dans « Plus ».
        div()
            .size_full()
            .px(px(24.0))
            .child(tentacle_gpui_kit::images::claim(images_owner))
            .children(menu)
            .child(
                div()
                    .mt(px(11.0))
                    .h(px(46.0))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .child(self.overflow.slot_probe(self.me.clone()))
                            .child(main),
                    )
                    .when(!offline, |row| row.child(search))
                    .child(actions)
                    .child(avatar),
            )
    }
}
