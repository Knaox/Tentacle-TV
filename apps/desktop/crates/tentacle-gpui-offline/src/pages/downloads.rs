//! LA PAGE « TÉLÉCHARGEMENTS » : ce qui arrive (la scène et la file), puis ce qui est déjà là. Elle lit la file de
//! l'app (`queue`) et se redessine avec elle ; les affiches vivent dans leur propre vue (`shelf`), qui ne bouge
//! pas pendant que des octets arrivent.
use std::collections::{BTreeSet, HashMap};

use gpui::{
    AnyElement, AppContext, Context, Div, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px,
};
use tentacle_client::OfflineListEntry;
use tentacle_gpui_kit::carry::carry_whole;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, server_silent, title};
use tentacle_gpui_kit::theme::{self, film};
use tentacle_gpui_kit::{Icon, comeback, connectivity, i18n, page, route, t};

use super::shelf::Shelf;
use super::{cards, empty, hero, mode};
use crate::catalog::scene;
use crate::queue::outlook::{self, Outlook};
use crate::queue::pictures::Art;
use crate::queue::{self, Queue, QueueNews, gestures, group};

pub struct DownloadsPage {
    pub(super) queue: Entity<Queue>,
    shelf: Entity<Shelf>,
    scroll: gpui::ScrollHandle,
    /// Les séries de la file dépliées, par leur clé.
    pub(super) unfolded: BTreeSet<String>,
    /// Combien de lignes d'une longue liste sont montrées (« » : la file elle-même).
    revealed: HashMap<String, usize>,
    /// Le titre qui fait la scène, et l'image d'avant la sienne.
    leader: Option<i64>,
    pub(super) picture: (Option<String>, Option<String>),
    _subscriptions: Vec<Subscription>,
}

impl DownloadsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        page::claim_dark_scene(cx); // l'image de ce qui arrive passe sous la colonne, et reste sombre en clair
        let queue = queue::shared(cx);
        let shelf = cx.new(|cx| Shelf::new(queue.clone(), cx));
        let subscriptions = vec![
            cx.subscribe(&queue, |_, _, _: &QueueNews, cx| cx.notify()),
            // La sélection s'ouvre et se ferme : sa barre flotte sur la page.
            cx.observe(&shelf, |_, _, cx| cx.notify()),
            connectivity::observe(cx, |_, cx| cx.notify()),
            // Échap referme d'abord ce qui est ouvert, sans quitter la page.
            cx.observe_keystrokes(|page, event, _, cx| {
                if event.keystroke.key == "escape" && page.shelf.update(cx, Shelf::step_back) {
                    comeback::escape_spent();
                }
            }),
            // « C'est prêt » se lit une fois.
            cx.on_release(|page, cx| page.queue.update(cx, |queue, cx| queue.seen(cx))),
        ];
        Self {
            queue,
            shelf,
            scroll: page::scroll(cx),
            unfolded: comeback::kept("series", cx).unwrap_or_default(),
            revealed: HashMap::new(),
            leader: None,
            picture: (None, None),
            _subscriptions: subscriptions,
        }
    }

    pub(super) fn fold(&mut self, series: &str, cx: &mut Context<Self>) {
        if !self.unfolded.remove(series) {
            self.unfolded.insert(series.to_owned());
        }
        comeback::keep("series", self.unfolded.clone(), cx);
        cx.notify();
    }

    pub(super) fn shown(&self, list: &str, first: usize) -> usize {
        self.revealed.get(list).copied().unwrap_or(first)
    }

    pub(super) fn reveal(&mut self, list: &str, cx: &mut Context<Self>) {
        let shown = self.shown(list, cards::FIRST);
        self.revealed.insert(list.to_owned(), shown + cards::MORE);
        cx.notify();
    }

    pub(super) fn pausable(&self, cx: &Context<Self>) -> usize {
        gestures::to_pause(self.queue.read(cx).entries()).len()
    }

    pub(super) fn resumable(&self, cx: &Context<Self>) -> usize {
        gestures::to_resume(self.queue.read(cx).entries()).len()
    }

    pub(super) fn pause_all(&mut self, cx: &mut Context<Self>) {
        self.queue.update(cx, |queue, cx| {
            let files = gestures::to_pause(queue.entries());
            queue.pause(files, cx);
        });
    }

    pub(super) fn resume_all(&mut self, cx: &mut Context<Self>) {
        self.queue.update(cx, |queue, cx| {
            let files = gestures::to_resume(queue.entries());
            queue.resume(files, cx);
        });
    }

    /// Le disque est plein : la sélection s'ouvre, les plus gros d'abord.
    pub(super) fn make_room(&mut self, cx: &mut Context<Self>) {
        self.shelf.update(cx, Shelf::make_room);
    }

    /// La scène : ce qui arrive, ou ce qui vient d'arriver.
    fn stage(&mut self, outlook: Option<Outlook>, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let stage = self.staged(outlook, window, cx);
        let tall = (stage.as_ref())
            .filter(|(_, pictured)| *pictured)
            .map(|_| hero::height(window));
        scene::tell(tall, cx);
        stage.map(|(stage, _)| stage)
    }

    /// La scène, et a-t-elle une image.
    fn staged(&mut self, outlook: Option<Outlook>, window: &mut Window, cx: &mut Context<Self>) -> Option<(Div, bool)> {
        let entries = self.queue.read(cx).entries().clone();
        let tall = hero::height(window);
        if let Some(outlook) = outlook {
            let leader = entries.iter().find(|entry| entry.file.id == outlook.leader)?;
            let picture = self.scene_picture(leader, cx);
            let pictured = scene::pictured(&picture);
            let content = || hero::arriving(self, &outlook, leader, window, cx);
            return Some((scene::staged("downloads", picture, tall, content, window), pictured));
        }
        let arrived: Vec<OfflineListEntry> = self.queue.read(cx).arrived().into_iter().cloned().collect();
        let first = arrived.first()?.clone();
        let picture = self.scene_picture(&first, cx);
        let pictured = scene::pictured(&picture);
        let content = || hero::arrived(&arrived, window, cx);
        Some((scene::staged("downloads", picture, tall, content, window), pictured))
    }
}

/// Le haut de ce qui est déjà là : le nom de la page, ou celui de la partie sous la scène.
fn heading(staged: bool, ready: usize, room: gpui::Pixels) -> Div {
    let p = theme::palette();
    let (name, size) = if staged {
        ("mueDownloads:hereTitle", TitleSize::D2)
    } else {
        ("nav:downloads", TitleSize::D1)
    };
    div()
        .text_color(p.text_primary)
        .child(title(i18n::tr(name), size).max_width(room))
        .when(ready > 0, |head| {
            head.child(
                div()
                    .mt(px(if staged { 6.0 } else { 12.0 }))
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .text_color(p.text_secondary)
                    .child(t!("mueDownloads:readySentence", count = ready)),
            )
        })
}

/// Les réglages : l'emplacement, l'arrière-plan.
fn settings() -> Button {
    Button::new("offline.settings", i18n::tr("mueDownloads:settings"))
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Small)
        .icon(Icon::Gear)
        .on_click(|_, _, cx| route::navigate("/settings/downloads", cx))
}

/// Le pied de la page : le mode hors ligne, les réglages.
fn foot(cx: &gpui::App) -> Div {
    div()
        .mt(px(36.0))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(10.0))
        .child(mode::mode_card(cx).w_full())
        .child(settings())
}

impl Render for DownloadsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (entries, lot, known, unreadable) = {
            let queue = self.queue.read(cx);
            (
                queue.entries().clone(),
                queue.lot().map(|lot| lot.members.clone()).unwrap_or_default(),
                queue.known(),
                queue.unreadable(),
            )
        };
        let outlook = self.queue.read(cx).outlook(self.leader);
        self.leader = outlook.map(|outlook| outlook.leader);
        let cards = group::cards(&entries, &lot);
        let leader = outlook.and_then(|outlook| entries.iter().find(|entry| entry.file.id == outlook.leader));
        self.ask_pictures(&cards, leader, cx);
        let page = div()
            .id("offline-downloads")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        if entries.is_empty() {
            scene::tell(None, cx);
            // Une panne subie et rien de gardé : la page n'a que la panne à dire.
            if known && connectivity::auto_episode(cx).is_some() {
                let left = page::bleed() + page::PAD_LEFT;
                return page
                    .child(div().size_full().pl(left).child(server_silent(window, cx)))
                    .into_any_element();
            }
            if page::speaks() {
                film::clear(cx);
            }
            let body = (known || unreadable).then(|| empty::page(unreadable, window, cx));
            return page
                .child(scene::framed(div().pb(px(110.0)).children(body).child(foot(cx))))
                .into_any_element();
        }
        let stage = self.stage(outlook, window, cx);
        if stage.is_none() {
            // Rien n'arrive : la page prend les couleurs du plus gros de ses titres.
            let largest = (entries.iter().filter(|entry| !outlook::flying(entry)))
                .max_by_key(|entry| super::words::size_of(entry))
                .and_then(|entry| self.queue.read(cx).pictures.on_disk(entry, Art::Poster));
            film::show(largest.as_deref(), cx);
        }
        let room = page::width(window) - page::PAD_LEFT - page::PAD_RIGHT;
        let ready = self.shelf.read(cx).ready();
        let queue_list = (!cards.is_empty()).then(|| div().mt(px(26.0)).child(cards::list(self, &cards, cx)));
        let body = div()
            .pb(px(130.0))
            .when(stage.is_none(), |body| body.pt(page::TOP))
            .children(queue_list)
            .when(ready > 0 || stage.is_none(), |body| {
                body.child(
                    div()
                        .when(!cards.is_empty() || stage.is_some(), |head| head.mt(px(48.0)))
                        .child(heading(stage.is_some(), ready, room)),
                )
            })
            .child(carry_whole(self.shelf.clone().into()))
            .child(foot(cx));
        let bar: Option<AnyElement> = Shelf::bar(&self.shelf, window, cx);
        div()
            .relative()
            .size_full()
            .child(page.children(stage).child(scene::framed(body)))
            .children(bar)
            .into_any_element()
    }
}
