//! LE FIL : ce qui se dit (`entries.rs`, `row.rs`), l'heure et la marque des messages nouveaux, ce qui attend en
//! bas ; puis, sous lui, qui écrit ou pourquoi un envoi patiente. Le même dans la salle, dans le lecteur et partout
//! ailleurs ; seuls changent son habit et sa largeur.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{
    Animation, AnimationExt, AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, pulsating_between, px,
};
use tentacle_client::ChatView;
use tentacle_gpui_kit::{Icon, bench, device, icon, t, theme};

use super::super::face_of;
use super::entries::{Entry, Said, entries};
use super::words::typing_text;
use super::{Chat, Skin, row};

/// Un GIF joue ce temps-là à son arrivée ; ensuite, sous le pointeur.
const GIF_PLAYS_MS: f64 = 8_000.0;

/// L'heure de l'appareil (ms).
pub(super) fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64() * 1000.0)
}

/// La montée d'une bulle qui arrive ; mouvement réduit : le fondu seul.
fn arrives(line: Div, key: &str) -> AnyElement {
    let rise = if device::reduced_motion() { 0.0 } else { 14.0 };
    line.with_animation(
        gpui::ElementId::Name(format!("wt-row-{key}").into()),
        Animation::new(theme::DURATION_BASE).with_easing(theme::ease_out()),
        move |line, t| line.opacity(t).top(px(rise * (1.0 - t))),
    )
    .into_any_element()
}

impl Chat {
    /// Ce qui se dit dans une entrée du fil ; sa clé stable.
    fn said(
        &self,
        entry: &Entry,
        view: &ChatView,
        room: Pixels,
        skin: &Skin,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (String, String, AnyElement) {
        let moments = self.moments.list();
        match &entry.said {
            Said::Row(rank) => {
                let row = &view.rows[*rank];
                let body = row::bubble(&row.message.text, row.emoji_only, entry, &row.message.id, skin);
                (row.message.id.clone(), row.message.username.clone(), body)
            }
            Said::Reactions(ranks) => {
                let first = &moments[ranks[0]];
                (
                    format!("moment-{}", first.key),
                    first.username.clone(),
                    row::reactions(ranks, moments, skin),
                )
            }
            Said::Gif(rank) => {
                let moment = &moments[*rank];
                let key = moment.key;
                let plays = now_ms() - moment.at < GIF_PLAYS_MS || self.gif_under == Some(key);
                let body = div()
                    .id(SharedString::from(format!("wt-gif-at-{key}")))
                    .on_hover(cx.listener(move |chat, over: &bool, _, cx| {
                        chat.gif_under = over.then_some(key);
                        cx.notify();
                    }))
                    .child(row::gif(
                        moment,
                        plays && !device::reduced_motion(),
                        room,
                        skin,
                        window,
                        cx,
                    ));
                (
                    format!("moment-{key}"),
                    moment.username.clone(),
                    body.into_any_element(),
                )
            }
        }
    }

    /// Le fil, dans une boîte qui défile et prend la hauteur de son parent.
    pub(super) fn messages(
        &mut self,
        view: &ChatView,
        room: Pixels,
        skin: &Skin,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let entries = entries(view, self.moments.list());
        let opening = self.thread_follows(entries.len(), entries.last().is_some_and(|last| last.is_self), window);
        if entries.is_empty() {
            return div().flex_1().min_h_0().child(self.quiet(skin, cx));
        }
        // Les lignes dans UNE boîte : GPUI mesure ce qui défile du haut du premier enfant, et la marge de la
        // première ligne manquerait au bas du fil.
        // Peu de messages : ils sont en bas, près de la saisie.
        let mut lines = div().min_h_full().flex().flex_col().justify_end().pb(px(6.0));
        for entry in &entries {
            let (key, name, body) = self.said(entry, view, room, skin, window, cx);
            let row = match &entry.said {
                Said::Row(rank) => view.rows.get(*rank),
                _ => None,
            };
            if entry.timed {
                lines = lines.child(self.whole(&format!("at-{key}"), row::hour(entry.at, skin), cx));
            }
            if row.is_some_and(|row| view.first_unread_id.as_deref() == Some(row.message.id.as_str())) {
                lines = lines.child(row::unread_mark(t!("watchTogether:chatNewDivider"), skin));
            }
            let line = match row.filter(|row| row.is_admin) {
                Some(row) => div()
                    .relative()
                    .child(super::admin_note::admin_note(&row.message, skin)),
                None => row::line(entry, face_of(&entry.user_id, &name, cx), &name, body, room, skin),
            };
            // Seul ce qui arrive SOUS LES YEUX monte : à l'ouverture, le fil est déjà là.
            let fresh = !opening && !self.known.contains(&key);
            let line = if fresh || self.risen.contains(&key) {
                self.risen.insert(key.clone());
                arrives(line, &key)
            } else {
                line.into_any_element()
            };
            lines = lines.child(self.whole(&key, line, cx));
            self.known.insert(key);
        }
        let list = div()
            .id("wt-chat-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .on_scroll(cx.listener(|chat, _, _, cx| chat.thread_wheeled(cx)))
            .child(lines);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(list)
            .children(self.jump(skin, cx))
    }

    /// Ce qui est arrivé pendant qu'on relisait : un clic y descend.
    fn jump(&self, skin: &Skin, cx: &mut Context<Self>) -> Option<AnyElement> {
        let behind = self.follow.behind;
        if behind == 0 {
            return None;
        }
        let pill = div()
            .id("wt-chat-jump")
            .children(bench::probe("wt-chat-jump"))
            .h(px(32.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .rounded(theme::RADIUS_PILL)
            .pl(px(10.0))
            .pr(px(14.0))
            .bg(skin.mine_fill())
            .text_color(skin.mine_ink())
            .text_size(px(12.5))
            .font_weight(theme::WEIGHT_650)
            .shadow(skin.edge())
            .cursor_pointer()
            .child(icon(Icon::ArrowDown, px(13.0), skin.mine_ink()))
            .child(t!("watchTogether:chatJump", count = behind))
            .on_click(cx.listener(|chat, _, _, cx| chat.go_down(cx)));
        let placed = div()
            .absolute()
            .bottom(px(8.0))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(pill)
            .with_animation(
                "wt-chat-jump-in",
                Animation::new(theme::DURATION_FAST).with_easing(theme::ease_out()),
                |pill, t| pill.opacity(t).bottom(px(8.0 * t)),
            );
        Some(placed.into_any_element())
    }

    /// Sous le fil : le débit refusé, ce qui attend de partir, qui écrit. Sa place est toujours tenue.
    pub(super) fn status(&self, view: &ChatView, skin: &Skin) -> Div {
        let writes = view.typing.as_ref().filter(|_| !self.refused && view.held == 0);
        let said = if self.refused {
            Some(t!("watchTogether:chatSlowDown"))
        } else if view.held > 0 {
            Some(t!("watchTogether:chatHeld", count = view.held))
        } else {
            writes.map(typing_text)
        };
        div()
            .flex_none()
            .h(px(24.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .text_size(px(12.5))
            .line_height(px(18.0))
            .text_color(skin.fg3)
            .when(writes.is_some(), |status| status.child(dots(skin)))
            .children(said.map(|said| div().min_w_0().truncate().child(said)))
    }
}

/// Quelqu'un écrit : trois points qui respirent l'un après l'autre.
fn dots(skin: &Skin) -> Div {
    let still = device::reduced_motion();
    let dot = |rank: usize| {
        let dot = div().size(px(5.0)).rounded(theme::RADIUS_PILL).bg(skin.fg2);
        if still {
            return dot.into_any_element();
        }
        let wave = pulsating_between(0.3, 1.0);
        dot.with_animation(
            ("wt-typing-dot", rank),
            Animation::new(Duration::from_millis(1_200)).repeat(),
            move |dot, t| dot.opacity(wave((t + 1.0 - rank as f32 * 0.16).fract())),
        )
        .into_any_element()
    };
    div()
        .flex_none()
        .h(px(18.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(3.0))
        .rounded(theme::RADIUS_PILL)
        .bg(skin.bubble)
        .children((0..3).map(dot))
}
