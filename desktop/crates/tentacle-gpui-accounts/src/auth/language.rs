//! `LanguageToggle.tsx` : la langue de l'interface AVANT la connexion — FR / EN, en haut à droite.
//! Le choix change toute l'interface aussitôt et se garde par le moteur (document « language » :
//! sans session, l'appareil).
use gpui::{App, IntoElement, ParentElement, Styled, Window, div, prelude::*, px};
use serde_json::json;
use tentacle_client::{AccountPrefsIntent, AccountsIntent};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{bench, device, engine};

use crate::text::tracked;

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
    cx.spawn(async move |_| {
        let write = AccountPrefsIntent::PrefWrite {
            document: "language".to_owned(),
            value: json!({ "language": lang.code() }),
        };
        let _ = client.ask(AccountsIntent::Prefs(write)).await;
    })
    .detach();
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
