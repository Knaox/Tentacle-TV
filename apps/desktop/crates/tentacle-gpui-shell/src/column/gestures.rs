//! LES GESTES de l'utilisateur sur sa colonne : ranger, retirer, remettre, revenir à celle d'origine.
//!
//! Chacun se VOIT tout de suite, puis part au MOTEUR, qui le garde (`NavBarOrder`, `NavBarPin`,
//! `NavBarReset`) et relit les bibliothèques sur le serveur avant de répondre : de loin, ce sont des
//! secondes. Les gestes partent donc l'un APRÈS l'autre — deux à la fois liraient le même document, et le
//! second effacerait le premier —, et seule la dernière réponse se montre. Refusé : la colonne redevient
//! ce qu'elle était, et on le dit.
use std::collections::VecDeque;

use gpui::{App, Context};
use tentacle_client::{LibraryAnswer, LibraryIntent, NavBarAnswer, NavBarIntent, NavBarView};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{activity, bar, device, i18n};

use super::arrange::{Kind, ORDER_KEY, arranged, chosen, join, kind_of, page_key, page_of};
use super::{CORE, Column};

type Ask = Box<dyn FnOnce(Vec<String>) -> NavBarIntent>;

/// Les gestes en route.
#[derive(Default)]
pub(super) struct Gestures {
    waiting: VecDeque<Ask>,
    running: bool,
    /// L'ordre choisi, tant que le moteur ne l'a pas gardé.
    order: Option<Vec<String>>,
    /// Ce qu'il faut remettre si le moteur refuse.
    before: Option<NavBarView>,
    /// La session a changé pendant ce temps : la colonne se relit ensuite.
    reread: bool,
}

fn core() -> Vec<String> {
    CORE.iter().map(|key| (*key).to_owned()).collect()
}

/// Les destinations d'origine, celles du moteur (`every_key`).
fn whole(view: &NavBarView) -> Vec<String> {
    let lists = view.lists.iter().map(|list| list.key.clone());
    let libraries = view.libraries.iter().filter(|library| library.watchable);
    let libraries = libraries.map(|library| library.key.clone());
    core().into_iter().chain(lists).chain(libraries).collect()
}

/// Une page d'extension entre ou sort par l'action nommée de la zone qui la fournit.
fn pin_page(page: &str, pin: bool, cx: &mut App) {
    let data = serde_json::json!({ "key": page, "pin": pin });
    if let Ok(action) = cx.build_action("extensions::PinPage", Some(data)) {
        // Envoyée APRÈS le clic : dans un `on_click`, la propagation repartirait.
        cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
    }
}

impl Column {
    /// L'ordre choisi : celui du geste en route, sinon celui que l'appareil garde.
    pub(crate) fn order(&self, cx: &App) -> Vec<String> {
        let kept = || chosen(device::get(ORDER_KEY, cx).as_deref());
        self.gestures.order.clone().unwrap_or_else(kept)
    }

    /// Tout ce que la colonne montre, dans l'ordre choisi (l'éditeur s'en sert aussi).
    pub(crate) fn keys(&self, cx: &App) -> Vec<String> {
        let Some(view) = self.bar.get() else {
            return Vec::new();
        };
        let pages = bar::pages(cx).into_iter().filter(|page| page.in_bar);
        let pages: Vec<String> = pages.map(|page| page_key(&page.key)).collect();
        arranged(&view.bar, &pages, &self.order(cx))
    }

    /// La session change (connexion, profil) : la colonne se redemande ; un geste en route d'abord, une
    /// lecture partie avant sa réponse le déferait à l'écran.
    pub(super) fn reread(&mut self, cx: &mut Context<Self>) {
        self.gestures.reread = self.gestures.running;
        if !self.gestures.running {
            self.bar.reload(cx, |column| &mut column.bar, super::nav_bar);
        }
    }

    /// Range la colonne dans cet ordre.
    pub(crate) fn reorder(&mut self, keys: Vec<String>, cx: &mut Context<Self>) {
        self.gestures.order = Some(keys.clone());
        self.ask(move |core| NavBarIntent::NavBarOrder { core, pinned: keys }, cx);
    }

    /// Retire une destination de la colonne, ou l'y remet, avec les siennes.
    pub(crate) fn pin(&mut self, key: String, pin: bool, cx: &mut Context<Self>) {
        let mut keys = self.keys(cx);
        keys.retain(|known| *known != key);
        if pin {
            join(&mut keys, &key);
        }
        if let Some(page) = page_of(&key) {
            pin_page(page, pin, cx);
        } else {
            let mut view = self.bar.get().cloned();
            if let Some(view) = &mut view {
                view.bar = keys.iter().filter(|key| kind_of(key) != Kind::Page).cloned().collect();
            }
            self.show(view);
            self.ask(move |core| NavBarIntent::NavBarPin { core, key, pin }, cx);
        }
        // Remise, elle retrouve sa place ici ; le moteur l'aurait mise au bout, et oublierait les pages.
        if pin {
            self.reorder(keys, cx);
        }
    }

    /// Rend la colonne d'origine : Ma liste, Mes favoris et les pages des extensions compris.
    pub(crate) fn reset(&mut self, cx: &mut Context<Self>) {
        super::state::restore_lists(cx);
        // Le document rendu, une seule demande : la zone des extensions relit toutes ses pages.
        let mut pages = bar::pages(cx).into_iter();
        if let Some(page) = pages.find(|page| page.pinnable && !page.in_bar) {
            pin_page(&page.key, true, cx);
        }
        let mut view = self.bar.get().cloned();
        if let Some(view) = &mut view {
            view.bar = whole(view);
        }
        self.gestures.order = Some(Vec::new());
        self.show(view);
        self.ask(|core| NavBarIntent::NavBarReset { core }, cx);
    }

    /// Montre la colonne telle qu'elle devient, sans attendre.
    fn show(&mut self, view: Option<NavBarView>) {
        let Some(view) = view else { return };
        if self.gestures.before.is_none() {
            self.gestures.before = self.bar.get().cloned();
        }
        self.settle(view);
    }

    /// Pose cette colonne, et abandonne une lecture encore en vol : elle date d'avant le geste.
    fn settle(&mut self, view: NavBarView) {
        self.bar = Resource::ready(view);
    }

    fn ask(&mut self, intent: impl FnOnce(Vec<String>) -> NavBarIntent + 'static, cx: &mut Context<Self>) {
        self.gestures.waiting.push_back(Box::new(intent));
        cx.notify();
        self.next(cx);
    }

    /// Le geste suivant part quand le précédent est gardé.
    fn next(&mut self, cx: &mut Context<Self>) {
        if self.gestures.running {
            return;
        }
        let Some(ask) = self.gestures.waiting.pop_front() else {
            return;
        };
        self.gestures.running = true;
        if self.gestures.before.is_none() {
            self.gestures.before = self.bar.get().cloned();
        }
        let client = engine::client(cx);
        // « En vol » jusqu'à la réponse : le calme du banc (et la mesure) attendent la liste nouvelle.
        let busy = activity::track();
        cx.spawn(async move |column, cx| {
            let _busy = busy;
            let answer = match client.ask(LibraryIntent::NavBar(ask(core()))).await {
                Ok(LibraryAnswer::NavBar(
                    NavBarAnswer::NavBar(view)
                    | NavBarAnswer::NavBarPin(view)
                    | NavBarAnswer::NavBarOrder(view)
                    | NavBarAnswer::NavBarReset(view),
                )) => Ok(view),
                Ok(_) => Err(Refused::internal()),
                Err(refused) => Err(refused),
            };
            column.update(cx, |column, cx| column.kept(answer, cx)).ok();
        })
        .detach();
    }

    /// Le moteur a répondu au geste parti.
    fn kept(&mut self, answer: Result<NavBarView, Refused>, cx: &mut Context<Self>) {
        self.gestures.running = false;
        match answer {
            Ok(_) if !self.gestures.waiting.is_empty() => self.next(cx),
            Ok(view) => self.settled(Some(view), cx),
            Err(_) => {
                let before = self.gestures.before.take();
                self.settled(before, cx);
                toast::failed(cx, i18n::tr("mue:column.notKept"));
            }
        }
        cx.notify();
    }

    fn settled(&mut self, view: Option<NavBarView>, cx: &mut Context<Self>) {
        let reread = std::mem::take(&mut self.gestures).reread;
        if let Some(view) = view {
            self.settle(view);
        }
        if reread {
            self.reread(cx);
        }
    }
}
