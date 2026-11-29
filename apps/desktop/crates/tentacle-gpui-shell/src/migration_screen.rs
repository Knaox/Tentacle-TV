//! L'écran d'attente de la MIGRATION de la base du serveur (1.25, MariaDB → SQLite) — pendant de
//! `DatabaseMigrationScreen.tsx` de la référence : plein écran, AU-DESSUS de tout (mode hors ligne
//! compris), sans un bouton ; il se met à jour et s'efface seul. Ni erreur, ni « hors ligne » : le
//! serveur répond, il change de base.
//!
//! La décision est au moteur (`connectivity/` : la sonde lit le 503 « migrating » du mode
//! maintenance ou le `database` de `/api/health`, relu toutes les 2 s, seulement d'un serveur qui
//! déclare `server.databaseMigration`) ; ses mots aussi (`migrationWords`). Ici, la vue seule.
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, IntoElement, KeyDownEvent, Render, Subscription,
    Window, div, prelude::*, px, relative,
};
use tentacle_client::DatabaseMigrationView;
use tentacle_gpui_kit::i18n::{tr, tr_with};
use tentacle_gpui_kit::icons::mascot;
use tentacle_gpui_kit::{connectivity, layers, theme};

/// Au-dessus de tout, comme `z-[1000]` de la référence (avis de mise à jour compris).
const RANK: u16 = layers::TOAST + 90;

pub struct MigrationScreen {
    focus: FocusHandle,
    /// Le focus a été pris à l'ouverture de l'écran (la page d'en dessous ne reçoit plus le clavier).
    focused: bool,
    _connectivity: Subscription,
}

/// Pose la couche (une fois, par la coquille).
pub fn install(cx: &mut App) {
    let screen: Entity<MigrationScreen> = cx.new(|cx| MigrationScreen {
        focus: cx.focus_handle(),
        focused: false,
        _connectivity: connectivity::observe(cx, |screen: &mut MigrationScreen, cx| {
            if connectivity::view(cx).and_then(|view| view.migration).is_none() {
                screen.focused = false;
            }
            cx.notify();
        }),
    });
    layers::register(cx, RANK, move |_, cx| {
        connectivity::view(cx)
            .and_then(|view| view.migration)
            .map(|_| screen.clone().into_any_element())
    });
}

impl Render for MigrationScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some((migration, words)) = connectivity::view(cx).and_then(|view| view.migration.zip(view.migration_words))
        else {
            return div().into_any_element();
        };
        if !self.focused {
            self.focused = true;
            window.focus(&self.focus, cx);
        }
        let p = theme::palette();
        let content = match migration {
            DatabaseMigrationView::Migrating {
                percent, done, total, ..
            } => {
                let eta = tr_with(
                    words.eta_key,
                    &[("minutes", words.eta_minutes.map(|m| m.to_string()).unwrap_or_default())],
                );
                vec![
                    heading(tr("errors:dbMigrationTitle")),
                    line(tr("errors:dbMigrationBody"), 16.0, 14.0, p.text_tertiary),
                    gauge(percent),
                    div()
                        .mt(px(12.0))
                        .w_full()
                        .flex()
                        .justify_between()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(
                            div()
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .text_color(p.text_secondary)
                                .child(format!("{percent} %")),
                        )
                        .when(total > 0.0, |row| {
                            row.child(tr_with(
                                "errors:dbMigrationTables",
                                &[("done", done.to_string()), ("total", total.to_string())],
                            ))
                        })
                        .into_any_element(),
                    line(eta, 16.0, 14.0, p.text_secondary),
                    line(tr("errors:dbMigrationFooter"), 32.0, 12.0, p.text_tertiary),
                ]
            }
            DatabaseMigrationView::Failed { retry_in_seconds, .. } => {
                let mut out = vec![
                    heading(tr("errors:dbMigrationFailedTitle")),
                    line(tr("errors:dbMigrationFailedBody"), 16.0, 14.0, p.text_secondary),
                ];
                if let Some(reason) = words.reason_key {
                    out.push(line(tr(reason), 16.0, 14.0, p.text_tertiary));
                }
                // Sans nouvel essai automatique (`retryInSeconds: null`), rien n'en est dit.
                if retry_in_seconds.is_some() {
                    let retry = match words.retry_clock.clone() {
                        Some(time) => tr_with("errors:dbMigrationRetryIn", &[("time", time)]),
                        None => tr("errors:dbMigrationRetryNow"),
                    };
                    out.push(
                        div()
                            .mt(px(24.0))
                            .text_size(px(14.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child(retry)
                            .into_any_element(),
                    );
                }
                out.push(line(tr("errors:dbMigrationRollback"), 32.0, 12.0, p.text_tertiary));
                out
            }
        };
        div()
            .id("db-migration-screen")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .px(px(24.0))
            .bg(p.surface_modal)
            .occlude()
            .track_focus(&self.focus)
            // La page d'en dessous ne reçoit plus ni la molette ni le clavier.
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_key_down(|_: &KeyDownEvent, _, cx| cx.stop_propagation())
            .child(
                div()
                    .w_full()
                    .max_w(px(448.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .text_center()
                    .font_family(theme::FONT_TEXT)
                    .child(mascot(px(56.0), cx))
                    .children(content),
            )
            .into_any_element()
    }
}

/// Le titre (`h2` : Bricolage, 24 / 700, serré).
fn heading(text: String) -> AnyElement {
    div()
        .mt(px(32.0))
        .font_family(theme::FONT_DISPLAY)
        .text_size(px(24.0))
        .line_height(px(32.0))
        .font_weight(theme::WEIGHT_BOLD)
        .text_color(theme::palette().text_primary)
        .child(text)
        .into_any_element()
}

/// Une ligne de texte (`leading-relaxed` : 1,625).
fn line(text: String, top: f32, size: f32, color: gpui::Rgba) -> AnyElement {
    div()
        .mt(px(top))
        .text_size(px(size))
        .line_height(px(size * 1.625))
        .text_color(color)
        .child(text)
        .into_any_element()
}

/// La jauge (`h-1.5`, `bg-fill-soft`, remplie à la couleur de marque ; 2 % au moins).
fn gauge(percent: f64) -> AnyElement {
    let p = theme::palette();
    div()
        .mt(px(32.0))
        .h(px(6.0))
        .w_full()
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_soft)
        .child(
            div()
                .h_full()
                .w(relative((percent / 100.0).max(0.02) as f32))
                .rounded(theme::RADIUS_PILL)
                .bg(p.brand),
        )
        .into_any_element()
}
