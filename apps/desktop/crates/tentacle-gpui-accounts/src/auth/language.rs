//! `LanguageToggle.tsx` : la langue de l'interface AVANT la connexion — FR / EN, en haut à droite.
//! Le choix change toute l'interface aussitôt et se garde par le moteur (document « language » :
//! sans session, l'appareil).
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, IntoElement, ParentElement, Styled, Window, div, prelude::*, px};
use serde_json::json;
use tentacle_client::{AccountPrefsIntent, AccountsIntent};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{bench, device, engine};

use crate::text::tracked;

static PUSHING: AtomicBool = AtomicBool::new(false);

/// `text-xs font-semibold tracking-wide` : 12 / 16, 600, 0,025 em.
const LABEL: TextScale = TextScale {
    weight: Some(theme::WEIGHT_SEMIBOLD),
    ..theme::TEXT_XS
};

/// Choisir la langue de l'interface : en direct, et gardée par le moteur.
pub fn choose_language(lang: Lang, cx: &mut App) {
    if i18n::current_lang() == lang {
        return;
    }
    i18n::set_lang(lang, cx);
    // La clé que lit le démarrage (`tentacle_language`, celle de la référence : jamais renommée).
    device::set("tentacle_language", lang.code(), cx);
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let written = push_language(&client, lang.code()).await;
        // Hors ligne (retours du 05/12) : le choix attend le serveur — le démarrage en ligne ne
        // l'écrase pas par celui du compte (`account_language`), la resynchronisation le pousse.
        cx.update(|cx| {
            if written {
                device::remove(LANGUAGE_PENDING, cx);
            } else {
                device::set(LANGUAGE_PENDING, lang.code(), cx);
            }
        });
    })
    .detach();
}

/// Le choix de langue fait hors ligne, en attente du serveur (`tentacle_language_pending`, la clé
/// de la référence : jamais renommée).
pub const LANGUAGE_PENDING: &str = "tentacle_language_pending";

/// Écrit la langue dans le document du compte ; vrai si le moteur l'a gardée.
pub async fn push_language(client: &tentacle_client::Client, code: &str) -> bool {
    let write = AccountPrefsIntent::PrefWrite {
        document: "language".to_owned(),
        value: json!({ "language": code }),
    };
    client.ask(AccountsIntent::Prefs(write)).await.is_ok()
}

/// La pilule FR / EN (96 × 38).
pub fn language_toggle(window: &mut Window) -> impl IntoElement {
    let p = theme::palette();
    let current = i18n::current_lang();
    let mut group = div()
        .flex()
        .flex_none()
        .gap(px(2.0))
        .p(px(3.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_2);
    for (index, lang) in [Lang::Fr, Lang::En].into_iter().enumerate() {
        let active = current == lang;
        let ink = if active { p.text_primary } else { p.text_tertiary };
        let label = lang.code().to_uppercase();
        let button = div()
            .id(("auth-lang", index))
            .relative()
            .children(bench::probe(format!("auth.lang.{}", lang.code())))
            .h(px(32.0))
            .min_w(px(44.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .when(active, |button| button.bg(p.surface_4))
            .child(tracked(label.clone().into(), LABEL, px(0.3), ink, window))
            // Survol de la langue éteinte : le libellé passe au primaire (un calque par-dessus).
            .when(!active, |button| {
                button.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .opacity(0.0)
                        .hover(|style| style.opacity(1.0))
                        .child(tracked(label.into(), LABEL, px(0.3), p.text_primary, window)),
                )
            })
            .on_click(move |_, _, cx| choose_language(lang, cx));
        group = group.child(button);
    }
    group
}

/// Au lancement en ligne et à chaque retour du réseau : la langue choisie hors ligne part au
/// serveur (la dernière valeur de l'appareil gagne, comme la référence : `flushPendingInterfaceLanguage`).
pub fn push_pending_on_reconnect(cx: &mut App) {
    tentacle_gpui_kit::connectivity::on_change(cx, |cx| {
        if tentacle_gpui_kit::connectivity::offline(cx) || !engine::is_installed(cx) {
            return;
        }
        let Some(code) = device::get(LANGUAGE_PENDING, cx) else {
            return;
        };
        // Un envoi à la fois : la connectivité se redit souvent.
        if PUSHING.swap(true, Ordering::AcqRel) {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |cx| {
            let written = push_language(&client, &code).await;
            PUSHING.store(false, Ordering::Release);
            if written {
                cx.update(|cx| {
                    // Un autre choix fait pendant l'envoi attend encore.
                    if device::get(LANGUAGE_PENDING, cx).as_deref() == Some(code.as_str()) {
                        device::remove(LANGUAGE_PENDING, cx);
                    }
                });
            }
        })
        .detach();
    })
    .detach();
}
