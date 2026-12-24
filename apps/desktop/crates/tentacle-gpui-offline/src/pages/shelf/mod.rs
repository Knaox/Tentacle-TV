//! CE QUI EST DÉJÀ SUR L'ORDINATEUR : la place qu'il prend, les affiches des films et des séries, la sélection.
//! Une vue à elle, réveillée seulement quand un titre entre, sort ou change : des octets qui arrivent plus haut ne
//! la redessinent pas.
mod bar;
mod episodes;
mod grid;
mod model;
mod selection;
mod space;
mod tile;

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, Segmented};
use tentacle_gpui_kit::{Icon, comeback, i18n, page};

use crate::driver::disk::free_bytes;
use crate::queue::{Queue, QueueNews};
use model::{Model, Sort};

pub struct Shelf {
    queue: Entity<Queue>,
    model: Rc<Model>,
    sort: Sort,
    /// La série dont les épisodes sont dépliés sous sa rangée.
    open: Option<String>,
    hovered: Option<SharedString>,
    /// Combien d'épisodes d'une série dépliée sont montrés.
    revealed: HashMap<String, usize>,
    /// La sélection : `None` hors du mode, sinon les fichiers cochés (règles du moteur, `selection.rs`).
    selection: Option<Vec<f64>>,
    /// Le menu « Supprimer après visionnage » de la barre, ouvert.
    menu: bool,
    _news: Subscription,
}

impl Shelf {
    pub fn new(queue: Entity<Queue>, cx: &mut Context<Self>) -> Self {
        let news = cx.subscribe(&queue, |shelf: &mut Self, _, news: &QueueNews, cx| {
            if *news == QueueNews::List {
                shelf.arrange(cx);
                cx.notify();
            }
        });
        let mut shelf = Self {
            queue,
            model: Rc::default(),
            sort: comeback::kept::<Sort>("downloads-sort", cx).unwrap_or_default(),
            open: comeback::kept::<Option<String>>("downloads-open", cx).flatten(),
            hovered: None,
            revealed: HashMap::new(),
            selection: None,
            menu: false,
            _news: news,
        };
        shelf.arrange(cx);
        shelf
    }

    /// Range de nouveau ; ce qui n'est plus là sort de la sélection.
    fn arrange(&mut self, cx: &mut Context<Self>) {
        let model = model::of(self.queue.read(cx).entries(), self.sort);
        self.prune(&model.every());
        self.model = Rc::new(model);
    }

    /// Combien de titres entiers.
    pub fn ready(&self) -> usize {
        self.model.ready
    }

    fn set_sort(&mut self, sort: Sort, cx: &mut Context<Self>) {
        self.sort = sort;
        comeback::keep("downloads-sort", sort, cx);
        self.arrange(cx);
        cx.notify();
    }

    fn unfold(&mut self, series: &str, cx: &mut Context<Self>) {
        self.open = (self.open.as_deref() != Some(series)).then(|| series.to_owned());
        comeback::keep("downloads-open", self.open.clone(), cx);
        cx.notify();
    }

    /// Échap : le menu, puis la sélection, puis la série dépliée. Vrai si quelque chose s'est refermé.
    pub fn step_back(&mut self, cx: &mut Context<Self>) -> bool {
        let closed = std::mem::take(&mut self.menu) || self.selection.take().is_some() || self.open.take().is_some();
        if closed {
            comeback::keep("downloads-open", self.open.clone(), cx);
            cx.notify();
        }
        closed
    }

    fn hover(&self, key: SharedString, cx: &mut Context<Self>) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let me = cx.weak_entity();
        move |hovered, _, cx| {
            me.update(cx, |shelf, cx| {
                if hovered {
                    shelf.hovered = Some(key.clone());
                } else if shelf.hovered.as_ref() == Some(&key) {
                    shelf.hovered = None;
                }
                cx.notify();
            })
            .ok();
        }
    }

    /// L'ordre des affiches, et « Sélectionner ».
    fn tools(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let tiles = self.model.films.len() + self.model.series.len();
        if tiles == 0 {
            return None;
        }
        let me = cx.weak_entity();
        let sorts = (tiles > 2).then(|| {
            Sort::ALL
                .iter()
                .fold(Segmented::new("offline.sort"), |menu, (_, code, label)| {
                    menu.option(*code, i18n::tr(label))
                })
                .selected(self.sort.code())
                .on_select(move |code, _, cx| {
                    let sort = Sort::parse(code);
                    me.update(cx, |shelf, cx| shelf.set_sort(sort, cx)).ok();
                })
        });
        let select = self.selection.is_none().then(|| {
            Button::new("offline.select", i18n::tr("downloads:selectMode"))
                .size(ButtonSize::Small)
                .icon(Icon::CheckSquare)
                .on_click(cx.listener(|shelf, _, _, cx| shelf.set_selecting(true, cx)))
        });
        Some(
            div()
                .mt(px(22.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(12.0))
                .children(sorts)
                .children(select.map(|select| div().ml_auto().child(select))),
        )
    }
}

impl Render for Shelf {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.clone();
        let used = self.queue.read(cx).used();
        let room = f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT);
        div()
            .mt(px(22.0))
            .child(space::strip(&model, used, free_bytes(), cx))
            .children(self.tools(cx))
            .children(self.sections(&model, room, cx))
    }
}
