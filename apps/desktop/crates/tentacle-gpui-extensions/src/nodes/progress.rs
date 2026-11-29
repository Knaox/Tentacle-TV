//! La PROGRESSION : une barre de jauge et son libellé. Avec `etaSec` et `at`, elle AVANCE SEULE
//! entre deux relevés de l'extension — la règle est celle du moteur (`progress_at` : jamais en
//! recul, jamais au-delà de 99,5 %), l'app la relit une fois par seconde tant qu'une progression
//! qui avance est à l'écran, et pas autrement (rien ne tourne au repos).
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{Context, Div, div, prelude::*, px, relative};
use tentacle_client::{ViewProgress, ViewTone, progress_at};
use tentacle_gpui_kit::theme;

use crate::look;
use crate::pane::Pane;

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64() * 1000.0)
}

/// La piste d'une jauge, remplie à `value` (0 à 1) ; `None` : indéterminée (une bande au repos).
pub fn gauge(value: Option<f64>, tone: ViewTone, height: f32) -> Div {
    let p = theme::palette();
    #[allow(clippy::cast_possible_truncation)]
    let filled = value.map_or(0.3, |value| value.clamp(0.0, 1.0)) as f32;
    let fill = div().h_full().w(relative(filled)).rounded(theme::RADIUS_PILL);
    let fill = match tone {
        // Sans ton : le dégradé de jauge de l'app.
        ViewTone::Neutral => fill.bg(theme::gauge_gradient()),
        other => fill.bg(look::tone(other).strong),
    };
    div()
        .w_full()
        .h(px(height))
        .rounded(theme::RADIUS_PILL)
        .bg(p.gauge_track)
        .overflow_hidden()
        .child(fill.when(value.is_none(), |fill| fill.opacity(0.45)))
}

impl Pane {
    /// La valeur à montrer maintenant ; note qu'une progression qui avance est à l'écran.
    pub(crate) fn progress_now(&mut self, progress: &ViewProgress) -> Option<f64> {
        if progress.value.is_some() && progress.eta_sec.is_some() && progress.at.is_some() {
            self.ui.moving = true;
        }
        progress_at(progress, now_ms())
    }

    /// La barre d'une progression ; `wide` : le nœud entier (son libellé au-dessus), sinon la barre
    /// fine d'une ligne (son libellé à droite).
    pub(crate) fn progress_bar(&mut self, progress: &ViewProgress, wide: bool) -> Div {
        let p = theme::palette();
        let value = self.progress_now(progress);
        let label = progress.label.clone().map(|label| {
            div()
                .flex_none()
                .text_size(px(12.0))
                .text_color(look::tone_text(progress.tone, p.text_tertiary))
                .child(label)
        });
        if wide {
            div()
                .w_full()
                .max_w(px(640.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .children(label)
                .child(gauge(value, progress.tone, 6.0))
        } else {
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .max_w(px(280.0))
                        .child(gauge(value, progress.tone, 4.0)),
                )
                .children(label)
        }
    }

    /// Après le rendu : si une progression avance, la seconde suivante redessine (une seule
    /// minuterie à la fois).
    pub(crate) fn arm_progress(&mut self, cx: &mut Context<Self>) {
        let moving = std::mem::take(&mut self.ui.moving);
        if !moving || self.ui.ticking {
            return;
        }
        self.ui.ticking = true;
        cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let _ = pane.update(cx, |pane, cx| {
                pane.ui.ticking = false;
                cx.notify();
            });
        })
        .detach();
    }
}
