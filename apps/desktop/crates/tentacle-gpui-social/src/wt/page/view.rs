//! LE DESSIN de la salle ouverte : la salle, puis le titre et ses gestes à gauche, la discussion à droite.
use gpui::{
    AnyElement, App, Context, Div, IntoElement, ParentElement, Pixels, Render, StatefulInteractiveElement, Styled,
    Window, div, prelude::*, px,
};
use tentacle_client::{WatchTogetherIntent, WtRoomState, WtSessionView, WtTransport};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::title_logo::film_title;
use tentacle_gpui_kit::{Icon, bench, page, route, t, theme};

use super::super::hall::{Inks, Screen, hall, plan, seat};
use super::super::{invite_sheet, rows};
use super::HallPage;
use super::who::{Place, places};

/// La place de la discussion à côté du titre ; plus étroit, elle passe dessous.
const SIDE_BY_SIDE: f32 = 860.0;

/// Au-dessus de la salle (la marge de la page) et sous elle (l'écart).
pub(super) const ABOVE: f32 = 70.0 + 26.0;
/// La hauteur du titre, de ses deux lignes et de ses gestes.
pub(super) const ABOUT: f32 = 262.0;

/// Quelqu'un lit-il déjà le titre de la salle ?
fn live(room: &WtRoomState) -> bool {
    room.members.iter().any(|member| member.in_playback) || !room.waiting_for_user_ids.is_empty()
}

/// Un paragraphe sous un titre.
pub(super) fn lead(said: String) -> Div {
    div()
        .mt(px(8.0))
        .max_w(px(520.0))
        .text_size(px(16.0))
        .line_height(px(24.0))
        .text_color(theme::palette().text_secondary)
        .child(said)
}

impl HallPage {
    fn screen(&self) -> Screen {
        match (self.program.get(), &self.program_id) {
            (_, None) => Screen::Off(t!("watchTogether:roomNoItem")),
            (Some(program), _) => match (&program.backdrop, &program.poster) {
                (Some(url), _) => Screen::Backdrop(url.clone()),
                (None, Some(url)) => Screen::Poster(url.clone()),
                (None, None) => Screen::Off(String::new()),
            },
            (None, Some(_)) => Screen::Off(String::new()),
        }
    }

    fn seat_of(&self, place: Place, width: f32, inks: &Inks) -> AnyElement {
        let kick = place.can_kick.then(|| {
            let (session, user_id) = (self.seat.clone(), place.id.clone());
            let kick = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                let intent = WatchTogetherIntent::SessionKick {
                    user_id: user_id.clone(),
                };
                session.update(cx, |session, cx| session.ask(intent, cx));
            };
            Box::new(kick) as _
        });
        let who = seat::Seated {
            ring: rows::ring(place.status),
            id: place.id,
            name: place.name,
            state: place.state,
            face: place.face,
            faded: place.away,
            kick,
        };
        seat::seat(who, width, inks)
    }

    /// La salle ouverte.
    fn open_room(
        &self,
        view: &WtSessionView,
        room: &WtRoomState,
        wide: Pixels,
        tall: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let inks = Inks::now();
        let people = places(view);
        let alone = people.len() == 1;
        let seats = people.len() + usize::from(view.may_invite);
        let plan = plan(seats, f32::from(wide), f32::from(tall) - ABOVE - ABOUT);
        let hall = hall(self.screen(), seats, wide, plan, &inks, |rank, width| {
            match people.get(rank) {
                Some(place) => self.seat_of(place.clone(), width, &inks),
                None => {
                    let session = self.seat.clone();
                    let open = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                        invite_sheet::open(session.clone(), cx);
                    };
                    seat::invite(width, &inks, Box::new(open))
                }
            }
        });
        let beside = wide >= px(SIDE_BY_SIDE);
        let row = div().mt(px(26.0)).flex().gap(px(44.0));
        let part = |part: Div, grow: f32| {
            let mut part = part.min_w_0();
            part.style().flex_grow = Some(grow);
            part.style().flex_basis = Some(px(0.0).into());
            part
        };
        let talk: AnyElement = match &self.talk {
            Some(talk) => {
                // Le fil prend ce qui reste sous la salle : sa saisie se voit sans défiler.
                let left = f32::from(tall) - ABOVE - plan.height - if beside { 0.0 } else { ABOUT };
                talk.update(cx, |talk, cx| talk.fit(left - 22.0, cx));
                talk.clone().into_any_element()
            }
            None => super::super::rows_note(t!("watchTogether:direct.noChatHint")).into_any_element(),
        };
        let about = self.about(
            view,
            room,
            alone,
            if beside { (wide - px(44.0)) * 0.6 } else { wide },
            cx,
        );
        div().child(hall).child(if beside {
            row.items_start()
                .child(part(about, 1.6))
                .child(part(div().child(talk), 1.0))
        } else {
            row.flex_col().child(about).child(div().w_full().child(talk))
        })
    }

    /// Le titre au programme et les gestes de la salle.
    fn about(
        &self,
        view: &WtSessionView,
        room: &WtRoomState,
        alone: bool,
        wide: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let program = self.program.get();
        let name = match (program, &room.item_id) {
            (Some(program), Some(_)) => program.title.clone(),
            (None, Some(_)) => "…".to_owned(),
            (_, None) => t!("watchTogether:hallNoProgram"),
        };
        let logo = program
            .filter(|_| room.item_id.is_some())
            .and_then(|program| program.logo.as_deref());
        let line = program
            .filter(|program| room.item_id.is_some() && !program.line.is_empty())
            .map(|program| {
                div()
                    .mt(px(10.0))
                    .text_size(px(15.0))
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .child(program.line.clone())
            });
        let said = if alone && view.may_invite {
            t!("watchTogether:roomAlone")
        } else {
            t!("watchTogether:hallHint")
        };
        let mut acts = div().mt(px(18.0)).flex().flex_wrap().gap(px(10.0));
        if let Some(item_id) = room.item_id.clone() {
            // En direct, Jellyfin ne dit pas si quelqu'un regarde : ouvrir le titre d'ici le (re)lance pour tous,
            // là où le groupe en est.
            let direct = view.transport == Some(WtTransport::Syncplay);
            acts = acts.child(if live(room) && !direct {
                Button::new("wt-hall-rejoin", t!("watchTogether:hallRejoin"))
                    .variant(ButtonVariant::Play)
                    .size(ButtonSize::Large)
                    .icon(Icon::PlayFill)
                    .on_click(cx.listener(|page, _, _, cx| {
                        let seat = page.seat.clone();
                        seat.update(cx, |seat, cx| seat.ask(WatchTogetherIntent::SessionJoinPlayback, cx));
                    }))
            } else {
                Button::new("wt-hall-start", t!("watchTogether:hallStart"))
                    .variant(ButtonVariant::Play)
                    .size(ButtonSize::Large)
                    .icon(Icon::PlayFill)
                    .on_click(move |_, _, cx: &mut App| route::navigate(format!("/watch/{item_id}").as_str(), cx))
            });
        }
        let choose = if room.item_id.is_some() {
            Button::new("wt-hall-change", t!("watchTogether:hallChange")).variant(ButtonVariant::Soft)
        } else {
            Button::new("wt-hall-change", t!("watchTogether:hallChoose")).variant(ButtonVariant::Play)
        };
        acts = acts
            .child(
                choose
                    .size(ButtonSize::Large)
                    // Lancer un titre le met au programme de tous : on va le choisir.
                    .on_click(|_, _, cx: &mut App| route::navigate("/", cx)),
            )
            .child(
                Button::new("wt-hall-leave", t!("watchTogether:hallLeave"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Large)
                    .disabled(self.seat.read(cx).busy)
                    .title(t!("watchTogether:leaveGroup"))
                    .on_click(cx.listener(|page, _, _, cx| {
                        let seat = page.seat.clone();
                        seat.update(cx, |seat, cx| seat.ask(WatchTogetherIntent::SessionLeave, cx));
                    })),
            );
        div()
            .child(
                film_title(
                    "wt-hall",
                    name.clone(),
                    logo,
                    title(name, TitleSize::D1).max_width(wide).lines(2),
                )
                .like(TitleSize::D1)
                .room(wide),
            )
            .children(line)
            .child(lead(said))
            .child(acts)
            .children(super::super::affinity::hall_entry(cx))
    }
}

impl Render for HallPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tall = page::height(window);
        let wide = page::width(window) - page::PAD_LEFT - page::PAD_RIGHT;
        let view = self.seat.read(cx).view.clone();
        let decor = self
            .program
            .get()
            .and_then(|p| p.backdrop.clone().or_else(|| p.poster.clone()));
        if view.as_ref().is_some_and(|view| view.room.is_some()) && decor.is_some() {
            theme::film::show(decor.as_deref(), cx);
        } else {
            theme::film::clear(cx);
        }
        let content = match &view {
            Some(view) => {
                let body = match &view.room {
                    Some(room) => self.open_room(view, room, wide, tall, cx),
                    None => self.closed(view, wide, tall, cx),
                };
                div().children(self.invites(view, cx)).child(body)
            }
            None => div(),
        };
        div()
            .id("wt-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(bench::probe("wt.page"))
            .child(
                content
                    .pt(page::TOP)
                    .pb(px(110.0))
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT),
            )
    }
}
