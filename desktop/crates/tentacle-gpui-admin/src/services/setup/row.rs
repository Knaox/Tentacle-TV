//! Un réglage recommandé (`SetupCheckRow.tsx`) : pourquoi il compte, où en est le serveur, et le
//! moyen d'y remédier — le geste en un clic quand il existe (confirmé s'il est lourd : installer,
//! lancer une génération), sinon la page du tableau de bord de Jellyfin, qui devient alors
//! l'action principale de la ligne ; les bandes-annonces ont en plus leur guide.
use gpui::{
    App, AppContext, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use tentacle_client::AdminButtonStatus;
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::SetupSection;
use super::details::details;
use super::model::{
    Check, confirm_copy, fixes, language_choice, level_label, progress, split_libraries, state_label, state_tone,
};
use crate::kit::{self, Tone};
use crate::sessions::pills::{PillTone, action_pill};

fn state_icon(state: &str) -> Icon {
    match state {
        "done" => Icon::CheckCircle,
        "todo" => Icon::WarningCircle,
        "pending-restart" => Icon::ArrowClockwiseBold,
        "not-needed" => Icon::MinusCircle,
        _ => Icon::Question,
    }
}

/// Le mot du geste.
fn action_label(action: &str, check: &Check, french: bool) -> String {
    match action {
        "enableTrickplay" | "enableRealtimeMonitor" => {
            t!(
                "adminJellyfin:enableOnLibraries",
                count = split_libraries(check).1.len()
            )
        }
        "setMetadataLanguage" => t!("adminJellyfin:languageApply", language = language_choice(french).2),
        "installChapterSegments" => t!("adminJellyfin:installOfficial", name = "Chapter Segments Provider"),
        "generateTrickplay" => t!("adminJellyfin:generateNow"),
        "scanMediaSegments" => t!("adminJellyfin:rescanSegments"),
        "refreshMissingMetadata" => t!("adminJellyfin:refreshMetadata"),
        "enableHevcEncoding" => t!("adminJellyfin:hevcApply"),
        "shortenLibraryUpdateDelay" => t!("adminJellyfin:libraryUpdateApply"),
        _ => String::new(),
    }
}

/// Un lien discret (`btn-ghost`) ou le geste principal (`btn-soft`).
fn link(id: (&'static str, usize), main: bool, glyph: Icon, label: String) -> gpui::Stateful<Div> {
    let p = theme::palette();
    div()
        .id(id)
        .h(px(32.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_primary)
        .cursor_pointer()
        .when(main, |link| link.bg(p.cta_secondary_bg))
        .hover(|style| style.bg(theme::palette().fill_subtle))
        .child(label)
        .child(icon(glyph, px(14.0), p.text_secondary))
}

impl SetupSection {
    pub(super) fn row(&self, index: usize, check: &Check, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let french = self.french();
        let tone = state_tone(check);
        let (fill, ink, _) = kit::tone_colors(if tone == Tone::Neutral { Tone::Neutral } else { tone });
        let report = self.report();
        let dashboard = report
            .and_then(|report| report.dashboard_url.clone())
            .map(|base| format!("{base}{}", check.dashboard_path));
        let version = report.and_then(|report| report.jellyfin_version.clone());
        let fixable = check.action.as_deref().is_some_and(fixes);
        // Rien en un clic et quelque chose à faire : le tableau de bord EST le geste.
        let dashboard_main = !fixable && matches!(check.state.as_str(), "todo" | "unknown");
        let mut actions = div().mt(px(12.0)).flex().flex_wrap().items_center().gap(px(8.0));
        if let Some(action) = check.action.clone() {
            let status = if self.running.as_deref() == Some(action.as_str()) {
                AdminButtonStatus::Busy
            } else if self.failed.as_deref() == Some(action.as_str()) {
                AdminButtonStatus::Error
            } else {
                AdminButtonStatus::Idle
            };
            let blocked = self.running.is_some() && status != AdminButtonStatus::Busy;
            let weak = cx.entity().downgrade();
            let label = action_label(&action, check, french);
            actions = actions.child(
                action_pill(
                    ("setup-action", index),
                    Some(if fixable {
                        Icon::Sparkle
                    } else {
                        Icon::ArrowClockwiseBold
                    }),
                    label,
                    if fixable { PillTone::Brand } else { PillTone::Neutral },
                    status,
                    true,
                    (None, None, None),
                    move |_, _, cx: &mut App| {
                        if blocked {
                            return;
                        }
                        let action = action.clone();
                        match confirm_copy(&action) {
                            Some([title, body, confirm]) => {
                                let weak = weak.clone();
                                modal::open(cx, 400.0, move |_, cx| {
                                    let (weak, action) = (weak.clone(), action.clone());
                                    cx.new(|_| crate::confirm::Confirm {
                                        title: t!(
                                            &format!("adminJellyfin:{title}"),
                                            name = "Chapter Segments Provider"
                                        ),
                                        body: t!(&format!("adminJellyfin:{body}")),
                                        confirm: t!(&format!("adminJellyfin:{confirm}")),
                                        on_confirm: Box::new(move |cx: &mut App| {
                                            let action = action.clone();
                                            let _ = weak.update(cx, |section, cx| section.apply(action, cx));
                                        }),
                                    })
                                    .into()
                                });
                            }
                            None => {
                                let _ = weak.update(cx, |section, cx| section.apply(action, cx));
                            }
                        }
                    },
                )
                .when(blocked, |pill| pill.opacity(0.5)),
            );
        }
        if let Some(url) = dashboard {
            actions = actions.child(
                link(
                    ("setup-dashboard", index),
                    dashboard_main,
                    Icon::ArrowSquareOut,
                    t!("adminJellyfin:openInJellyfin"),
                )
                .on_click(move |_, _, cx| cx.open_url(&url)),
            );
        }
        if check.id == "trailers" {
            actions = actions.child(
                link(
                    ("setup-guide", index),
                    false,
                    Icon::BookOpen,
                    t!("trailerHelp:adminGuideLink"),
                )
                .on_click(|_, _, cx| route::navigate("/help/trailers", cx)),
            );
        }
        let has_actions =
            check.action.is_some() || report.is_some_and(|r| r.dashboard_url.is_some()) || check.id == "trailers";
        div()
            .flex()
            .gap(px(12.0))
            .py(px(16.0))
            .child(
                div()
                    .mt(px(2.0))
                    .size(px(36.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_MD)
                    .bg(fill)
                    .child(icon(state_icon(&check.state), px(18.0), ink)),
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
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(t!(&format!("adminJellyfin:check_{}", check.id))),
                            )
                            .child(kit::pill(
                                tone,
                                t!(&format!("adminJellyfin:{}", state_label(&check.state))),
                                true,
                            ))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text_quaternary)
                                    .child(tentacle_gpui_kit::components::spaced(
                                        t!(&format!("adminJellyfin:{}", level_label(&check.level))).to_uppercase(),
                                        0.05,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .max_w(px(720.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_tertiary)
                            .child(t!(&format!("adminJellyfin:why_{}", check.id))),
                    )
                    .child(
                        div()
                            .mt(px(6.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .children(details(check, version.as_deref())),
                    )
                    .when(has_actions, |body| body.child(actions)),
            )
    }
}

impl SetupSection {
    /// « 4 sur 6 faits », et la jauge qui le montre (tout réglé : le vert).
    pub(super) fn progress_badge(&self, report: &super::model::Report) -> Option<gpui::AnyElement> {
        let (done, total) = progress(&report.checks);
        if total == 0 {
            return None;
        }
        let p = theme::palette();
        let ratio = done as f32 / total as f32;
        let full = done == total;
        let gauge = div()
            .w(px(96.0))
            .h(px(6.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_soft)
            .child(
                div()
                    .h_full()
                    .w(px(96.0 * ratio))
                    .rounded(theme::RADIUS_PILL)
                    .bg(if full { p.status_success_fg } else { p.accent }),
            );
        Some(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_secondary)
                        .child(if full {
                            t!("adminJellyfin:setupAllDone")
                        } else {
                            t!("adminJellyfin:setupProgress", done = done, total = total)
                        }),
                )
                .child(gauge)
                .into_any_element(),
        )
    }
}
