//! La page « CONNEXION RAPIDE » (`32-jumeler`) : son nom, les trois temps (`steps`), le code en grandes cases, la
//! confirmation ou le résultat ; dessous, mes appareils (`mine_view`), puis, à part, les outils d'administration.
//!
//! Avec un serveur qui l'offre, le code est à la « Connexion rapide » (`rapid_view`) ; en direct, à celle de Jellyfin ;
//! sur un serveur d'avant, il ne connecte qu'une TV, et la page le dit.
use gpui::{Context, Div, IntoElement, ParentElement, Pixels, Render, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Segmented, TitleSize, panel, title};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, icon, page, t, theme};

use super::cells::{Mood, cells};
use super::outcome::{Verdict, done, refused};
use super::rapid::Step;
use super::steps::{At, Way, steps};
use super::{PairPage, Status};

/// `.narrow { max-width: 1180px }`, marges comprises.
const NARROW: f32 = 1180.0;

/// La place du contenu dans la page.
pub(super) fn room(window: &Window) -> Pixels {
    (page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(px(NARROW))
}

/// La phrase à côté d'un geste (`.s`).
pub(super) fn beside(text: String) -> Div {
    div()
        .flex_1()
        .min_w(px(220.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

impl PairPage {
    fn way(&self) -> Way {
        if self.direct {
            Way::Direct
        } else if self.invite.is_some() {
            Way::Invite
        } else if self.rapid.is_some() {
            Way::Rapid
        } else {
            Way::Tv
        }
    }

    fn at(&self, cx: &gpui::App) -> At {
        if let Some(invite) = &self.invite {
            return invite.read(cx).at();
        }
        let Some(rapid) = &self.rapid else {
            return if matches!(self.status, Status::Success(_)) {
                At::Done
            } else {
                At::Code
            };
        };
        match &rapid.read(cx).step {
            Step::Typing { .. } | Step::Looking => At::Code,
            Step::Confirm(_) | Step::Answering(_) => At::Confirm,
            Step::Done { .. } => At::Done,
        }
    }

    /// Le code qu'on tape dans la page même : Jellyfin en direct, ou la TV d'un serveur d'avant.
    fn code_entry(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let (submit, again, expire) = if self.direct {
            ("pairing:quick.submit", "mue:connect.again", "pairing:quick.expireNote")
        } else {
            ("mue:connect.submitTv", "mue:connect.againTv", "pairing:codeExpireNote")
        };
        let restart = |variant| {
            Button::new("pair.retry", t!(again))
                .variant(variant)
                .on_click(cx.listener(|page, _, _, cx| page.reset(cx)))
        };
        if let Status::Success(said) = &self.status {
            let after = if self.direct {
                String::new()
            } else {
                t!("mue:connect.doneHint")
            };
            let action = restart(ButtonVariant::Soft).into_any_element();
            return done(Verdict::Connected, said.clone(), after, room(window), action);
        }
        let (mood, error) = match &self.status {
            Status::Error(said) => (Mood::Wrong, Some(said.clone())),
            Status::Pairing => (Mood::Busy, None),
            _ => (Mood::Typing, None),
        };
        let label = if self.status == Status::Pairing {
            t!("quickConnect:approving")
        } else {
            t!(submit)
        };
        let button = if error.is_some() {
            Button::new("pair.retry", t!("common:retry")).on_click(cx.listener(|page, _, _, cx| page.reset(cx)))
        } else {
            Button::new("pair.submit", label)
                .disabled(self.code.len() != self.length() || self.status != Status::Idle)
                .on_click(cx.listener(|page, _, _, cx| page.submit(cx)))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(22.0))
            .child(cells(
                &self.code,
                self.length(),
                mood,
                room(window),
                window.viewport_size().width,
            ))
            .children(error.map(refused))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(14.0))
                    .child(button.variant(ButtonVariant::Solid).size(ButtonSize::Large))
                    .child(beside(t!(expire))),
            )
    }

    /// Les deux sens, quand ce serveur sait inviter ; sinon rien : la page d'avant.
    fn ways(&self, cx: &mut Context<Self>) -> Option<Div> {
        let offered = self.rapid.as_ref().is_some_and(|rapid| rapid.read(cx).entry.invite);
        let page = cx.entity().downgrade();
        let ways = Segmented::new("pair.ways")
            .option("type", t!("quickConnect:invite.typeWay"))
            .option("show", t!("quickConnect:invite.showWay"))
            .selected(if self.invite.is_some() { "show" } else { "type" })
            .on_select(move |way, window, cx| {
                page.update(cx, |page, cx| page.show_code(way == "show", window, cx))
                    .ok();
            });
        offered.then(|| {
            let mark = tentacle_gpui_kit::bench::probe("pair.ways");
            div().flex().child(div().relative().children(mark).child(ways))
        })
    }

    /// Ce qui prend le code, ou pourquoi rien ne le prend.
    fn main(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        if let Some(invite) = self.invite.clone() {
            return div().child(invite);
        }
        if let Some(rapid) = self.rapid.clone() {
            return div().child(rapid);
        }
        // Rien à taper tant qu'on ne sait pas comment ce serveur connecte, ni à quelle adresse.
        let waiting = !self.direct && (self.asking || matches!(self.address.state(), Loadable::Loading));
        if waiting {
            return div().h(px(260.0));
        }
        let p = theme::palette();
        let quiet = |text: String| {
            div()
                .text_size(px(16.0))
                .line_height(px(24.0))
                .text_color(p.text_secondary)
                .child(text)
        };
        if !self.direct && matches!(self.address.state(), Loadable::Ready(None)) {
            return panel().p(px(22.0)).child(quiet(t!("pairing:pairingUnavailable")));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .when(self.rapid_off, |main| {
                main.child(quiet(t!("quickConnect:refusals.rapid_disabled")))
            })
            .child(self.code_entry(window, cx))
    }

    /// Pour qui administre le serveur : les appareils de tous et le code de préparation, repliés.
    fn administration(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.admin {
            return None;
        }
        let p = theme::palette();
        let open = self.admin_open;
        let head = div()
            .id("pair.admin")
            .relative()
            .children(tentacle_gpui_kit::bench::probe("pair.admin"))
            .flex()
            .items_center()
            .gap(px(10.0))
            .py(px(8.0))
            .cursor_pointer()
            .text_size(px(15.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .text_color(p.text_tertiary)
            .hover(move |style| style.text_color(p.text_primary))
            .child(icon(Icon::ShieldCheck, px(18.0), p.text_tertiary))
            .child(t!("mue:connect.administration"))
            .child(icon(
                if open { Icon::CaretUp } else { Icon::CaretDown },
                px(16.0),
                p.text_tertiary,
            ))
            .on_click(cx.listener(|page, _, _, cx| {
                page.admin_open = !page.admin_open;
                cx.notify();
            }));
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(div().flex().child(head))
                .when(open, |tools| {
                    tools
                        .children(self.admin_devices(cx))
                        .children(self.provisioning.clone())
                }),
        )
    }
}

impl Render for PairPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        // Le même nom que l'entrée qui y mène (`i18n::pair_entry_key`) ; il change avec ce que le serveur sait faire.
        let name = if self.rapid.is_some() || self.direct {
            "quickConnect:title"
        } else {
            tentacle_gpui_kit::i18n::pair_entry_key("mue:account.connectTv", cx)
        };
        let width = room(window);
        div()
            .id("pair-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&page::scroll(cx))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|page, event, _, cx| page.key_down(event, cx)))
            .child(
                div()
                    .w(width + page::PAD_LEFT + page::PAD_RIGHT)
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT)
                    .pt(page::TOP)
                    .pb(px(110.0))
                    .flex()
                    .flex_col()
                    .gap(px(28.0))
                    .child(title(t!(name), TitleSize::D1).max_width(width).color(p.text_primary))
                    .children(self.ways(cx))
                    .when(!self.asking, |page| page.child(steps(self.way(), self.at(cx))))
                    .child(self.main(window, cx))
                    .children(self.my_devices(cx).map(|mine| mine.mt(px(20.0))))
                    .children(self.administration(cx)),
            )
    }
}
