//! La LANGUE DU COMPTE au démarrage (`main.tsx` → `fetchInterfaceLanguage`) : une session relue,
//! l'interface prend la langue que le compte garde (document `language` du moteur) — Knaoxtest en
//! `en` s'ouvre en anglais, comme dans CEF — et l'appareil la retient (`tentacle_language`). Une fois
//! par lancement ; jamais si un choix fait hors ligne attend d'être poussé
//! (`tentacle_language_pending`), ni sur un banc qui impose sa langue (`TENTACLE_LANG`).
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::App;
use serde_json::Value;
use tentacle_client::{AccountPrefsAnswer, AccountPrefsIntent, AccountsAnswer, AccountsIntent};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::{device, engine};

static PULLED: AtomicBool = AtomicBool::new(false);

/// La langue lue dans le document du compte (`{ "language": "en" }`).
fn language_of(document: &Value) -> Option<Lang> {
    let tag = document.get("language").and_then(Value::as_str)?;
    matches!(tag, "fr" | "en").then(|| Lang::from_tag(tag))
}

/// À la première session vue dans ce lancement.
pub fn pull_once(cx: &mut App) {
    if !engine::is_installed(cx)
        || std::env::var_os("TENTACLE_LANG").is_some()
        || device::get("tentacle_language_pending", cx).is_some()
        || PULLED.swap(true, Ordering::Relaxed)
    {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let intent = AccountPrefsIntent::PrefRead {
            document: "language".to_owned(),
        };
        let Ok(AccountsAnswer::Prefs(AccountPrefsAnswer::PrefRead(read))) =
            client.ask(AccountsIntent::Prefs(intent)).await
        else {
            return;
        };
        let Some(lang) = read.value.as_ref().and_then(language_of) else {
            return;
        };
        cx.update(|cx| {
            if i18n::current_lang() != lang {
                i18n::set_lang(lang, cx);
                device::set("tentacle_language", lang.code(), cx);
                cx.refresh_windows();
            }
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_account_language_reads_only_a_known_tag() {
        assert_eq!(language_of(&serde_json::json!({ "language": "en" })), Some(Lang::En));
        assert_eq!(language_of(&serde_json::json!({ "language": "de" })), None);
        assert_eq!(language_of(&Value::Null), None);
    }
}
