//! La colonne en MODE HORS LIGNE — `ConnectivityChip.tsx` et `OfflineNavLinks.tsx` de la référence : la
//! puce « Hors ligne » à la place de la recherche (son menu : la cause, « Réessayer », « Rester hors
//! ligne », ou « Repasser en ligne »), et les deux pages du hors ligne à la place de celles de la
//! bibliothèque (« Sur cet appareil », « Téléchargements ») — aucun pour une session de
//! PROFIL, qui n'a rien de gardé à elle.
use gpui::{App, Context, Div, Stateful, Subscription, WeakEntity, div, prelude::*, px};
use tentacle_client::RetryPhase;
use tentacle_gpui_kit::column::ColumnEntry;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, spinner};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::{connectivity, i18n, session, theme};

use crate::column::Column;
use crate::nav_menu::NavMenu;
use crate::nav_places::place;

/// L'adresse du catalogue de l'appareil : `/` de la référence en mode hors ligne (ici une route à
/// part, la garde y mène : `offline_mode`).
pub const ON_DEVICE: &str = "/on-device";

/// Les entrées du hors ligne ; aucune pour une session de profil.
pub fn entries(cx: &App) -> Vec<ColumnEntry> {
    if session::profile_session(cx).is_some() {
        return Vec::new();
    }
    vec![
        // « Sur cet appareil » (I-9 : le nom de la page et du menu du compte), puis « Téléchargements », le nom
        // de cette page au pied de la colonne : « Gérer les téléchargements » n'y tenait pas.
        ColumnEntry::new(
            "nav-tab-on-device",
            i18n::tr("nav:downloads"),
            Icon::HardDrive,
            ON_DEVICE,
        ),
        ColumnEntry::new(
            "nav-tab-downloads",
            i18n::tr("nav:downloads"),
            Icon::DownloadSimple,
            "/downloads",
        )
        .filled(Icon::DownloadSimpleFill),
    ]
}

/// La puce (`lgc-status btn btn-sm`, avertissement) : seulement hors ligne.
pub fn chip(nav: &WeakEntity<Column>, thin: bool, cx: &App) -> Option<Stateful<Div>> {
    if !connectivity::offline(cx) {
        return None;
    }
    let p = theme::palette();
    let label = i18n::tr(if connectivity::manual(cx) {
        "downloads:offlineChipManual"
    } else {
        "downloads:offlineChip"
    });
    let me = nav.clone();
    Some(
        div()
            .id("nav-connectivity")
            .tab_index(0)
            .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
            .relative()
            .h(px(35.0))
            .mb(px(8.0))
            .px(px(10.0))
            .flex()
            .flex_none()
            .items_center()
            .when(thin, |chip| {
                chip.justify_center()
                    .tooltip(tentacle_gpui_kit::components::tip(label.clone()))
            })
            .gap(px(11.0))
            .rounded(px(11.0))
            .cursor_pointer()
            .bg(p.status_warning_bg)
            .text_color(p.status_warning_fg)
            .text_size(px(14.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            // `WifiSlashIcon weight="fill"` (`ConnectivityChip.tsx`) ; pendant « Réessayer » (K-2), l'anneau
            // d'attente à sa place exacte — la barre dit que ça cherche, même menu fermé.
            .child(if connectivity::retrying(cx) {
                spinner("nav-connectivity-wait", px(16.0), p.status_warning_fg).into_any_element()
            } else {
                icon(Icon::WifiSlashFill, px(16.0), p.status_warning_fg).into_any_element()
            })
            .when(!thin, |chip| chip.child(label))
            .child(place("nav-connectivity"))
            .on_click(move |_, _, cx| {
                me.update(cx, |nav, cx| nav.toggle(NavMenu::Connectivity, cx)).ok();
            }),
    )
}

/// Le menu de la puce (`FloatingLayer`, `ui-menu lg-menu w-80 !p-0`).
pub fn popover(nav: &WeakEntity<Column>, cx: &App) -> Option<GlassSurface> {
    let view = connectivity::view(cx)?;
    let p = theme::palette();
    let manual = connectivity::manual(cx);
    let text = if manual {
        format!(
            "{} {}",
            i18n::tr("downloads:offlineManualEnabled"),
            i18n::tr(if view.reachable == Some(true) {
                "downloads:offlineServerReachable"
            } else {
                "downloads:offlineServerUnreachable"
            })
        )
    } else {
        // La cause en mots (`connectivityCopy(… ?? "server")`).
        let (title, hint) = view.copy.as_ref().map_or(
            ("errors:connectivityServerTitle", "errors:connectivityServerHint"),
            |copy| (copy.title_key, copy.hint_key),
        );
        format!("{}. {}", i18n::tr(title), i18n::tr(hint))
    };
    let close = |nav: &WeakEntity<Column>, cx: &mut App| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
    };
    let head = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .px(px(16.0))
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(p.border_subtle)
        .child(
            div()
                .text_size(px(15.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .child(i18n::tr("downloads:offlinePopoverTitle")),
        )
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(21.0))
                .text_color(p.text_secondary)
                .child(text),
        )
        .when(!manual, |head| {
            head.child(
                div()
                    .text_size(px(13.0))
                    .line_height(px(21.0))
                    .text_color(p.text_tertiary)
                    .child(i18n::tr("downloads:offlineAutoHint")),
            )
        })
        .children(retry_line(cx));
    let mut actions = div().flex().flex_col().gap(px(8.0)).p(px(12.0));
    let button = |id: &'static str, key: &str, variant: ButtonVariant| {
        Button::new(id, i18n::tr(key))
            .variant(variant)
            .size(ButtonSize::Small)
            .full_width()
    };
    if manual {
        let me = nav.clone();
        actions = actions.child(
            button(
                "nav-connectivity-online",
                "downloads:offlineGoOnline",
                ButtonVariant::Solid,
            )
            .on_click(move |_, _, cx| {
                close(&me, cx);
                connectivity::set_manual(false, cx);
            }),
        );
    } else {
        // K-2 : dès le clic, le bouton se retient et dit qu'il cherche (l'essai du moteur est borné).
        let retrying = connectivity::retrying(cx);
        let key = if retrying {
            "downloads:offlineChecking"
        } else {
            "downloads:offlineRetry"
        };
        actions = actions.child(
            button("nav-connectivity-retry", key, ButtonVariant::Soft)
                .disabled(retrying)
                .on_click(|_, _, cx| connectivity::retry(cx)),
        );
        // La session d'un PROFIL n'a pas de hors ligne à elle : y rester ne mènerait à rien.
        if session::profile_session(cx).is_none() {
            let me = nav.clone();
            actions = actions.child(
                button(
                    "nav-connectivity-stay",
                    "downloads:offlineStayOffline",
                    ButtonVariant::Ghost,
                )
                .on_click(move |_, _, cx| {
                    close(&me, cx);
                    connectivity::set_manual(true, cx);
                }),
            );
        }
    }
    Some(
        glass::surface("nav.connectivity-menu", GlassSpec::surface().radius(20.0))
            .w(px(320.0))
            .flex()
            .flex_col()
            .overflow_hidden()
            .plate(px(20.0), Grade::Deep)
            .shadow(theme::shadow_dropdown())
            .text_color(p.text_primary)
            .child(head)
            .child(actions),
    )
}

/// L'état de « Réessayer » sous la cause (K-2) : l'anneau et « Vérification… » pendant l'essai, puis le
/// verdict « Le serveur ne répond toujours pas. » (le moteur l'efface après quelques secondes) ; rien
/// sinon — revenu en ligne, la puce et ce menu s'en vont d'eux-mêmes.
fn retry_line(cx: &App) -> Option<Div> {
    let p = theme::palette();
    let (key, ink) = match connectivity::retry_phase(cx)? {
        RetryPhase::Checking => ("downloads:offlineChecking", p.text_secondary),
        RetryPhase::StillOffline => ("downloads:offlineStillOffline", p.status_warning_fg),
    };
    let glyph = if connectivity::retrying(cx) {
        spinner("nav-connectivity-retry-wait", px(14.0), ink).into_any_element()
    } else {
        icon(Icon::WifiSlashFill, px(14.0), ink).into_any_element()
    };
    Some(
        div()
            .relative()
            .child(place("nav-connectivity-retry-state"))
            .flex()
            .items_center()
            .gap(px(8.0))
            .text_size(px(13.0))
            .line_height(px(21.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(ink)
            .child(glyph)
            .child(i18n::tr(key)),
    )
}

/// La colonne suit la connectivité ; la puce rentrée (de nouveau en ligne) ferme son menu.
pub fn watch(cx: &mut Context<Column>) -> Subscription {
    connectivity::observe(cx, |nav, cx| {
        if nav.open() == Some(NavMenu::Connectivity) && !connectivity::offline(cx) {
            nav.close_menu(cx);
        }
        cx.notify();
    })
}
