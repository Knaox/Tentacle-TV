//! « QUALITÉ RÉDUITE » (`QualityDropNotice.tsx`) : quand la lecture sert moins que la source (réseau
//! trop lent, limite du serveur, conversion), une carte d'avis le dit — sous la barre du haut, au
//! centre, 6 s, suspendues au survol ; une fois par baisse (le moteur décide :
//! `quality_drop_notice_due`, les clés déjà dites lui sont rendues). « Ne plus afficher » (un rappel
//! du COMPTE) attend les préférences du compte : jamais proposé ici, jamais masqué pour de bon.

use std::time::{Duration, Instant};

use gpui::{AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, div, px};
use tentacle_client::{QualityDrop, QualityDropNoticeView};
use tentacle_gpui_kit::components::{NoticeCard, NoticeCountdown, NoticeSeverity, NoticeSurface};
use tentacle_gpui_kit::{Icon, i18n, t};

use super::PlayerStage;
use crate::chrome::tokens::{ROUND, head_top};
use crate::session::auto_quality::drop_notice;

/// L'avis à l'écran.
struct Shown {
    view: QualityDropNoticeView,
    since: Instant,
    /// Le temps suspendu (survol) déjà écoulé, et le début du survol en cours.
    paused: Duration,
    hover_since: Option<Instant>,
}

#[derive(Default)]
pub(super) struct QualityNotice {
    /// La baisse déjà soumise au moteur (une demande par baisse).
    asked: Option<QualityDrop>,
    /// Les clés déjà dites dans ce lancement (`shown` du moteur).
    said: Vec<String>,
    shown: Option<Shown>,
}

impl Shown {
    fn remaining(&self, now: Instant) -> Duration {
        let held = self.paused + self.hover_since.map_or(Duration::ZERO, |at| now - at);
        let total = Duration::from_secs_f64(self.view.duration_ms / 1000.0);
        total.saturating_sub((now - self.since).saturating_sub(held))
    }
}

impl PlayerStage {
    /// Après chaque changement de la séance ou du lecteur : une baisse nouvelle est soumise au moteur.
    pub(super) fn check_quality_drop(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let drop = playing.session.read(cx).drop;
        let started = playing.player.read(cx).state().started;
        let Some(drop) = drop.filter(|_| started) else {
            return;
        };
        if self.quality.asked == Some(drop) {
            return;
        }
        self.quality.asked = Some(drop);
        crate::video::mpv::trace::line("quality", || serde_json::json!({ "drop": format!("{drop:?}") }));
        let client = playing.session.read(cx).client();
        let said = self.quality.said.clone();
        let locale = i18n::current_lang().code();
        cx.spawn(async move |stage, cx| {
            let Some(view) = drop_notice(&client, Some(drop), true, said, locale).await else {
                return;
            };
            let _ = stage.update(cx, |stage, cx| {
                stage.quality.said.push(view.key.clone());
                stage.quality.shown = Some(Shown {
                    view,
                    since: Instant::now(),
                    paused: Duration::ZERO,
                    hover_since: None,
                });
                cx.notify();
            });
        })
        .detach();
    }

    /// La lecture se ferme : plus d'avis, et la prochaine baisse sera soumise à nouveau.
    pub(super) fn reset_quality_notice(&mut self) {
        self.quality.asked = None;
        self.quality.shown = None;
    }

    pub(super) fn quality_notice_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let now = Instant::now();
        let remaining = self.quality.shown.as_ref()?.remaining(now);
        if remaining.is_zero() {
            self.quality.shown = None;
            return None;
        }
        let shown = self.quality.shown.as_ref()?;
        // La barre se vide : une image par image tant que l'avis est là (6 s).
        window.request_animation_frame();
        let total = shown.view.duration_ms / 1000.0;
        let values: Vec<(&str, String)> = shown
            .view
            .text
            .values
            .iter()
            .map(|(key, value)| (key, value.to_owned()))
            .collect();
        let line = i18n::tr_with(&shown.view.text.key, &values);
        let countdown = NoticeCountdown {
            seconds_left: remaining.as_secs_f64().ceil() as u32,
            running: shown.hover_since.is_none(),
            remaining: (remaining.as_secs_f64() / total).clamp(0.0, 1.0) as f32,
        };
        let stage = cx.entity().downgrade();
        let hover = stage.clone();
        let card = NoticeCard::new("player-quality-drop", NoticeSeverity::Info, Icon::Gauge)
            .surface(NoticeSurface::Player)
            .title(t!("player:qualityDropTitle"))
            .line(line)
            .countdown(Some(countdown))
            .on_hover(move |hovered, _, cx| {
                let _ = hover.update(cx, |stage, cx| {
                    if let Some(shown) = stage.quality.shown.as_mut() {
                        let now = Instant::now();
                        match (hovered, shown.hover_since) {
                            (true, None) => shown.hover_since = Some(now),
                            (false, Some(at)) => {
                                shown.paused += now - at;
                                shown.hover_since = None;
                            }
                            _ => {}
                        }
                    }
                    cx.notify();
                });
            })
            .on_close(move |_, _, cx| {
                let _ = stage.update(cx, |stage, cx| {
                    stage.quality.shown = None;
                    cx.notify();
                });
            });
        Some(
            div()
                .absolute()
                .top(head_top(window) + ROUND + px(18.0))
                .left_0()
                .right_0()
                .px(px(16.0))
                .flex()
                .justify_center()
                // L'avis arrête le clic et le survol (H-29) : un clic sur son corps ne met plus la
                // vidéo en pause par la surface dessous. La bande autour, elle, reste traversable.
                .child(div().occlude().child(card))
                .into_any_element(),
        )
    }
}
