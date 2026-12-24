//! « Compatibilité de Jellyfin » (`JellyfinCompatSection`) : deux colonnes — la version installée
//! et la dernière publiée, chacune avec son verdict, son explication et ses défauts —, la phrase
//! d'en-tête, puis le pied (le référentiel). Le moteur juge et met en mots (`admin.compatView`).
//! Sur la page Jellyfin, le tableau des fonctionnalités (`features.rs`) ; sur la vue d'ensemble, le
//! lien vers lui (« Détail par fonctionnalité »). « Revérifier » relit le référentiel et GitHub.
//! Pas encore : les notes de version (lien).
use gpui::{AnyElement, App, Div, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_client::{AdminCompatText, AdminCompatView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, route};
use tentacle_gpui_kit::{i18n, t, theme};

use super::compat_column::{column, probes_line, published_line};
use crate::kit::{self, Tone};
use crate::pan;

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

pub(super) fn tone(tone: &str) -> Tone {
    match tone {
        "success" => Tone::Success,
        "warning" => Tone::Warning,
        "error" => Tone::Error,
        "info" => Tone::Info,
        _ => Tone::Neutral,
    }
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
    .size(ButtonSize::Small)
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
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(if view.footer_remote_error {
                    p.status_warning_fg
                } else {
                    p.text_tertiary
                })
                .child(say(&view.footer)),
        )
        .when(details, |row| {
            row.child(
                Button::new("compat-details", t!("adminJellyfin:compatDetails"))
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .on_click(|_, _, cx: &mut App| route::navigate("/admin/services", cx)),
            )
        })
}

/// `table` : le tableau des fonctionnalités (page Jellyfin) ; sans lui (vue d'ensemble), le lien
/// vers le détail. `recheck` : le bouton de l'en-tête.
pub(crate) fn render(view: &AdminCompatView, table: Option<Div>, recheck: AnyElement) -> Div {
    let mut installed_extra = Vec::new();
    if let Some(probes) = &view.installed.probes {
        installed_extra.push(probes_line(say(probes), view.installed.probes_warn));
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
        published_line(view.latest.published.clone(), view.latest.url.clone())
            .into_iter()
            .collect(),
        view.latest
            .unknown_key
            .as_ref()
            .map(|key| t!(&format!("adminJellyfin:{key}"))),
    );
    let details = table.is_none();
    let body = div()
        .pt(px(14.0))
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
    panel(Some(recheck)).child(body)
}

/// La section quand le rapport manque : en cours (deux colonnes en attente), ou refusé (« Impossible
/// de lire l'état de Jellyfin », « Réessayer »).
pub(crate) fn render_waiting(
    failed: bool,
    retry: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static,
) -> Div {
    let body = if failed {
        kit::notice(Tone::Error, None, t!("adminJellyfin:loadError"))
            .items_center()
            .child(
                Button::new("compat-retry", t!("adminJellyfin:retry"))
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Soft)
                    .on_click(retry),
            )
    } else {
        let wait = |id: &'static str| tentacle_gpui_kit::components::skeleton(id, px(360.0), px(144.0), px(14.0));
        div()
            .overflow_hidden()
            .flex()
            .gap(px(12.0))
            .child(wait("compat-wait-1"))
            .child(wait("compat-wait-2"))
    };
    panel(None).child(body.mt(px(14.0)))
}

/// Le panneau de la compatibilité : son titre, sa phrase, son geste.
fn panel(action: Option<AnyElement>) -> Div {
    pan::pan()
        .child(pan::pan_title(t!("adminJellyfin:compatTitle"), action))
        .child(pan::hint(t!("adminJellyfin:compatDescription")).max_w(px(640.0)))
}
