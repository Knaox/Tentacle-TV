//! La carte « Serveur Tentacle » (`ServerUpdateCard.tsx`) : TOUJOURS là (un état, pas une alerte)
//! — la version en service et sa pastille, la dernière publiée et sa date, « conseillée » ou
//! « obligatoire », ses nouveautés, la commande à copier (le serveur ne parle jamais à Docker), et
//! quand le serveur a regardé pour la dernière fois. Le verdict vient du moteur (`admin.overview`),
//! le reste du rapport brut (`server_report.rs`).
//! « Copier » lance le guet du redémarrage (`watch`, `useWatchedServerUpdate`).
//! Un rapport illisible : l'avis et « Réessayer » (la même relecture que « Revérifier »).
use gpui::{App, Div, FontWeight, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use serde_json::json;
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent, AdminOverview, Client, Refused, ServerUpdateStatus};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, i18n, icon, t, theme};

use super::server_card_parts::{footer, update_block};
use super::server_report::{self, Latest, ServerReport};
use crate::kit::{self, Tone};
use crate::text::format_day;

/// « Revérifier » (`useServerUpdateRefresh`) : le serveur relit les versions publiées, puis la vue
/// d'ensemble se relit.
pub async fn refresh_then_overview(client: Client) -> Result<AdminOverview, Refused> {
    let refresh = AdminIntent::Call {
        method: AdminCallMethod::Post,
        path: "/api/admin/server-update/refresh".to_owned(),
        body: Some(json!({})),
    };
    let _ = client.ask(refresh).await;
    match client.ask(AdminIntent::Overview).await? {
        AdminAnswer::Overview(overview) => Ok(*overview),
        _ => Err(Refused::internal()),
    }
}

/// Le bouton « Revérifier » / « Vérification… » de l'en-tête (`btn btn-soft`, 40 de haut, et son icône).
pub fn recheck_button(
    checking: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static,
) -> gpui::AnyElement {
    Button::new(
        "server-recheck",
        if checking {
            t!("adminOverview:serverRechecking")
        } else {
            t!("adminOverview:serverRecheck")
        },
    )
    .icon(Icon::ArrowsClockwise)
    .variant(ButtonVariant::Soft)
    .disabled(checking)
    .on_click(on_click)
    .into_any_element()
}

/// « Réessayer », dans l'avis d'un rapport illisible (`serverRetry`, `btn btn-soft btn-sm`).
pub fn retry_button(on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static) -> gpui::AnyElement {
    Button::new("server-retry", t!("adminOverview:serverRetry"))
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .on_click(on_click)
        .into_any_element()
}

/// Le ton d'un état (`TONE`) et sa clé (`serverState_<clé>`).
fn tone_of(status: ServerUpdateStatus) -> (Tone, &'static str) {
    match status {
        ServerUpdateStatus::UpToDate => (Tone::Success, "up-to-date"),
        ServerUpdateStatus::Advised => (Tone::Brand, "advised"),
        ServerUpdateStatus::Mandatory => (Tone::Error, "mandatory"),
        ServerUpdateStatus::Ahead => (Tone::Neutral, "ahead"),
        ServerUpdateStatus::Unknown => (Tone::Neutral, "unknown"),
        ServerUpdateStatus::Automatic => (Tone::Success, "automatic"),
    }
}

/// « La 1.51.0 est publiée depuis le 20 nov. 2026. 3 versions de retard. » (`latestLine`).
pub(super) fn latest_line(latest: &Latest, behind: u64) -> String {
    let line = match &latest.published_at {
        Some(at) => t!(
            "adminOverview:serverLatest",
            version = latest.version.clone(),
            date = format_day(at)
        ),
        None => t!("adminOverview:serverLatestNoDate", version = latest.version.clone()),
    };
    if behind > 1 {
        format!("{line} {}.", t!("adminOverview:serverBehind", count = behind as f64))
    } else {
        line
    }
}

fn sentence(status: ServerUpdateStatus, required: Option<String>, report: &ServerReport) -> Option<String> {
    Some(match status {
        ServerUpdateStatus::UpToDate => t!("adminOverview:serverUpToDate"),
        ServerUpdateStatus::Mandatory => t!("adminOverview:serverMandatory", required = required.unwrap_or_default()),
        ServerUpdateStatus::Ahead => t!("adminOverview:serverAhead"),
        ServerUpdateStatus::Automatic => t!("adminOverview:serverAutomatic"),
        _ => latest_line(report.latest.as_ref()?, report.behind),
    })
}

/// La carte. `action` : « Revérifier », dans l'en-tête — seulement quand le rapport se lit.
pub fn render(overview: &AdminOverview, action: Option<gpui::AnyElement>, retry: Option<gpui::AnyElement>) -> Div {
    let p = theme::palette();
    let french = matches!(i18n::current_lang(), i18n::Lang::Fr);
    let report = overview
        .server_update_report
        .as_ref()
        .and_then(|raw| server_report::read(raw, french));
    let title = Some(t!("adminOverview:serverTitle"));
    let (Some(report), Some(current)) = (report, overview.server_current.clone()) else {
        return kit::section(title, None, false).child(
            div().px(px(20.0)).pb(px(20.0)).pt(px(16.0)).child(
                kit::notice(Tone::Error, None, t!("adminOverview:serverLoadError"))
                    .items_center()
                    .children(retry),
            ),
        );
    };
    let (status, required) = overview
        .server_update
        .as_ref()
        .map_or((ServerUpdateStatus::Unknown, None), |verdict| {
            (verdict.status, verdict.required.clone())
        });
    let (tone, key) = tone_of(status);
    let (fill, ink, _) = kit::tone_colors(tone);
    let (fill, ink) = if tone == Tone::Neutral {
        (p.fill_subtle, p.text_tertiary)
    } else {
        (fill, ink)
    };
    let reminder = (status == ServerUpdateStatus::Mandatory && !report.store)
        .then(|| report.latest.as_ref().map(|latest| latest_line(latest, report.behind)))
        .flatten();
    let head = div()
        .flex()
        .items_start()
        .gap(px(12.0))
        .child(
            div()
                .size(px(40.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_MD)
                .bg(fill)
                .child(icon(Icon::HardDrives, px(20.0), ink)),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(8.0))
                        .gap_y(px(4.0))
                        .child(
                            div()
                                .text_size(px(18.0))
                                .line_height(px(28.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text_primary)
                                .child(t!("adminOverview:serverVersion", version = current.clone())),
                        )
                        .child(kit::pill(tone, t!(&format!("adminOverview:serverState_{key}")), false)),
                )
                .children(sentence(status, required, &report).map(|line| {
                    div()
                        .mt(px(4.0))
                        .max_w(px(768.0))
                        .text_size(px(14.0))
                        .line_height(px(22.75))
                        .text_color(p.text_secondary)
                        .child(line)
                }))
                .when_some(reminder, |column, line| {
                    column.child(
                        div()
                            .mt(px(2.0))
                            .text_size(px(14.0))
                            .text_color(p.text_tertiary)
                            .child(line),
                    )
                }),
        );
    let offer = matches!(status, ServerUpdateStatus::Advised | ServerUpdateStatus::Mandatory);
    kit::section_with(title, None, false, action).child(
        div()
            .px(px(20.0))
            .pb(px(20.0))
            .pt(px(16.0))
            .child(head)
            .children(offer.then(|| update_block(&report, overview.update_commands.as_ref())))
            .children(super::watch::outcome_line())
            .child(footer(&report)),
    )
}
