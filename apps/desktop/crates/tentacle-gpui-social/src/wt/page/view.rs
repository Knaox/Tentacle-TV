//! LE DESSIN de la salle ouverte : la salle, puis le titre et ses gestes à gauche, la discussion à droite.
use gpui::{
    AnyElement, App, Context, Div, IntoElement, ParentElement, Pixels, Render, StatefulInteractiveElement, Styled,
    Window, div, prelude::*, px,
};
use tentacle_client::{WatchTogetherIntent, WtRoomState, WtSessionView};
use tentacle_gpui_kit::components::TitleSize;
use tentacle_gpui_kit::{bench, page, t, theme};

use super::super::hall::{Inks, Screen, hall, plan, plan_for_acts, seat};
use super::super::{invite_sheet, rows};
use super::who::{Place, places};
use super::{HallPage, guests};

/// La place de la discussion à côté du titre ; plus étroit, elle passe dessous.
const SIDE_BY_SIDE: f32 = 860.0;

/// Au-dessus de la salle (la marge de la page) et sous elle (l'écart).
pub(super) const ABOVE: f32 = 70.0 + 26.0;
/// La hauteur du titre, de ses deux lignes et de ses gestes ; avec les idées à la place, un peu plus.
pub(super) const ABOUT: f32 = 262.0;
pub(super) const ASKING: f32 = 316.0;
/// La discussion à côté du titre a au moins ça ; dessous, elle a sa hauteur à elle.
const TALK: f32 = 340.0;
const TALK_BELOW: f32 = 340.0;

/// Ce qu'une fenêtre haute de `tall` donne au titre choisi : ses lignes, et ce qu'on en dit SOUS les gestes. PUR.
pub(super) fn terse(tall: Pixels) -> (usize, bool) {
    (if tall < px(980.0) { 1 } else { 2 }, tall < px(720.0))
}

/// Du haut du titre choisi au pied de « Lancer pour tous », l'air dessous compris ; `line` : une ligne de titre.
fn acts(tall: Pixels, line: f32) -> f32 {
    let (lines, low) = terse(tall);
    let (facts, said, button, air) = (33.0, if low { 0.0 } else { 56.0 }, 18.0 + 52.0, 24.0);
    line * lines as f32 + facts + said + button + air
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
    pub(super) fn screen(&self) -> Screen {
        match (self.program.get(), &self.program_id) {
            (_, None) => self.idea_screen(),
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
        (wide, tall): (Pixels, Pixels),
        line: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let inks = Inks::now();
        let people = places(view);
        let alone = room.members.len() == 1;
        let guests = self.guests(view, guests::MOST.saturating_sub(people.len() - 1));
        let seats = people.len() + guests.len() + usize::from(view.may_invite);
        let beside = wide >= px(SIDE_BY_SIDE);
        let place = |below: f32| f32::from(tall) - ABOVE - below;
        let plan = if self.program_id.is_some() {
            // « Lancer pour tous » se voit d'emblée, et la discussion a de quoi se lire.
            let talk = if beside && self.talk.is_some() { TALK } else { 0.0 };
            plan_for_acts(seats, f32::from(wide), place(acts(tall, line).max(talk)))
        } else {
            plan(seats, f32::from(wide), place(ASKING))
        };
        let hall = hall(self.screen(), seats, wide, plan, &inks, |rank, width| {
            match people.get(rank) {
                Some(place) => self.seat_of(place.clone(), width, &inks),
                None if rank - people.len() < guests.len() => {
                    let guest = &guests[rank - people.len()];
                    let (user, act) = (&guest.user, self.beckons(&guest.user));
                    seat::beckon(&user.id, user.name.clone(), &guest.face, width, &inks, act)
                }
                None => {
                    let session = self.seat.clone();
                    let open = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                        invite_sheet::open(session.clone(), cx);
                    };
                    seat::invite(width, &inks, Box::new(open))
                }
            }
        });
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
                let room = if beside { place(plan.height) - 22.0 } else { TALK_BELOW };
                talk.update(cx, |talk, cx| talk.fit(room, cx));
                talk.clone().into_any_element()
            }
            None => super::super::rows_note(t!("watchTogether:direct.noChatHint")).into_any_element(),
        };
        let about = self.about(
            view,
            room,
            alone,
            (if beside { (wide - px(44.0)) * 0.6 } else { wide }, tall),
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
}

impl Render for HallPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tall = page::height(window);
        let wide = page::width(window) - page::PAD_LEFT - page::PAD_RIGHT;
        let line = f32::from(theme::title(TitleSize::D1, window).line_height);
        let view = self.seat.read(cx).view.clone();
        // Le titre au programme, sinon l'idée à l'écran : la salle prend ses couleurs.
        let shown = match &self.program_id {
            Some(_) => self.program.get(),
            None => self.idea().map(|idea| &idea.program),
        };
        let decor = shown.and_then(|p| p.backdrop.clone().or_else(|| p.poster.clone()));
        if decor.is_some() {
            theme::film::show(decor.as_deref(), cx);
        } else {
            theme::film::clear(cx);
        }
        let content = match &view {
            Some(view) => {
                let body = match &view.room {
                    Some(room) => self.open_room(view, room, (wide, tall), line, cx),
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
