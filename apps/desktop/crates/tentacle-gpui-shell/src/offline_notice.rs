//! Le message TEMPORAIRE d'un passage hors ligne — `OfflineSwitchBanner.tsx` et
//! `useConnectivityNotice` de la référence : à chaque nouvelle OCCASION (une bascule « hors ligne
//! de lui-même », ou la cause qui change pendant la même), une carte d'information sous la barre,
//! 10 s de compte à rebours (suspendu au survol), refermable ; jamais sur le lecteur, jamais un
//! voile. La règle des occasions est celle du moteur (`connectivity_notice_of`).
use std::time::{Duration, Instant};

use gpui::{AnimationExt, App, AppContext, Context, Entity, IntoElement, Render, Task, Window, div, prelude::*, px};
use tentacle_client::{ConnectivityCase, OfflineReason, SessionMode};
use tentacle_core::library::health::connectivity::{
    CONNECTIVITY_OFFLINE_MODE_KEY, connectivity_copy_here, connectivity_notice_of,
};
use tentacle_gpui_kit::components::{Floats as _, NoticeCard, NoticeCountdown, NoticeSeverity, silence_told};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{connectivity, i18n, layers, page, route, session, theme};

const TICK: Duration = Duration::from_millis(250);

struct Shown {
    occasion: String,
    case: ConnectivityCase,
    title_key: &'static str,
    hint_key: &'static str,
    duration_ms: f32,
    remaining_ms: f32,
}

struct OfflineNotice {
    shown: Option<Shown>,
    /// L'occasion déjà dite (fermée ou écoulée) : elle ne revient pas.
    done: Option<String>,
    hovered: bool,
    _tick: Option<Task<()>>,
}

fn reason_text(reason: OfflineReason) -> &'static str {
    match reason {
        OfflineReason::Backend => "backend",
        OfflineReason::Jellyfin => "jellyfin",
        OfflineReason::Network => "network",
        OfflineReason::Timeout => "timeout",
    }
}

impl OfflineNotice {
    fn follow(&mut self, cx: &mut Context<Self>) {
        let episode = connectivity::auto_episode(cx);
        let reason = connectivity::view(cx).and_then(|view| view.reason).map(reason_text);
        let model = connectivity_notice_of(
            episode.is_some(),
            reason,
            episode.unwrap_or(0) as i64,
            self.done.as_deref(),
        );
        match model {
            None => {
                self.shown = None;
                self._tick = None;
            }
            Some(model)
                if self
                    .shown
                    .as_ref()
                    .is_some_and(|shown| shown.occasion == model.occasion) => {}
            Some(model) => {
                // En connexion directe, pas de serveur Tentacle à nommer (règle d'`erreurs`).
                let direct = session::view(cx).is_some_and(|view| view.mode == SessionMode::Direct);
                let copy = connectivity_copy_here(model.kind, direct);
                self.shown = Some(Shown {
                    occasion: model.occasion,
                    case: model.kind,
                    title_key: copy.title_key,
                    hint_key: copy.hint_key,
                    duration_ms: model.duration_ms as f32,
                    remaining_ms: model.duration_ms as f32,
                });
                self._tick = Some(cx.spawn(async move |this, cx| {
                    let mut last = Instant::now();
                    loop {
                        cx.background_executor().timer(TICK).await;
                        let now = Instant::now();
                        let elapsed = now.duration_since(last).as_secs_f32() * 1000.0;
                        last = now;
                        let Ok(over) = this.update(cx, |notice, cx| notice.tick(elapsed, cx)) else {
                            break;
                        };
                        if over {
                            break;
                        }
                    }
                }));
            }
        }
        cx.notify();
    }

    /// Un pas du compte à rebours ; vrai quand le message s'en va.
    fn tick(&mut self, elapsed_ms: f32, cx: &mut Context<Self>) -> bool {
        let Some(shown) = self.shown.as_mut() else { return true };
        if !self.hovered {
            shown.remaining_ms = (shown.remaining_ms - elapsed_ms).max(0.0);
        }
        cx.notify();
        if shown.remaining_ms <= 0.0 {
            self.finish(cx);
            return true;
        }
        false
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        self.done = self.shown.take().map(|shown| shown.occasion);
        self._tick = None;
        cx.notify();
    }
}

impl Render for OfflineNotice {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(shown) = self.shown.as_ref() else { return div() };
        let mut lines = vec![i18n::tr(shown.hint_key)];
        // L'appareil a son hors ligne : ce qui reste possible (une session de profil, non).
        if session::profile_session(cx).is_none() {
            // Revenu au compte de l'appareil (la séance relue : son nom est celui du compte).
            if connectivity::fell_back(cx) {
                let name = session::view(cx).map(|view| view.user_name).unwrap_or_default();
                lines.push(if name.is_empty() {
                    i18n::tr("offline:accountFallbackUnnamed")
                } else {
                    i18n::tr_with("offline:accountFallback", &[("name", name.clone())])
                });
            }
            lines.push(i18n::tr(CONNECTIVITY_OFFLINE_MODE_KEY));
        }
        let glyph = if shown.case == ConnectivityCase::Device {
            Icon::WifiSlash
        } else {
            Icon::HardDrives
        };
        let countdown = NoticeCountdown {
            seconds_left: (shown.remaining_ms / 1000.0).ceil() as u32,
            running: !self.hovered,
            remaining: shown.remaining_ms / shown.duration_ms,
        };
        let me = cx.weak_entity();
        let hover = cx.weak_entity();
        let card = NoticeCard::new("offline-notice", NoticeSeverity::Info, glyph)
            .title(i18n::tr(shown.title_key))
            .countdown(Some(countdown))
            .on_close(move |_, _, cx| {
                me.update(cx, |notice, cx| notice.finish(cx)).ok();
            })
            .on_hover(move |hovered, _, cx| {
                hover
                    .update(cx, |notice, cx| {
                        notice.hovered = hovered;
                        cx.notify();
                    })
                    .ok();
            });
        let card = lines.into_iter().fold(card, NoticeCard::line);
        // Une carte de 448 au plus ; elle descend de 10 points en paraissant.
        div()
            .absolute()
            .top(page::TOP)
            // Au milieu de la PAGE, pas de la fenêtre : la colonne n'y est pour rien.
            .left(page::place().left)
            .right_0()
            .flex()
            .justify_center()
            .px(px(16.0))
            // H-29 : la carte arrête le clic et le survol de ce qu'elle couvre (la molette passe).
            .child(div().w(px(448.0)).max_w_full().floats().child(card).with_animation(
                gpui::ElementId::Name(format!("offline-notice-{}", shown.occasion).into()),
                gpui::Animation::new(theme::DURATION_BASE).with_easing(theme::ease_out()),
                |card, t| card.opacity(t).mt(px(-10.0 * (1.0 - t))),
            ))
    }
}

/// Le calque du message (rang des avis), et son suivi de la connectivité.
pub fn install(cx: &mut App) {
    let notice: Entity<OfflineNotice> = cx.new(|cx| {
        connectivity::observe(cx, OfflineNotice::follow).detach();
        OfflineNotice {
            shown: None,
            done: None,
            hovered: false,
            _tick: None,
        }
    });
    layers::register(cx, layers::TOAST, move |_, cx| {
        let shown = notice.read(cx).shown.is_some();
        // Ni sur le lecteur, ni là où l'écran entier dit déjà que le serveur se tait.
        let path = route::current(cx).path;
        let said_elsewhere = path.starts_with("/watch/") || path == "/who-is-watching" || silence_told(cx);
        (shown && !said_elsewhere).then(|| notice.clone().into_any_element())
    });
}
