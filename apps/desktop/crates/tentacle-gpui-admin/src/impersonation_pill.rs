//! LA PASTILLE « Quitter » de « voir en tant que » (`ImpersonationBanner.tsx`) : tant qu'un
//! administrateur parcourt l'app avec le jeton d'un compte, « Vous naviguez en tant que X » en bas de
//! la fenêtre, et la sortie en un clic — la session de l'administrateur, mise de côté à l'entrée,
//! revient (`AdminIntent::ImpersonationStop`), puis l'accueil. Sans elle, le bureau n'avait que la
//! déconnexion pour sortir du mode (retour de Damien, 11/12), alors que la confirmation de l'entrée
//! promet cette pastille.
//!
//! L'état se relit à chaque changement de COMPTE (`AdminIntent::ImpersonationState`) ; jamais sur la
//! scène du lecteur. L'habit : celui du web (pilule d'encre, filet et halo de la marque), entrée en
//! montant de 20 comme les pilules de Watch Together.
use std::time::Duration;

use gpui::{
    App, AppContext, BoxShadow, Context, Entity, IntoElement, Render, Rgba, Subscription, Window, div, point,
    prelude::*, px,
};
use tentacle_client::{AdminAnswer, AdminIntent, ImpersonationState};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, toast};
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::{bench, engine, layers, motion, session, t, theme};

struct Pill {
    state: Option<ImpersonationState>,
    leaving: bool,
    /// Le compte pour lequel l'état a été demandé : il ne se relit que quand le compte change.
    asked_for: Option<String>,
    _session: Subscription,
}

impl Pill {
    fn follow(&mut self, cx: &mut Context<Self>) {
        let user = session::view(cx).map(|view| view.user_id);
        if user == self.asked_for {
            return;
        }
        self.asked_for = user.clone();
        self.leaving = false;
        if user.is_none() {
            self.state = None;
            cx.notify();
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |this, cx| {
            let answer = client.ask(AdminIntent::ImpersonationState).await;
            this.update(cx, |pill, cx| {
                // La réponse d'un compte déjà quitté ne vaut plus.
                if pill.asked_for != user {
                    return;
                }
                pill.state = match answer {
                    Ok(AdminAnswer::ImpersonationState(state)) => state,
                    _ => None,
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        if self.leaving {
            return;
        }
        self.leaving = true;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |this, cx| {
            let answer = client.ask(AdminIntent::ImpersonationStop).await;
            this.update(cx, |pill, cx| {
                pill.leaving = false;
                cx.notify();
                match answer {
                    // La session de l'administrateur est reposée : ses écrans repartent de l'accueil.
                    Ok(AdminAnswer::ImpersonationStop(_)) => {
                        pill.state = None;
                        route::replace("/", cx);
                    }
                    _ => toast::show(cx, t!("common:error")),
                }
            })
            .ok();
        })
        .detach();
    }
}

/// Une couleur du thème à cette opacité (les `rgba(var(--brand-rgb), a)` du web).
fn faded(color: Rgba, alpha: f32) -> Rgba {
    Rgba { a: alpha, ..color }
}

impl Render for Pill {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(state) = self.state.clone() else { return div() };
        let label = if self.leaving {
            t!("common:impersonationLeaving")
        } else {
            t!("common:impersonationLeave")
        };
        // Une encre sombre dans les deux thèmes : elle flotte sur n'importe quelle page, affiches comprises.
        let body = theme::scoped(theme::Scope::Dark, || {
            let p = theme::palette();
            // `border-[rgba(var(--brand-rgb),0.4)]`, halo `0 8px 32px rgba(var(--brand-rgb),0.35)`.
            let glow = BoxShadow {
                color: faded(p.brand, 0.35).into(),
                offset: point(px(0.0), px(8.0)),
                blur_radius: px(16.0),
                spread_radius: px(0.0),
                inset: false,
            };
            let dot = div().flex_none().size(px(8.0)).rounded_full().bg(gpui::linear_gradient(
                135.0,
                gpui::linear_color_stop(p.brand, 0.0),
                gpui::linear_color_stop(p.accent, 1.0),
            ));
            div()
                .occlude()
                .children(bench::probe("impersonation.pill"))
                .max_w(px(640.0))
                .flex()
                .items_center()
                .gap(px(12.0))
                .pl(px(16.0))
                .pr(px(8.0))
                .py(px(8.0))
                .rounded(theme::RADIUS_PILL)
                .bg(faded(p.surface_1, 0.94))
                .border_1()
                .border_color(faded(p.brand, 0.4))
                .shadow(vec![glow])
                .child(dot)
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(px(14.0))
                        .font_weight(theme::WEIGHT_MEDIUM)
                        .text_color(p.text_secondary)
                        .child(t!("common:impersonationActive", name = state.target_name)),
                )
                .child(
                    Button::new("impersonation-leave", label)
                        .variant(ButtonVariant::Solid)
                        .size(ButtonSize::Small)
                        .disabled(self.leaving)
                        .on_click(cx.listener(|pill, _, _, cx| pill.leave(cx))),
                )
        });
        div()
            .absolute()
            .bottom(px(20.0))
            .left_0()
            .right_0()
            .px(px(16.0))
            .flex()
            .justify_center()
            .child(motion::rise_in(
                "impersonation-pill",
                div().max_w_full().child(body),
                Duration::from_millis(220),
                20.0,
            ))
    }
}

/// Le calque de la pastille (rang des recouvrements) : rien hors du mode, rien sur le lecteur.
pub(crate) fn install(cx: &mut App) {
    let pill: Entity<Pill> = cx.new(|cx| {
        let mut pill = Pill {
            state: None,
            leaving: false,
            asked_for: None,
            _session: session::observe(cx, Pill::follow),
        };
        pill.follow(cx);
        pill
    });
    layers::register(cx, layers::OVERLAY, move |_, cx| {
        let shown = pill.read(cx).state.is_some() && route::chrome(cx) != Chrome::Stage;
        shown.then(|| pill.clone().into_any_element())
    });
}
