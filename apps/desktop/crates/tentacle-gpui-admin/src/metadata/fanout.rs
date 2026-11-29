//! Le calcul des recommandations de tous les comptes (`RecoFanoutStatus`), sous la clé TMDB : pendant
//! la passe, l'anneau, « 4 sur 12 comptes » et la jauge, la page se relisant toutes les 4 s ; après,
//! le bilan de la dernière passe (« il y a 5 minutes »), les échecs à part. La règle est au moteur
//! (`admin.metadataPage` → `fanout`).
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px, relative};
use tentacle_client::AdminRecoFanoutView;
use tentacle_gpui_kit::{Icon, i18n, icon, t, theme};

use super::MetadataPage;

const POLL: Duration = Duration::from_secs(4);

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

/// « il y a 5 minutes », « il y a 3 heures », « hier » (`relativeWhen`, `numeric: "auto"`) ;
/// « à l'instant » sous la minute.
fn relative_when(finished_at: i64, now: i64) -> String {
    let seconds = (now - finished_at) / 1000;
    if seconds < 60 {
        return t!("adminMetadata:justNow");
    }
    let french = i18n::current_lang() == i18n::Lang::Fr;
    let minutes = (seconds as f64 / 60.0).round() as i64;
    let hours = (minutes as f64 / 60.0).round() as i64;
    let days = (hours as f64 / 24.0).round() as i64;
    let (count, fr, en) = if minutes < 60 {
        (minutes, "minute", "minute")
    } else if hours < 24 {
        (hours, "heure", "hour")
    } else {
        if days == 1 {
            return if french { "hier".into() } else { "yesterday".into() };
        }
        (days, "jour", "day")
    };
    let plural = if count > 1 { "s" } else { "" };
    if french {
        format!("il y a {count} {fr}{plural}")
    } else {
        format!("{count} {en}{plural} ago")
    }
}

impl MetadataPage {
    /// Tant que la page vit : toutes les 4 s, elle se relit si une passe court (une passe peut
    /// démarrer après l'ouverture : la pose d'une clé).
    pub(super) fn follow_fanout(cx: &mut Context<Self>) {
        cx.spawn(async move |page, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                let running = page.update(cx, |page, cx| {
                    let running = page
                        .page
                        .get()
                        .and_then(|data| data.fanout.as_ref())
                        .is_some_and(|fanout| {
                            matches!(
                                fanout,
                                AdminRecoFanoutView::Preparing | AdminRecoFanoutView::Running { .. }
                            )
                        });
                    if running {
                        page.reload(cx);
                    }
                    running
                });
                if running.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    pub(super) fn fanout_block(&self, fanout: &AdminRecoFanoutView) -> Div {
        let p = theme::palette();
        let settled = |glyph: Icon, ink, line: String, failed: Option<String>| {
            div()
                .pt(px(16.0))
                .border_t_1()
                .border_color(p.border_subtle)
                .flex()
                .items_start()
                .gap(px(8.0))
                .text_size(px(14.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(icon(glyph, px(16.0), ink).mt(px(3.0)))
                .child(
                    div()
                        .min_w_0()
                        .child(line)
                        .children(failed.map(|failed| div().text_color(p.status_warning_fg).child(failed))),
                )
        };
        match fanout {
            AdminRecoFanoutView::Done {
                up_to_date,
                failed,
                finished_at,
            } => settled(
                Icon::CheckCircle,
                p.status_success_fg,
                t!(
                    "adminMetadata:fanoutDone",
                    count = up_to_date,
                    when = relative_when(*finished_at, now_ms())
                ),
                (*failed > 0).then(|| t!("adminMetadata:fanoutFailed", count = failed)),
            ),
            AdminRecoFanoutView::Interrupted {
                processed,
                total,
                finished_at,
            } => settled(
                Icon::Info,
                p.text_tertiary,
                t!(
                    "adminMetadata:fanoutInterrupted",
                    when = relative_when(*finished_at, now_ms()),
                    processed = processed,
                    total = total
                ),
                None,
            ),
            AdminRecoFanoutView::Preparing | AdminRecoFanoutView::Running { .. } => {
                let (said, ratio) = match fanout {
                    AdminRecoFanoutView::Running { processed, total } => (
                        t!("adminMetadata:fanoutProgress", count = total, processed = processed),
                        *processed as f32 / (*total).max(1) as f32,
                    ),
                    _ => (t!("adminMetadata:fanoutPreparing"), 0.0),
                };
                div()
                    .p(px(16.0))
                    .rounded(theme::RADIUS_LG)
                    .bg(p.surface_2)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .text_size(px(14.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text_primary)
                                    .child(icon(Icon::CircleNotch, px(16.0), p.accent))
                                    .child(t!("adminMetadata:fanoutTitle")),
                            )
                            .child(div().text_color(p.text_tertiary).child(said)),
                    )
                    .child(
                        div()
                            .h(px(6.0))
                            .w_full()
                            .rounded(theme::RADIUS_PILL)
                            .bg(p.fill_soft)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(ratio))
                                    .rounded(theme::RADIUS_PILL)
                                    .bg(p.accent),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .line_height(px(18.0))
                            .text_color(p.text_tertiary)
                            .child(t!("adminMetadata:fanoutRunningHint")),
                    )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::relative_when;

    #[test]
    fn a_finished_pass_reads_as_a_relative_time() {
        let now = 10_000_000_000;
        assert_eq!(relative_when(now - 30_000, now), relative_when(now, now));
        let fr = |ms| relative_when(now - ms, now);
        // La langue des essais est celle par défaut ; seul le nombre et l'unité comptent ici.
        assert!(fr(5 * 60_000).contains('5'));
        assert!(fr(3 * 3_600_000).contains('3'));
    }
}
