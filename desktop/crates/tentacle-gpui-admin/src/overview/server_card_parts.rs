//! Le bas de la carte « Serveur Tentacle » (`ReportBody`) : quand une mise à jour est conseillée ou
//! obligatoire, ses nouveautés et le chemin (la commande à copier, le Microsoft Store, ou « comme
//! vous l'avez installé ») ; puis, toujours, quand le serveur a regardé et ce qui l'en a empêché.
use gpui::{
    App, ClipboardItem, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use tentacle_client::ServerUpdateCommands;
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::server_report::{Latest, ServerReport};
use crate::text::format_moment;

fn title(text: String) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_primary)
        .child(text)
}

/// « Nouveautés de la 1.51.0 », une puce par ligne, puis « Notes complètes » (GitHub).
fn whats_new(latest: &Latest) -> Div {
    let p = theme::palette();
    let mut block = div()
        .mt(px(16.0))
        .child(title(t!(
            "adminOverview:serverWhatsNew",
            version = latest.version.clone()
        )))
        .child(
            div()
                .mt(px(8.0))
                .max_w(px(768.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .children(latest.highlights.iter().map(|line| {
                    div()
                        .flex()
                        .gap(px(8.0))
                        .text_size(px(14.0))
                        .line_height(px(22.75))
                        .text_color(p.text_secondary)
                        .child(
                            div()
                                .mt(px(9.0))
                                .size(px(4.0))
                                .flex_none()
                                .rounded(theme::RADIUS_PILL)
                                .bg(p.text_quaternary),
                        )
                        .child(div().min_w_0().child(line.clone()))
                })),
        );
    if let Some(url) = latest.url.clone() {
        block = block.child(
            div()
                .id("server-notes")
                .mt(px(8.0))
                .h(px(36.0))
                .flex()
                .items_center()
                .gap(px(4.0))
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_secondary)
                .cursor_pointer()
                .hover(|style| style.text_color(theme::palette().text_primary))
                .child(t!("adminOverview:serverNotes"))
                .child(icon(Icon::ArrowSquareOut, px(14.0), p.text_secondary))
                .on_click(move |_, _, cx: &mut App| cx.open_url(&url)),
        );
    }
    block
}

/// Une mise à jour conseillée ou obligatoire : ses nouveautés (hors Store), puis comment la faire.
pub(super) fn update_block(report: &ServerReport, commands: Option<&ServerUpdateCommands>) -> Div {
    let p = theme::palette();
    let ruled = || {
        div()
            .mt(px(16.0))
            .pt(px(16.0))
            .border_t_1()
            .border_color(p.border_subtle)
    };
    let mut block = div();
    if let Some(latest) = report
        .latest
        .as_ref()
        .filter(|l| !report.store && !l.highlights.is_empty())
    {
        block = block.child(whats_new(latest));
    }
    let how = if report.store {
        ruled().child(title(t!("adminOverview:updateTitle"))).child(
            div()
                .mt(px(4.0))
                .max_w(px(768.0))
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_secondary)
                .child(t!("adminOverview:updateStore")),
        )
    } else if let Some(commands) = commands {
        let mut lines = ruled().child(title(t!("adminOverview:updateTitle")));
        for (index, line) in [commands.compose.clone(), commands.run.clone()].into_iter().enumerate() {
            lines = lines.child(command_line(index, line));
        }
        lines
    } else {
        ruled()
            .text_size(px(14.0))
            .line_height(px(22.75))
            .text_color(p.text_tertiary)
            .child(t!("adminOverview:updateNoContainer"))
    };
    block.child(how)
}

/// « Vérifié le 24 nov., 07:40 » et, hors Store, pourquoi la vérification n'a pas abouti.
pub(super) fn footer(report: &ServerReport) -> Div {
    let p = theme::palette();
    div()
        .mt(px(16.0))
        .text_size(px(12.0))
        .line_height(px(19.5))
        .text_color(p.text_quaternary)
        .children(
            report
                .checked_at
                .as_deref()
                .map(|at| div().child(t!("adminOverview:serverCheckedAt", date = format_moment(at)))),
        )
        .children(report.error.filter(|_| !report.store).map(|code| {
            div()
                .text_color(p.text_tertiary)
                .child(t!(&format!("adminOverview:serverCheckError_{code}")))
        }))
}

/// Une commande et « Copier » (`btn btn-soft btn-sm`).
fn command_line(index: usize, line: String) -> Div {
    let p = theme::palette();
    let copied = line.clone();
    div()
        .mt(px(12.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .rounded(theme::RADIUS_MD)
                .bg(p.fill_subtle)
                .px(px(12.0))
                .py(px(8.0))
                .font_family(tentacle_gpui_kit::theme::FONT_MONO)
                .text_size(px(12.0))
                .text_color(p.text_primary)
                .child(line),
        )
        .child(
            div()
                .id(("admin-copy-command", index))
                .h(px(32.0))
                .px(px(13.0))
                .flex()
                .items_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.cta_secondary_bg)
                .hover(|style| style.bg(theme::palette().cta_secondary_bg_hover))
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.cta_secondary_fg)
                .cursor_pointer()
                .child(t!("adminOverview:copy"))
                .on_click(move |_, _, cx: &mut App| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                    toast::show(cx, t!("adminOverview:copied"));
                    // La commande copiée : la carte guette le retour du serveur (`watch`).
                    super::watch::start(cx);
                }),
        )
}
