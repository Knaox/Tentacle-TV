//! « Compatibilité de Jellyfin » (`JellyfinCompatSection`) : deux colonnes — la version installée
//! et la dernière publiée, chacune avec son verdict, son explication et ses défauts —, la phrase
//! d'en-tête, puis le pied (le référentiel). Le moteur juge et met en mots (`admin.compatView`).
//! Sur la page Jellyfin, le tableau des fonctionnalités (`features.rs`) ; sur la vue d'ensemble, le
//! lien vers lui (« Détail par fonctionnalité »). « Revérifier » relit le référentiel et GitHub.
//! Pas encore : les notes de version (lien).
use gpui::{
    AnyElement, App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminCompatText, AdminCompatVerdict, AdminCompatView};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::{Icon, route};
use tentacle_gpui_kit::{i18n, t, theme};

use crate::kit::{self, Tone};

/// Une phrase du moteur : sa clé (`adminJellyfin:`) et ses valeurs ; une valeur `@clé` se traduit
/// avant d'être citée.
pub(super) fn say(text: &AdminCompatText) -> String {
    let params: Vec<(&str, String)> = text
        .values
        .iter()
        .map(|(name, value)| {
            let value = match value.strip_prefix('@') {
                Some(key) => t!(&format!("adminJellyfin:{key}")),
                None => value.clone(),
            };
            (name.as_str(), value)
        })
        .collect();
    i18n::tr_with(&format!("adminJellyfin:{}", text.key), &params)
}

fn tone(tone: &str) -> Tone {
    match tone {
        "success" => Tone::Success,
        "warning" => Tone::Warning,
        "error" => Tone::Error,
        "info" => Tone::Info,
        _ => Tone::Neutral,
    }
}

fn small(text: String, color: gpui::Rgba) -> Div {
    div()
        .mt(px(6.0))
        .text_size(px(12.0))
        .line_height(px(19.5))
        .text_color(color)
        .child(text)
}

/// Une colonne : l'intitulé, « Jellyfin x.y », le verdict, l'explication, les défauts.
fn column(
    title: String,
    verdict: Option<&AdminCompatVerdict>,
    badge: Option<Div>,
    extra: Vec<Div>,
    fallback: Option<String>,
) -> Div {
    let p = theme::palette();
    let mut column = div()
        .flex_1()
        .min_w_0()
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .p(px(16.0))
        .child(kit::eyebrow(title));
    match verdict {
        Some(verdict) => {
            column = column
                // La version et ses pastilles sur UNE ligne (verdict, « Mise à jour disponible »).
                .child(
                    div()
                        .mt(px(8.0))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_size(px(18.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text_primary)
                                .child(t!("adminJellyfin:compatVersion", version = verdict.version.clone())),
                        )
                        .child(kit::pill(
                            tone(&verdict.tone),
                            t!(&format!("adminJellyfin:{}", verdict.label_key)),
                            true,
                        ))
                        .children(badge),
                )
                .child(small(say(&verdict.explain), p.text_secondary));
            for gap in &verdict.gaps {
                column = column.child(small(format!("• {}", gap.label), p.status_warning_fg));
            }
            if let Some(more) = &verdict.gaps_more {
                column = column.child(small(say(more), p.text_tertiary));
            }
        }
        None => {
            column = column.children(fallback.map(|said| small(said, p.text_tertiary)));
        }
    }
    column.children(extra)
}

/// « Revérifier » de l'en-tête (`compatRecheck`), « Vérification… » tant que la relecture court.
pub(crate) fn recheck_button(
    id: &'static str,
    busy: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static,
) -> AnyElement {
    Button::new(
        id,
        t!(if busy {
            "adminJellyfin:compatRechecking"
        } else {
            "adminJellyfin:compatRecheck"
        }),
    )
    .icon(Icon::ArrowsClockwise)
    .variant(ButtonVariant::Soft)
    .disabled(busy)
    .on_click(on_click)
    .into_any_element()
}

/// Le pied : d'où vient le verdict (le référentiel) — et, sur la vue d'ensemble, le lien vers le
/// détail fonctionnalité par fonctionnalité (`/admin/services`).
fn footer(view: &AdminCompatView, details: bool) -> Div {
    let p = theme::palette();
    div()
        .pt(px(12.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(16.0))
        .gap_y(px(8.0))
        .child(
            div()
                .min_w_0()
                .text_size(px(12.0))
                .text_color(if view.footer_remote_error {
                    p.status_warning_fg
                } else {
                    p.text_tertiary
                })
                .child(say(&view.footer)),
        )
        .when(details, |row| {
            // `btn btn-ghost btn-sm` : le libellé et son chevron.
            row.child(
                div()
                    .id("compat-details")
                    .h(px(32.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::palette().fill_subtle))
                    .child(t!("adminJellyfin:compatDetails"))
                    .child(tentacle_gpui_kit::icon(Icon::CaretRight, px(14.0), p.text_tertiary))
                    .on_click(|_, _, cx: &mut App| route::navigate("/admin/services", cx)),
            )
        })
}

/// `table` : le tableau des fonctionnalités (page Jellyfin) ; sans lui (vue d'ensemble), le lien
/// vers le détail. `recheck` : le bouton de l'en-tête.
pub(crate) fn render(view: &AdminCompatView, table: Option<Div>, recheck: AnyElement) -> Div {
    let p = theme::palette();
    let mut installed_extra = Vec::new();
    if let Some(probes) = &view.installed.probes {
        installed_extra.push(small(
            say(probes),
            if view.installed.probes_warn {
                p.status_warning_fg
            } else {
                p.text_tertiary
            },
        ));
    }
    let installed = column(
        t!("adminJellyfin:compatInstalled"),
        view.installed.verdict.as_ref(),
        None,
        installed_extra,
        view.installed
            .failure_key
            .as_ref()
            .map(|key| t!(&format!("adminJellyfin:{key}"))),
    );
    let latest_badge = (view.latest.situation == "update")
        .then(|| crate::plugins::plain_pill(Tone::Brand, t!("adminJellyfin:updateAvailable")));
    let latest = column(
        t!("adminJellyfin:compatLatest"),
        view.latest.verdict.as_ref(),
        latest_badge,
        Vec::new(),
        view.latest
            .unknown_key
            .as_ref()
            .map(|key| t!(&format!("adminJellyfin:{key}"))),
    );
    let details = table.is_none();
    let body = div()
        .px(px(20.0))
        .pb(px(20.0))
        .pt(px(16.0))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .gap(px(12.0))
                .child(installed)
                .when(view.show_latest, |row| row.child(latest)),
        )
        .children(table)
        .child(footer(view, details));
    kit::section_with(
        Some(t!("adminJellyfin:compatTitle")),
        Some(t!("adminJellyfin:compatDescription")),
        false,
        Some(recheck),
    )
    .child(body)
}

/// La section quand le rapport manque : en cours (deux colonnes en attente), ou refusé (« Impossible
/// de lire l'état de Jellyfin », « Réessayer »).
pub(crate) fn render_waiting(
    failed: bool,
    retry: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static,
) -> Div {
    let p = theme::palette();
    let body = if failed {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.status_error_bg)
            .px(px(16.0))
            .py(px(12.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .text_size(px(14.0))
                    .text_color(p.status_error_fg)
                    .child(t!("adminJellyfin:loadError")),
            )
            .child(
                Button::new("compat-retry", t!("adminJellyfin:retry"))
                    .variant(ButtonVariant::Soft)
                    .on_click(retry),
            )
    } else {
        div()
            .flex()
            .gap(px(12.0))
            .child(tentacle_gpui_kit::components::skeleton(
                "compat-wait-1",
                px(420.0),
                px(144.0),
                theme::RADIUS_XL,
            ))
            .child(tentacle_gpui_kit::components::skeleton(
                "compat-wait-2",
                px(420.0),
                px(144.0),
                theme::RADIUS_XL,
            ))
    };
    kit::section(
        Some(t!("adminJellyfin:compatTitle")),
        Some(t!("adminJellyfin:compatDescription")),
        false,
    )
    .child(div().px(px(20.0)).pb(px(20.0)).pt(px(16.0)).child(body))
}
