//! La scène du banc : le lecteur, sa place plein cadre, un écran d'attente OPAQUE jusqu'à la
//! première image (le trou ne s'ouvre qu'alors), et un bandeau témoin peint PAR-DESSUS la vidéo.
use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder, px,
    rgb, rgba,
};
use tentacle_gpui_player::contract::PlayerNotice;
use tentacle_gpui_player::video::{Player, video_slot};

pub struct BenchStage {
    pub player: Entity<Player>,
    /// Les avis reçus, datés depuis le dernier `load` (ms).
    pub notices: Vec<(f64, PlayerNotice)>,
    pub loaded_at: Option<std::time::Instant>,
}

impl BenchStage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let player = cx.new(|cx| Player::new(window, cx));
        cx.observe(&player, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&player, |this: &mut Self, _, notice: &PlayerNotice, _| {
            let at = this
                .loaded_at
                .map(|t| t.elapsed().as_secs_f64() * 1000.0)
                .unwrap_or(0.0);
            this.notices.push((at, notice.clone()));
        })
        .detach();
        Self {
            player,
            notices: Vec::new(),
            loaded_at: None,
        }
    }

    /// Le lecteur renaît : la fenêtre du banc naît à l'échelle 1, celle de son écran ne lui est
    /// dite qu'après — l'app, elle, crée son lecteur bien plus tard, à la bonne échelle.
    #[cfg(target_os = "linux")]
    pub fn renew_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        *self = Self::new(window, cx);
    }

    pub fn notice_at(&self, wanted: impl Fn(&PlayerNotice) -> bool) -> Option<f64> {
        self.notices.iter().find(|(_, n)| wanted(n)).map(|(at, _)| *at)
    }
}

impl Render for BenchStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.player.read(cx).state().clone();
        let position = state.position_seconds.unwrap_or(0.0);
        // La vidéo PEINTE en carte PiP (X11) : la place de la scène se retire (dans l'app, la page du
        // lecteur est quittée), la carte la peint — par les calques de racine, comme la coquille.
        let in_card = state.pip_active && self.player.read(cx).diagnostics()["renderer"].is_object();
        div()
            .size_full()
            .relative()
            // L'attente : opaque tant que la première image n'est pas là (jamais l'image d'avant).
            .when(!state.started, |d| d.bg(rgb(0x0d0b13)))
            .when(!in_card, |d| {
                d.child(div().absolute().inset_0().child(video_slot(self.player.clone())))
            })
            .child(
                div()
                    .absolute()
                    .left(px(24.0))
                    .right(px(24.0))
                    .bottom(px(24.0))
                    .h(px(56.0))
                    .rounded(px(28.0))
                    .bg(rgba(0x12121abd))
                    .flex()
                    .items_center()
                    .px(px(24.0))
                    .text_color(rgb(0xffffff))
                    .child(format!("banc du lecteur — {position:.1} s — {:?}", state.phase)),
            )
            .children(tentacle_gpui_kit::layers::render(window, cx))
    }
}
