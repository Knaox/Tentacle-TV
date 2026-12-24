//! L'avis « SERVEUR TENTACLE À METTRE À JOUR » (H-23) — `NoticeHost` de la référence, pour ses
//! deux avis du serveur, parmi les autres (`kit::notice`) :
//!
//! - `serverUpdate` (sous `minServer`) : bloquant, reste jusqu'à ce qu'on le ferme, jamais masquable ;
//! - `serverNews` (une nouveauté de ce client attend un serveur plus récent et PUBLIÉ) : s'efface
//!   seul après 6 s (le survol suspend le décompte) ; « Ne plus afficher jusqu'aux prochaines
//!   nouveautés » est une préférence du COMPTE (rappel `serverUpdate`, avec sa marque), « Annuler »
//!   la reprend.
//!
//! La règle est au moteur (`app_update/server_notice.rs`) ; ici, la vue. Administrateurs seulement
//! (le moteur le décide) ; jamais sur le lecteur ni sur le tableau de bord (`/admin`, qui le dit
//! déjà) ; fermé ou effacé, il ne revient pas de ce lancement.
use std::time::{Duration, Instant};

use gpui::{App, AppContext as _, Context, Entity, Subscription, Task};
use tentacle_client::{AccountPrefsIntent, AccountsIntent, AppUpdateAnswer, AppUpdateIntent};
use tentacle_core::app_update::server_notice::{ServerNotice, ServerNoticeKind};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::notice::{self, Clock, Notice, Stage, TICK, Weight};
use tentacle_gpui_kit::{engine, route, session, t};

/// Le temps de lecture d'une recommandation (`NOTICE_AUTO_HIDE_MS`).
const AUTO_HIDE: Duration = Duration::from_secs(6);

pub struct ServerNoticeLayer {
    notice: Option<ServerNotice>,
    /// Ce lancement a déjà fermé (ou vu s'effacer) cet avis.
    closed: Vec<ServerNoticeKind>,
    /// « Masqué jusqu'aux prochaines nouveautés » et « Annuler » : la marque reprise si l'on annule.
    confirming: Option<String>,
    /// Le temps qu'il lui reste ; `None` : il reste jusqu'à la croix.
    clock: Option<Clock>,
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
            clock: None,
            read_for: None,
            _timer: None,
            _session: session::observe(cx, |layer: &mut ServerNoticeLayer, cx| layer.refresh(cx)),
        };
        layer.refresh(cx);
        layer
    });
    cx.observe(&layer, |_, cx| notice::changed(cx)).detach();
    notice::source(cx, move |stage, _, cx| said(&layer, stage, cx).into_iter().collect());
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
        self.clock = timed.then(|| Clock::new(AUTO_HIDE, Instant::now()));
        self._timer = timed.then(|| {
            cx.spawn(async move |layer, cx| {
                loop {
                    cx.background_executor().timer(TICK).await;
                    let over = layer.update(cx, |layer, cx| {
                        let over = layer.clock.is_none_or(|clock| clock.over(Instant::now()));
                        if over {
                            layer.close(cx);
                        }
                        cx.notify();
                        over
                    });
                    if over.unwrap_or(true) {
                        break;
                    }
                }
            })
        });
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if let Some(notice) = self.notice.take() {
            self.closed.push(notice.kind);
        }
        self.confirming = None;
        self.clock = None;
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

/// L'avis du moment, s'il y a lieu.
fn said(entity: &Entity<ServerNoticeLayer>, stage: Stage, cx: &App) -> Option<Notice> {
    let here = route::current(cx).address();
    // Jamais sur le lecteur, ni sur le tableau de bord qui le dit déjà.
    if stage == Stage::Film || here == "/admin" || here.starts_with("/admin?") {
        return None;
    }
    let layer = entity.read(cx);
    let act = |run: fn(&mut ServerNoticeLayer, &mut Context<ServerNoticeLayer>)| {
        let me = entity.downgrade();
        move |cx: &mut App| {
            me.update(cx, run).ok();
        }
    };
    let (close, undo, dismiss) = (
        act(ServerNoticeLayer::close),
        act(ServerNoticeLayer::undo),
        act(ServerNoticeLayer::dismiss_for_good),
    );
    let held = entity.downgrade();
    let notice = if let Some(text) = &layer.confirming {
        Notice::new("server-notice-dismissed", Weight::Done, Icon::Check)
            .title(t!(text))
            .primary(t!("notices:undo"), move |_, cx| undo(cx))
    } else {
        let said = layer.notice.as_ref()?;
        let weight = if said.blocking { Weight::Warning } else { Weight::Info };
        let (path, seen) = (said.action_path.clone(), act(ServerNoticeLayer::close));
        let notice = Notice::new("server-notice", weight, Icon::HardDrives)
            .title(t!(&said.title_key))
            .line(t!(&said.text_key, required = said.required, server = said.server))
            .primary(t!(&said.action_key), move |_, cx| {
                seen(cx);
                route::navigate(path.as_str(), cx);
            });
        match &said.dismiss_key {
            Some(key) => notice.link(t!(key), move |_, cx| dismiss(cx)),
            None => notice,
        }
    };
    let notice = notice.close(move |_, cx| close(cx)).hover(move |hovered, cx| {
        held.update(cx, |layer, _| {
            if let Some(clock) = layer.clock.as_mut() {
                clock.hold(hovered, Instant::now());
            }
        })
        .ok();
    });
    Some(match layer.clock {
        Some(clock) => notice.countdown(clock.left(Instant::now()), clock.runs()),
        None => notice,
    })
}
