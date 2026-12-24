//! SOUS LA SALLE, à gauche : le titre au programme et ce qu'on en fait — le lancer, en changer, partir. Rien au
//! programme : la question, et les idées de ce que le groupe pourrait prendre. Et ce que l'écran en dit.
use gpui::{App, Context, Div, ParentElement, Pixels, Styled, div, px};
use tentacle_client::{WatchTogetherIntent, WtRoomState, WtSessionView, WtTransport};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::title_logo::film_title;
use tentacle_gpui_kit::{Icon, t, theme};

use super::super::hall::{self, Screen};
use super::super::{affinity, choice};
use super::HallPage;
use super::ideas::{Idea, Why};
use super::view::{lead, terse};

/// Ce que l'écran dit d'une idée : d'où elle vient, son titre (ou son logo), l'épisode.
fn said(idea: &Idea) -> Div {
    let why = match idea.why {
        Why::Started => t!("watchTogether:ideaStarted"),
        Why::Listed => t!("watchTogether:ideaListed"),
        Why::Featured => t!("watchTogether:ideaFeatured"),
    };
    let white = |alpha: f32| theme::hex_alpha(0xFFFFFF, alpha);
    let name = idea.program.title.clone();
    let heading = title(name.clone(), TitleSize::D2)
        .max_width(px(420.0))
        .lines(1)
        .color(white(1.0));
    let line = |said: String, alpha: f32| {
        div()
            .max_w(px(440.0))
            .truncate()
            .text_size(px(13.5))
            .line_height(px(19.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .text_color(white(alpha))
            .child(said)
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(6.0))
        .child(line(why, 0.8))
        .child(
            film_title("wt-idea", name, idea.program.logo.as_deref(), heading)
                .like(TitleSize::D2)
                .room(px(420.0)),
        )
        .child(line(idea.program.line.clone(), 0.72))
}

impl HallPage {
    /// L'écran avant tout choix : l'idée du moment ; tant qu'aucune n'est venue, il luit.
    pub(super) fn idea_screen(&self) -> Screen {
        let image = |idea: &Idea| idea.program.backdrop.clone().or_else(|| idea.program.poster.clone());
        let Some((idea, url)) = self.idea().and_then(|idea| Some((idea, image(idea)?))) else {
            return Screen::Waiting;
        };
        let before = self.turn.before.and_then(|at| self.ideas.get()?.get(at));
        Screen::Idea(hall::Idea {
            image: url,
            before: before.and_then(image),
            serial: self.turn.serial,
            said: gpui::IntoElement::into_any_element(said(idea)),
        })
    }

    fn leave(&self, cx: &mut Context<Self>) -> Button {
        Button::new("wt-hall-leave", t!("watchTogether:hallLeave"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Large)
            .disabled(self.seat.read(cx).busy)
            .title(t!("watchTogether:leaveGroup"))
            .on_click(cx.listener(|page, _, _, cx| {
                let seat = page.seat.clone();
                seat.update(cx, |seat, cx| seat.ask(WatchTogetherIntent::SessionLeave, cx));
            }))
    }

    /// Chercher ailleurs : l'accueil. Ce qu'on y choisit revient ici, ou part pour tous.
    fn elsewhere(label: String) -> Button {
        Button::new("wt-hall-change", label)
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Large)
            .on_click(|_, _, cx: &mut App| route::navigate("/", cx))
    }

    pub(super) fn about(
        &self,
        view: &WtSessionView,
        room: &WtRoomState,
        alone: bool,
        (wide, tall): (Pixels, Pixels),
        cx: &mut Context<Self>,
    ) -> Div {
        match choice::shown(view) {
            Some(_) => self.programme(view, room, alone, (wide, terse(tall)), cx),
            None => self.asks(alone, view.waiting_hidden, wide, cx),
        }
    }

    /// Rien au programme : que regarde-t-on ?
    fn asks(&self, alone: bool, hidden: bool, wide: Pixels, cx: &mut Context<Self>) -> Div {
        let hint = if hidden {
            t!("watchTogether:hallWaitingHidden")
        } else if alone {
            t!("watchTogether:hallAskAlone")
        } else {
            t!("watchTogether:hallAskTogether")
        };
        // Seul, la garde ramène le titre dans la salle ; à deux, il part pour tous.
        let take = |item_id: String| {
            move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut App| {
                route::navigate(Route::from(format!("/watch/{item_id}")), cx);
            }
        };
        let tiles = self.tiles(wide, cx, take);
        div()
            .child(
                title(t!("watchTogether:hallAsk"), TitleSize::D1)
                    .max_width(wide)
                    .lines(1),
            )
            .child(lead(hint))
            .children(tiles.map(|tiles| tiles.mt(px(18.0))))
            .child(
                div()
                    .mt(px(18.0))
                    .flex()
                    .flex_wrap()
                    .gap(px(10.0))
                    .child(Self::elsewhere(t!("watchTogether:hallBrowse")))
                    .child(self.leave(cx)),
            )
            .children(affinity::hall_entry(cx))
    }

    /// Le titre au programme et les gestes de la salle ; dans une fenêtre basse, ils passent avant ce qu'on en dit.
    fn programme(
        &self,
        view: &WtSessionView,
        room: &WtRoomState,
        alone: bool,
        (wide, (lines, low)): (Pixels, (usize, bool)),
        cx: &mut Context<Self>,
    ) -> Div {
        let program = self.program.get();
        let name = program.map_or_else(|| "…".to_owned(), |program| program.title.clone());
        let line = program.filter(|program| !program.line.is_empty()).map(|program| {
            div()
                .mt(px(10.0))
                .text_size(px(15.0))
                .font_weight(theme::WEIGHT_MEDIUM)
                .text_color(theme::palette().text_secondary)
                .child(program.line.clone())
        });
        // En direct, Jellyfin ne dit pas si quelqu'un regarde : ouvrir le titre d'ici le (re)lance pour tous, là où
        // le groupe en est.
        let direct = view.transport == Some(WtTransport::Syncplay);
        let playing = choice::live(room) && view.waiting_item_id.is_none();
        let said = match (playing, alone && view.may_invite) {
            (false, true) => t!("watchTogether:hallWaitingAlone"),
            (false, false) => t!("watchTogether:hallWaiting"),
            (true, true) => t!("watchTogether:roomAlone"),
            (true, false) => t!("watchTogether:hallHint"),
        };
        let start = if playing && !direct {
            Button::new("wt-hall-rejoin", t!("watchTogether:hallRejoin")).on_click(cx.listener(|page, _, _, cx| {
                let seat = page.seat.clone();
                seat.update(cx, |seat, cx| seat.ask(WatchTogetherIntent::SessionJoinPlayback, cx));
            }))
        } else {
            let label = if alone {
                t!("watchTogether:startPlayback")
            } else {
                t!("watchTogether:hallStart")
            };
            Button::new("wt-hall-start", label)
                .disabled(self.seat.read(cx).busy)
                .on_click(cx.listener(|page, _, _, cx| page.seat.clone().update(cx, |seat, cx| seat.launch(cx))))
        };
        let acts = div()
            .mt(px(18.0))
            .flex()
            .flex_wrap()
            .gap(px(10.0))
            .child(
                start
                    .variant(ButtonVariant::Play)
                    .size(ButtonSize::Large)
                    .icon(Icon::PlayFill),
            )
            .child(Self::elsewhere(t!("watchTogether:hallChange")))
            .child(self.leave(cx));
        let heading = title(name.clone(), TitleSize::D1).max_width(wide).lines(lines);
        div()
            .child(
                film_title(
                    "wt-hall",
                    name,
                    program.and_then(|program| program.logo.as_deref()),
                    heading,
                )
                .like(TitleSize::D1)
                .lines(lines)
                .room(wide),
            )
            .children(line)
            .children((!low).then(|| lead(said.clone())))
            .child(acts)
            .children(low.then(|| lead(said).mt(px(14.0))))
            .children(affinity::hall_entry(cx))
    }
}
