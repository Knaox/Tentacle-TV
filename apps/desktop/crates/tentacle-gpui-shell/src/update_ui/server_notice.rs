//! L'avis « SERVEUR TENTACLE À METTRE À JOUR » (H-23) — `NoticeHost` de la référence, pour ses
//! deux avis du serveur, dans la PEAU de la fenêtre de mise à jour de l'app (`skin`) :
//!
//! - `serverUpdate` (sous `minServer`) : bloquant, reste jusqu'à ce qu'on le ferme, jamais masquable ;
//! - `serverNews` (une nouveauté de ce client attend un serveur plus récent et PUBLIÉ) : s'efface
//!   seul après 6 s (le survol suspend le décompte) ; « Ne plus afficher jusqu'aux prochaines
//!   nouveautés » est une préférence du COMPTE (rappel `serverUpdate`, avec sa marque), « Annuler »
//!   la reprend.
//!
//! La règle est au moteur (`app_update/server_notice.rs`) ; ici, la vue. Administrateurs seulement
//! (le moteur le décide) ; jamais sur le lecteur ni sur le tableau de bord (`/admin`, qui le dit
//! déjà) ; fermé ou effacé, il ne revient pas de ce lancement. En haut à droite, sous la barre.
use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, Render, Subscription, Task, Window, div,
    prelude::*, px,
};
use tentacle_client::{AccountPrefsIntent, AccountsIntent, AppUpdateAnswer, AppUpdateIntent};
use tentacle_core::app_update::server_notice::{ServerNotice, ServerNoticeKind};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{engine, layers, route, session, t, theme};

use super::skin::{self, FG_2};

/// Le temps de lecture d'une recommandation (`NOTICE_AUTO_HIDE_MS`).
const AUTO_HIDE: Duration = Duration::from_secs(6);
/// Sous la barre du haut (`top` de `NoticeHost`), à 20 du bord comme l'avis de mise à jour.
const TOP: f32 = 76.0;

pub struct ServerNoticeLayer {
    notice: Option<ServerNotice>,
    /// Ce lancement a déjà fermé (ou vu s'effacer) cet avis.
    closed: Vec<ServerNoticeKind>,
    /// « Masqué jusqu'aux prochaines nouveautés » et « Annuler » : la marque reprise si l'on annule.
    confirming: Option<String>,
    hovered: bool,
    /// La session (compte, fonctions du serveur) dont l'avis a été lu.
    read_for: Option<(String, bool)>,
    _timer: Option<Task<()>>,
    _session: Subscription,
}

pub fn install(cx: &mut App) {
    let layer: Entity<ServerNoticeLayer> = cx.new(|cx| {
        let mut layer = ServerNoticeLayer {
            notice: None,
            closed: Vec::new(),
            confirming: None,
            hovered: false,
            read_for: None,
            _timer: None,
            _session: session::observe(cx, |layer: &mut ServerNoticeLayer, cx| layer.refresh(cx)),
        };
        layer.refresh(cx);
        layer
    });
    // Sous l'avis de mise à jour de l'app (`TOAST + 80`) et sous l'écran de migration.
    layers::register(cx, layers::TOAST + 70, move |_, _| {
        Some(layer.clone().into_any_element())
    });
}

impl ServerNoticeLayer {
    /// Relit l'avis quand le compte change ou quand les fonctions de son serveur sont connues.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let key = session::view(cx).map(|view| {
            let settled = session::features(cx).is_some_and(|features| features.settled);
            (view.user_id.clone(), settled)
        });
        if key == self.read_for {
            return;
        }
        self.read_for = key.clone();
        self.notice = None;
        cx.notify();
        if key.is_none_or(|(_, settled)| !settled) {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |layer, cx| {
            let Ok(AppUpdateAnswer::ServerNotice(notice)) = client.ask(AppUpdateIntent::ServerNotice).await else {
                return;
            };
            layer
                .update(cx, |layer, cx| {
                    layer.notice = notice
                        .map(|notice| *notice)
                        .filter(|notice| !layer.closed.contains(&notice.kind));
                    layer.arm(cx);
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }

    /// Une recommandation (ou la confirmation) s'efface seule ; le survol suspend le décompte.
    fn arm(&mut self, cx: &mut Context<Self>) {
        let timed = self.confirming.is_some() || self.notice.as_ref().is_some_and(|notice| !notice.blocking);
        self._timer = timed.then(|| {
            cx.spawn(async move |layer, cx| {
                cx.background_executor().timer(AUTO_HIDE).await;
                layer
                    .update(cx, |layer, cx| {
                        if layer.hovered {
                            layer.arm(cx);
                        } else {
                            layer.close(cx);
                        }
                    })
                    .ok();
            })
        });
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if let Some(notice) = self.notice.take() {
            self.closed.push(notice.kind);
        }
        self.confirming = None;
        self._timer = None;
        cx.notify();
    }

    fn set_hint(dismissed: bool, mark: Option<String>, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        let intent = AccountsIntent::Prefs(AccountPrefsIntent::SetHint {
            hint: "serverUpdate".to_owned(),
            dismissed,
            mark,
        });
        cx.spawn(async move |_, _| {
            let _ = client.ask(intent).await;
        })
        .detach();
    }

    fn dismiss_for_good(&mut self, cx: &mut Context<Self>) {
        let Some(notice) = self.notice.clone() else {
            return;
        };
        Self::set_hint(true, notice.mark.clone(), cx);
        self.confirming = Some(notice.dismissed_key.unwrap_or_default());
        self.arm(cx);
        cx.notify();
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        Self::set_hint(false, None, cx);
        self.close(cx);
    }
}

fn close_button(cx: &mut Context<ServerNoticeLayer>) -> AnyElement {
    div()
        .id("server-notice-close")
        .title(t!("common:close"))
        .size(px(32.0))
        .mt(px(-4.0))
        .mr(px(-4.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(|style| style.bg(theme::hex_alpha(0xFFFFFF, 0.09)))
        .child(icon(Icon::XBold, px(14.0), FG_2))
        .on_click(cx.listener(|layer, _, _, cx| layer.close(cx)))
        .into_any_element()
}

impl Render for ServerNoticeLayer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let here = route::current(cx).address();
        // Jamais sur le lecteur, ni sur le tableau de bord qui le dit déjà.
        let silent = here.starts_with("/watch") || here == "/admin" || here.starts_with("/admin?");
        if silent || (self.notice.is_none() && self.confirming.is_none()) {
            return div().into_any_element();
        }
        let card = if let Some(text) = self.confirming.clone() {
            let head = div().pt(px(6.0)).child(skin::body(t!(&text)));
            let undo = skin::pill("server-notice-undo", t!("notices:undo"), false, false, false, {
                let me = cx.entity().downgrade();
                move |_, _, cx| {
                    me.update(cx, |layer, cx| layer.undo(cx)).ok();
                }
            });
            frame(
                badge(false, Icon::CheckBold),
                head,
                Some(close_button(cx)),
                vec![div().flex().justify_end().child(undo).into_any_element()],
            )
        } else {
            let Some(notice) = self.notice.clone() else {
                return div().into_any_element();
            };
            let head = div().child(skin::title(t!(&notice.title_key))).child(skin::body(t!(
                &notice.text_key,
                required = notice.required,
                server = notice.server
            )));
            let path = notice.action_path.clone();
            let me = cx.entity().downgrade();
            let how = skin::pill(
                "server-notice-how",
                t!(&notice.action_key),
                true,
                false,
                false,
                move |_, _, cx| {
                    me.update(cx, |layer, cx| layer.close(cx)).ok();
                    route::navigate(path.as_str(), cx);
                },
            );
            let mut wide: Vec<AnyElement> = vec![div().flex().justify_end().gap(px(8.0)).child(how).into_any_element()];
            if let Some(dismiss) = notice.dismiss_key.clone() {
                let me = cx.entity().downgrade();
                wide.push(
                    div()
                        .flex()
                        .child(skin::link("server-notice-dismiss", t!(&dismiss), move |_, _, cx| {
                            me.update(cx, |layer, cx| layer.dismiss_for_good(cx)).ok();
                        }))
                        .into_any_element(),
                );
            }
            frame(
                badge(notice.blocking, Icon::HardDrivesBold),
                head,
                Some(close_button(cx)),
                wide,
            )
        };
        div()
            .absolute()
            .inset_0()
            .child(
                card.id("server-notice")
                    .on_hover(cx.listener(|layer, hovered: &bool, _, _| layer.hovered = *hovered)),
            )
            .into_any_element()
    }
}

/// Le rond de l'icône (36), ambre quand l'avis bloque — celui de l'avis de mise à jour de l'app.
fn badge(warn: bool, which: Icon) -> gpui::Div {
    let (bg, ink) = if warn {
        (theme::hex_alpha(0xFBBF24, 0.16), theme::hex(0xFBBF24))
    } else {
        (theme::hex_alpha(0xE58CF0, 0.16), theme::hex(0xE58CF0))
    };
    div()
        .size(px(36.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(bg)
        .child(icon(which, px(18.0), ink))
}

/// Le cadre de l'avis de mise à jour de l'app (`notice::toast`), posé en haut à droite.
fn frame(badge: gpui::Div, head: gpui::Div, close: Option<AnyElement>, wide: Vec<AnyElement>) -> gpui::Div {
    skin::panel()
        .absolute()
        .right(px(20.0))
        .top(px(TOP))
        .w(px(368.0))
        .rounded(px(20.0))
        .px(px(16.0))
        .pt(px(16.0))
        .pb(px(14.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .occlude()
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.0))
                .child(badge)
                .child(head.flex_1().min_w_0())
                .children(close),
        )
        .children(wide)
}
