//! La scène de l'épreuve « aperçu » : une page OPAQUE, deux rangées de deux cartes qui défilent
//! (décalage posé par l'épreuve), et l'aperçu peint DANS le cadre de la carte active, sous un
//! bouton témoin (un calque de la carte par-dessus la vidéo).
use gpui::{
    Context, Corners, Entity, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder, px, rgb,
    size,
};
use tentacle_gpui_player::preview::{self, PreviewEvent, PreviewPlayer, PreviewRequest, PreviewTicket};

pub const PAGE: u32 = 0x0d0b13;
pub const CARD: u32 = 0x2a2a35;
pub const CARD_W: f32 = 416.0;
pub const CARD_H: f32 = 234.0;
pub const CARD_GAP: f32 = 44.0;
pub const ROW_X: f32 = 40.0;
pub const ROW_Y: f32 = 60.0;
pub const RADIUS: f32 = 12.0;

pub struct PreviewBench {
    pub player: Entity<PreviewPlayer>,
    /// La carte qui tient l'aperçu, et son ticket.
    pub active: Option<(usize, PreviewTicket)>,
    /// Le défilement de la rangée, en points.
    pub offset: f32,
    /// Les avis reçus, datés depuis la dernière demande (ms).
    pub events: Vec<(f64, PreviewEvent)>,
    pub asked_at: Option<std::time::Instant>,
}

impl PreviewBench {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let player = preview::player(cx);
        cx.observe(&player, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&player, |this: &mut Self, _, event: &PreviewEvent, _| {
            let at = this.asked_at.map(|t| t.elapsed().as_secs_f64() * 1000.0).unwrap_or(0.0);
            this.events.push((at, *event));
        })
        .detach();
        Self {
            player,
            active: None,
            offset: 0.0,
            events: Vec::new(),
            asked_at: None,
        }
    }

    /// La carte `index` demande l'aperçu de `url`.
    pub fn ask(&mut self, index: usize, url: String, window: &Window, cx: &mut Context<Self>) -> PreviewTicket {
        self.asked_at = Some(std::time::Instant::now());
        let request = PreviewRequest {
            url,
            headers: Vec::new(),
            start_seconds: 0.0,
            muted: true,
            volume: 1.0,
            size: size(px(CARD_W), px(CARD_H)),
            corners: Corners::all(px(RADIUS)),
            crop: 1.0,
        };
        let ticket = self.player.update(cx, |p, cx| p.request(request, window, cx));
        self.active = Some((index, ticket));
        cx.notify();
        ticket
    }

    pub fn first_frame_at(&self, ticket: PreviewTicket) -> Option<f64> {
        self.events
            .iter()
            .find(|(_, e)| *e == PreviewEvent::FirstFrame { ticket })
            .map(|(at, _)| *at)
    }

    /// L'origine de la carte `index`, en points (repère de la fenêtre) : deux rangées de deux.
    pub fn card_origin(&self, index: usize) -> (f32, f32) {
        let (column, row) = ((index % 2) as f32, (index / 2) as f32);
        (
            ROW_X + column * (CARD_W + CARD_GAP) - self.offset,
            ROW_Y + row * (CARD_H + CARD_GAP),
        )
    }
}

impl Render for PreviewBench {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.active.map(|(index, _)| index);
        let player = self.player.clone();
        div().size_full().relative().bg(rgb(PAGE)).children((0..4).map(|index| {
            let (x, y) = self.card_origin(index);
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(CARD_W))
                .h(px(CARD_H))
                .rounded(px(RADIUS))
                .bg(rgb(CARD))
                .when(active == Some(index), |card| {
                    card.child(div().absolute().inset_0().child(player.clone())).child(
                        // Un calque de la carte PAR-DESSUS la vidéo (le bouton du son de la mini-carte).
                        div()
                            .absolute()
                            .top(px(10.0))
                            .right(px(10.0))
                            .size(px(28.0))
                            .rounded(px(14.0))
                            .bg(rgb(0xff2d78)),
                    )
                })
        }))
    }
}
