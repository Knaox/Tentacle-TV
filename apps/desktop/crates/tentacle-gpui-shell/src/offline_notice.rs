//! Le message TEMPORAIRE d'un passage hors ligne — `OfflineSwitchBanner.tsx` et `useConnectivityNotice` de la
//! référence : à chaque nouvelle OCCASION (une bascule « hors ligne de lui-même », ou la cause qui change pendant la
//! même), un avis (`kit::notice`), 10 s de compte à rebours (suspendu au survol), refermable ; jamais sur le
//! lecteur, jamais un voile. La règle des occasions est celle du moteur (`connectivity_notice_of`).
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Context, Entity, Task};
use tentacle_client::{ConnectivityCase, OfflineReason, SessionMode};
use tentacle_core::library::health::connectivity::{
    CONNECTIVITY_OFFLINE_MODE_KEY, connectivity_copy_here, connectivity_notice_of,
};
use tentacle_gpui_kit::components::silence_told;
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::notice::{self, Clock, Notice, Stage, TICK, Weight};
use tentacle_gpui_kit::{connectivity, i18n, route, session};

struct Shown {
    occasion: String,
    case: ConnectivityCase,
    title_key: &'static str,
    hint_key: &'static str,
    clock: Clock,
}

struct OfflineNotice {
    shown: Option<Shown>,
    /// L'occasion déjà dite (fermée ou écoulée) : elle ne revient pas.
    done: Option<String>,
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
                let length = Duration::from_millis(u64::from(model.duration_ms));
                self.shown = Some(Shown {
                    occasion: model.occasion,
                    case: model.kind,
                    title_key: copy.title_key,
                    hint_key: copy.hint_key,
                    clock: Clock::new(length, Instant::now()),
                });
                self._tick = Some(cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor().timer(TICK).await;
                        if this.update(cx, |notice, cx| notice.tick(cx)).unwrap_or(true) {
                            break;
                        }
                    }
                }));
            }
        }
        notice::changed(cx);
    }

    /// Un pas du compte à rebours ; vrai quand le message s'en va.
    fn tick(&mut self, cx: &mut Context<Self>) -> bool {
        let over = (self.shown.as_ref()).is_none_or(|shown| shown.clock.over(Instant::now()));
        if over {
            self.finish(cx);
        }
        notice::changed(cx);
        over
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        if let Some(shown) = self.shown.take() {
            self.done = Some(shown.occasion);
        }
        self._tick = None;
        notice::changed(cx);
    }
}

/// Ce que le message dit, s'il y a lieu.
fn said(entity: &Entity<OfflineNotice>, stage: Stage, cx: &App) -> Option<Notice> {
    // Ni sur le lecteur, ni là où l'écran entier dit déjà que le serveur se tait.
    if stage == Stage::Film || route::current(cx).path == "/who-is-watching" || silence_told(cx) {
        return None;
    }
    let shown = entity.read(cx).shown.as_ref()?;
    let glyph = if shown.case == ConnectivityCase::Device {
        Icon::WifiSlash
    } else {
        Icon::HardDrives
    };
    let (close, hover) = (entity.downgrade(), entity.downgrade());
    let mut notice = Notice::new("offline", Weight::Info, glyph)
        .title(i18n::tr(shown.title_key))
        .line(i18n::tr(shown.hint_key))
        .countdown(shown.clock.left(Instant::now()), shown.clock.runs())
        .close(move |_, cx| {
            close.update(cx, |notice, cx| notice.finish(cx)).ok();
        })
        .hover(move |hovered, cx| {
            hover
                .update(cx, |notice, _| {
                    if let Some(shown) = notice.shown.as_mut() {
                        shown.clock.hold(hovered, Instant::now());
                    }
                })
                .ok();
        });
    // L'appareil a son hors ligne : ce qui reste possible (une session de profil, non).
    if session::profile_session(cx).is_none() {
        // Revenu au compte de l'appareil (la séance relue : son nom est celui du compte).
        if connectivity::fell_back(cx) {
            let name = session::view(cx).map(|view| view.user_name).unwrap_or_default();
            notice = notice.line(if name.is_empty() {
                i18n::tr("offline:accountFallbackUnnamed")
            } else {
                i18n::tr_with("offline:accountFallback", &[("name", name.clone())])
            });
        }
        notice = notice.line(i18n::tr(CONNECTIVITY_OFFLINE_MODE_KEY));
    }
    Some(notice)
}

/// La source du message, et son suivi de la connectivité.
pub fn install(cx: &mut App) {
    let entity: Entity<OfflineNotice> = cx.new(|cx| {
        connectivity::observe(cx, OfflineNotice::follow).detach();
        OfflineNotice {
            shown: None,
            done: None,
            _tick: None,
        }
    });
    notice::source(cx, move |stage, _, cx| said(&entity, stage, cx).into_iter().collect());
}
