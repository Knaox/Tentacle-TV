//! Le dessin de « Connecter un téléphone » (`invite`) : le QR code et, à côté, les six chiffres à taper et le temps
//! qui leur reste ; puis la confirmation, puis le résultat. La place du QR code est tenue pendant qu'il arrive.
use std::time::Instant;

use gpui::{Context, Div, IntoElement, ParentElement, Pixels, Render, Styled, Window, div, prelude::*, px};
use tentacle_client::{RAPID_QR_QUIET_ZONE, RapidInvite, RapidRequest};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::{bench, t, theme};

use super::cells::{Mood, cells};
use super::confirm::{Words, confirm};
use super::invite::{InvitePanel, Step};
use super::outcome::{Verdict, done, refused};
use super::view::room;
use crate::connect::rapid_code::qr;

/// Le côté du QR code, marge comprise, au plus près par-dessous ; il se vise à un bras de l'écran.
const SIDE: f32 = 300.0;
/// Dans une fenêtre basse (600 points, la plus petite), il tient encore sous les trois temps : coupé, il ne se lit pas.
const SHORT_SIDE: f32 = 240.0;
const SHORT_WINDOW: f32 = 680.0;
const GAP: f32 = 34.0;
/// Sous cette largeur, les cases passent sous le QR code.
const BESIDE: f32 = 300.0;

/// La place du QR code dans une fenêtre de cette hauteur. PUR.
fn side(window_height: f32) -> f32 {
    if window_height < SHORT_WINDOW { SHORT_SIDE } else { SIDE }
}

/// Le côté d'un module, en points entiers : un module coupé par un pixel se lit mal. PUR.
fn module(size: u16, side: f32) -> f32 {
    (side / f32::from(size + 2 * RAPID_QR_QUIET_ZONE)).floor().max(3.0)
}

/// « 2:07 ». PUR.
fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn line(text: String, ink: gpui::Rgba) -> Div {
    div()
        .text_size(px(16.0))
        .line_height(px(24.0))
        .text_color(ink)
        .child(text)
}

impl InvitePanel {
    fn shown(&self, invite: &RapidInvite, until: Instant, width: Pixels, window: &Window) -> Div {
        let p = theme::palette();
        let left = until.saturating_duration_since(Instant::now()).as_secs();
        let edge = side(window.viewport_size().height.into());
        let free = width - px(edge + GAP);
        let beside = invite.qr.is_some() && free >= px(BESIDE);
        let hint = if invite.qr.is_some() {
            t!("quickConnect:invite.orType")
        } else {
            t!("quickConnect:invite.codeOnly")
        };
        let code = div()
            .relative()
            .children(bench::probe("invite-code"))
            .flex()
            .child(cells(
                &invite.code,
                invite.code.len(),
                Mood::Shown,
                if beside { free } else { width },
                window.viewport_size().width,
            ));
        let words = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(line(hint, p.text_secondary))
            .child(code)
            .child(line(t!("quickConnect:expiresIn", time = clock(left)), p.text_tertiary));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(GAP))
            .children(invite.qr.as_ref().map(|matrix| {
                div()
                    .relative()
                    .children(bench::probe("invite-qr"))
                    .flex_none()
                    .child(qr(matrix, module(matrix.size, edge)))
            }))
            .child(words)
    }

    fn question(
        &self,
        request: &RapidRequest,
        said: Option<&String>,
        busy: bool,
        width: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let words = Words {
            above: t!("quickConnect:invite.askedHint"),
            title: t!("quickConnect:invite.asked", name = request.device_name),
            remote: t!("quickConnect:invite.remoteWarning"),
        };
        let connect = Button::new("invite-connect", t!("quickConnect:connect"))
            .variant(ButtonVariant::Solid)
            .size(ButtonSize::Large)
            .disabled(busy)
            .on_click(cx.listener(|panel, _, _, cx| panel.answer(true, cx)));
        let deny = Button::new("invite-deny", t!("quickConnect:deny"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Large)
            .disabled(busy)
            .on_click(cx.listener(|panel, _, _, cx| panel.answer(false, cx)));
        let foot = div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .children(said.cloned().map(refused))
            .child(div().flex().flex_wrap().gap(px(12.0)).child(connect).child(deny));
        confirm(request, words, width, foot)
    }

    fn over(&self, said: &str, hint: &str, width: Pixels, height: f32, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        div()
            .min_h(px(height))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(10.0))
            .p(px(26.0))
            .rounded(px(24.0))
            .bg(p.fill_subtle)
            .child(
                title(said.to_owned(), TitleSize::D2)
                    .max_width(width - px(52.0))
                    .lines(2),
            )
            .when(!hint.is_empty(), |card| {
                card.child(line(hint.to_owned(), p.text_secondary))
            })
            .child(
                div().mt(px(10.0)).flex().child(
                    Button::new("invite-new", t!("quickConnect:newCode"))
                        .variant(ButtonVariant::Solid)
                        .size(ButtonSize::Large)
                        .on_click(cx.listener(|panel, _, _, cx| panel.open(cx))),
                ),
            )
    }

    fn result(&self, connected: Option<&String>, width: Pixels, cx: &mut Context<Self>) -> Div {
        let (verdict, said, after) = match connected {
            Some(name) if name.is_empty() => (
                Verdict::Connected,
                t!("quickConnect:approvedUnnamed"),
                t!("mue:connect.doneHint"),
            ),
            Some(name) => (
                Verdict::Connected,
                t!("quickConnect:approved", name = name),
                t!("mue:connect.doneHint"),
            ),
            None => (Verdict::Denied, t!("quickConnect:denied"), t!("mue:connect.deniedHint")),
        };
        let again = Button::new("invite-again", t!("mue:connect.again"))
            .variant(ButtonVariant::Soft)
            .on_click(cx.listener(|panel, _, _, cx| panel.open(cx)));
        done(verdict, said, after, width, again.into_any_element())
    }
}

impl Render for InvitePanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = room(window);
        let height = side(window.viewport_size().height.into());
        match self.step.clone() {
            // Une demi-seconde d'attente au plus : la place est tenue, rien ne saute.
            Step::Opening => div().h(px(height)),
            Step::Shown { invite, until } => self.shown(&invite, until, width, window),
            Step::Asked { request, said } => self.question(&request, said.as_ref(), false, width, cx),
            Step::Answering(request) => self.question(&request, None, true, width, cx),
            Step::Over { said, hint } => self.over(&said, &hint, width, height, cx),
            Step::Done { connected } => self.result(connected.as_ref(), width, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SHORT_SIDE, SIDE, clock, module, side};

    #[test]
    fn the_modules_are_whole_points_and_the_code_keeps_its_room() {
        for size in [45_u16, 49, 53, 57, 61, 65] {
            for room in [SIDE, SHORT_SIDE] {
                let drawn = module(size, room) * f32::from(size + 8);
                assert!(drawn <= room && drawn > room * 0.75, "{size} : {drawn} dans {room}");
                assert!(module(size, room).fract().abs() < f32::EPSILON);
            }
        }
    }

    #[test]
    fn a_short_window_gets_a_smaller_code_rather_than_a_cut_one() {
        // 344 points au-dessus du QR code, dans la plus petite fenêtre (960 × 600).
        assert!(344.0 + side(600.0) < 600.0);
        assert!((side(900.0) - SIDE).abs() < f32::EPSILON);
    }

    #[test]
    fn the_time_left_reads_as_a_clock() {
        assert_eq!(
            (clock(179), clock(60), clock(7), clock(0)),
            ("2:59".into(), "1:00".into(), "0:07".into(), "0:00".into())
        );
    }
}
